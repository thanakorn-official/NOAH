#![cfg(windows)]
//! The user's PCs. Two that have the same key can ask each other for what `noah_files` does, and the one whose
//! files they are always decides by its own user's rights.

mod key;
mod link;
mod secret;
mod wire;

use key::Key;
use link::Link;
use noah_files::{Refusal, Tools};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::io;
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, mpsc};
use std::thread;
use std::time::Duration;
use wire::{Ask, Say};

/// Where a PC is reached. Multi-Desk and AI Workspace have their own.
pub const PORT: u16 = 45_995;
const DIAL: Duration = Duration::from_secs(3);
/// How often a PC that works says so.
const SIGN: Duration = Duration::from_secs(3);
const LONGEST: usize = 64 * 1024 * 1024;
const MOST_AT_ONCE: usize = 16;
const MOST_PAIRS: usize = 8;

/// What went wrong with pairing, as the window words it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Problem {
    BadKey,
    BadAddress,
    NoAnswer,
    WrongKey,
    /// This PC has the key already.
    Known,
    TooMany,
    Disk,
    /// Something else has the port.
    Port,
}

pub struct Options {
    /// `UNSPECIFIED` for all networks. Then Windows asks the user once whether it may.
    pub at: Ipv4Addr,
    /// 0 for any.
    pub port: u16,
    /// How often the others are greeted.
    pub every: Duration,
}

/// Another PC as the window shows it.
#[derive(Debug, Clone, Serialize)]
pub struct View {
    pub id: String,
    pub name: Option<String>,
    pub address: Option<String>,
    pub online: bool,
    /// It was invited and has not come yet.
    pub waiting: bool,
}

struct Pair {
    id: String,
    key: Key,
    name: Option<String>,
    /// As the user typed it.
    address: Option<String>,
    /// Where it was when it last greeted.
    seen: Option<String>,
    online: bool,
    /// The connections with it that are open now.
    lines: Vec<(usize, TcpStream)>,
}

#[derive(Serialize, Deserialize)]
struct Kept {
    id: String,
    key: String,
    name: Option<String>,
    address: Option<String>,
    seen: Option<String>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct File {
    own: String,
    pairs: Vec<Kept>,
}

struct Inner {
    file: PathBuf,
    tools: Arc<Tools>,
    options: Options,
    changed: Box<dyn Fn() + Send + Sync>,
    /// Which PC this is, so that it notices when it reaches itself.
    own: String,
    pairs: Mutex<Vec<Pair>>,
    /// What ends the listening, while there is some.
    listening: Mutex<Option<Arc<AtomicBool>>>,
    port: AtomicU16,
    count: AtomicUsize,
    busy: AtomicUsize,
    over: Mutex<bool>,
    wake: Condvar,
}

pub struct Pairs(Arc<Inner>);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn new_id() -> Option<String> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).ok()?;
    Some(secret::hex(&bytes))
}

fn say<T: Serialize>(link: &mut Link, message: &T) -> io::Result<()> {
    link.send(&serde_json::to_vec(message)?)
}

fn hear<T: DeserializeOwned>(link: &mut Link) -> io::Result<T> {
    Ok(serde_json::from_slice(&link.receive(LONGEST)?)?)
}

fn lost(_: io::Error) -> Refusal {
    Refusal::Lost
}

/// Hears past the signs that the other PC is still at it.
fn hear_out(link: &mut Link, gone: &AtomicBool) -> Result<Say, Refusal> {
    loop {
        match hear(link).map_err(lost)? {
            Say::Wait if gone.load(Ordering::Relaxed) => return Err(Refusal::Lost),
            Say::Wait => {}
            Say::Refused(why) => return Err(why),
            said => return Ok(said),
        }
    }
}

/// An address with NOAH's port, unless it has one.
fn with_port(address: &str) -> String {
    match address.rsplit_once(':') {
        Some((_, port)) if port.parse::<u16>().is_ok() => address.into(),
        _ => format!("{address}:{PORT}"),
    }
}

/// The addresses another PC may reach this one at: in the network, then through Tailscale. Nothing is sent.
pub fn own_addresses() -> Vec<String> {
    let mut found = Vec::new();
    for to in [
        Ipv4Addr::new(192, 0, 2, 1),
        Ipv4Addr::new(100, 100, 100, 100),
    ] {
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0));
        let own = socket.and_then(|socket| {
            socket.connect((to, 9))?;
            socket.local_addr()
        });
        if let Ok(SocketAddr::V4(own)) = own {
            let own = own.ip().to_string();
            if !own_is_useless(&own) && !found.contains(&own) {
                found.push(own);
            }
        }
    }
    found
}

fn own_is_useless(address: &str) -> bool {
    address.starts_with("127.") || address == "0.0.0.0"
}

/// A connection that ends with the pairing.
struct Line {
    link: Link,
    inner: Arc<Inner>,
    pair: String,
    number: usize,
}

impl Drop for Line {
    fn drop(&mut self) {
        let mut pairs = lock(&self.inner.pairs);
        if let Some(pair) = pairs.iter_mut().find(|pair| pair.id == self.pair) {
            pair.lines.retain(|(number, _)| *number != self.number);
        }
    }
}

impl Inner {
    fn save(&self, pairs: &[Pair]) -> Result<(), Problem> {
        let kept = |pair: &Pair| {
            Some(Kept {
                id: pair.id.clone(),
                key: secret::seal(&pair.key)?,
                name: pair.name.clone(),
                address: pair.address.clone(),
                seen: pair.seen.clone(),
            })
        };
        let kept: Option<Vec<_>> = pairs.iter().map(kept).collect();
        let file = File {
            own: self.own.clone(),
            pairs: kept.ok_or(Problem::Disk)?,
        };
        let text = serde_json::to_vec_pretty(&file).map_err(|_| Problem::Disk)?;
        let new = self.file.with_extension("new");
        let folder = self.file.parent().unwrap_or(Path::new("."));
        let written = std::fs::create_dir_all(folder)
            .and_then(|()| std::fs::write(&new, text))
            .and_then(|()| std::fs::rename(&new, &self.file));
        written.map_err(|_| Problem::Disk)
    }

    /// Notes a connection, unless its pairing has ended meanwhile.
    fn line(self: &Arc<Self>, pair: &str, link: Link) -> io::Result<Line> {
        let number = self.count.fetch_add(1, Ordering::Relaxed);
        let stream = link.stream()?;
        let mut pairs = lock(&self.pairs);
        let own = pairs.iter_mut().find(|own| own.id == pair);
        own.ok_or(io::ErrorKind::NotConnected)?
            .lines
            .push((number, stream));
        Ok(Line {
            link,
            inner: self.clone(),
            pair: pair.into(),
            number,
        })
    }

    /// Changes what is known of a PC. Tells the window when that is something it shows.
    fn learn(&self, id: &str, learn: impl FnOnce(&mut Pair)) {
        let mut pairs = lock(&self.pairs);
        let Some(pair) = pairs.iter_mut().find(|pair| pair.id == id) else {
            return;
        };
        let kept = |pair: &Pair| (pair.name.clone(), pair.address.clone(), pair.seen.clone());
        let (before, online) = (kept(pair), pair.online);
        learn(pair);
        let (moved, seen) = (kept(pair) != before, pair.online != online);
        if moved {
            // It is learned again at the next greeting.
            let _ = self.save(&pairs);
        }
        drop(pairs);
        if moved || seen {
            (self.changed)();
        }
    }

    fn addresses(&self, id: &str) -> Option<(Vec<String>, [u8; 32])> {
        let pairs = lock(&self.pairs);
        let pair = pairs.iter().find(|pair| pair.id == id)?;
        let mut to: Vec<_> = pair.seen.iter().chain(&pair.address).cloned().collect();
        to.dedup();
        Some((to, pair.key.for_links()))
    }

    /// Reaches another PC where it was last, or where the user said it is.
    fn reach(self: &Arc<Self>, id: &str) -> Result<Line, Refusal> {
        let (addresses, secret) = self.addresses(id).ok_or(Refusal::Offline)?;
        for address in addresses {
            if let Ok(link) = dial(&address, &secret) {
                return self.line(id, link).map_err(|_| Refusal::Offline);
            }
        }
        Err(Refusal::Offline)
    }

    fn hello(&self) -> Ask {
        Ask::Hello {
            id: self.own.clone(),
            name: self.tools.pc().into(),
            port: self.port.load(Ordering::Relaxed),
        }
    }

    fn greet(self: &Arc<Self>, id: &str) {
        let Some((addresses, secret)) = self.addresses(id) else {
            return;
        };
        for (at, address) in addresses.iter().enumerate() {
            let said = dial(address, &secret).and_then(|mut link| {
                say(&mut link, &self.hello())?;
                hear(&mut link)
            });
            if let Ok(Say::Hello { name, .. }) = said {
                self.learn(id, |pair| {
                    pair.name = Some(name);
                    pair.online = true;
                    // The place it was last seen at is no longer right.
                    if at > 0 {
                        pair.seen = None;
                    }
                });
                return;
            }
        }
        self.learn(id, |pair| pair.online = false);
    }

    fn listen(self: &Arc<Self>) -> Result<(), Problem> {
        let mut listening = lock(&self.listening);
        if listening.is_some() {
            return Ok(());
        }
        let bound = TcpListener::bind((self.options.at, self.options.port));
        let listener = bound.map_err(|_| Problem::Port)?;
        let port = listener.local_addr().map_err(|_| Problem::Port)?.port();
        self.port.store(port, Ordering::Relaxed);
        let over = Arc::new(AtomicBool::new(false));
        *listening = Some(over.clone());
        let inner = Arc::downgrade(self);
        thread::spawn(move || {
            for stream in listener.incoming() {
                let (false, Some(inner)) = (over.load(Ordering::Relaxed), inner.upgrade()) else {
                    return;
                };
                let Ok(stream) = stream else {
                    thread::sleep(Duration::from_millis(100));
                    continue;
                };
                if inner.busy.fetch_add(1, Ordering::Relaxed) >= MOST_AT_ONCE {
                    inner.busy.fetch_sub(1, Ordering::Relaxed);
                    continue;
                }
                thread::spawn(move || {
                    // The other PC sees that the line is cut when this fails.
                    let _ = inner.serve(stream);
                    inner.busy.fetch_sub(1, Ordering::Relaxed);
                });
            }
        });
        Ok(())
    }

    fn stop_listening(&self) {
        if let Some(over) = lock(&self.listening).take() {
            over.store(true, Ordering::Relaxed);
            let port = self.port.swap(0, Ordering::Relaxed);
            // It waits for somebody to come, so somebody comes.
            let _ = TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, port).into(), DIAL);
        }
    }

    fn serve(self: &Arc<Self>, stream: TcpStream) -> io::Result<()> {
        let from = stream.peer_addr()?.ip();
        let known: Vec<_> = lock(&self.pairs)
            .iter()
            .map(|pair| (pair.id.clone(), pair.key.for_links()))
            .collect();
        let secrets: Vec<_> = known.iter().map(|(_, secret)| *secret).collect();
        let (which, link) = Link::answer(stream, &secrets)?;
        let id = &known[which].0;
        let mut line = self.line(id, link)?;
        let ask = hear(&mut line.link)?;
        line.link.wait_longer()?;
        let name = lock(&self.pairs)
            .iter()
            .find(|pair| pair.id == *id)
            .and_then(|pair| pair.name.clone());
        let by = |who: &str| match &name {
            Some(name) => format!("{who} ({name})"),
            None => who.into(),
        };
        match ask {
            Ask::Hello {
                id: own,
                name,
                port,
            } => {
                if own != self.own && !name.is_empty() {
                    let name: String = name.chars().take(60).collect();
                    self.learn(id, |pair| {
                        pair.name = Some(name);
                        pair.online = true;
                        if port != 0 {
                            pair.seen = Some(format!("{from}:{port}"));
                        }
                    });
                }
                let hello = Say::Hello {
                    id: self.own.clone(),
                    name: self.tools.pc().into(),
                };
                say(&mut line.link, &hello)
            }
            Ask::Call { who, tool, args } => self.work(&mut line.link, by(&who), tool, args),
            Ask::Get { who, path } => {
                let parcel = match self.tools.parcel(&path) {
                    Ok(parcel) => parcel,
                    Err(why) => {
                        self.tools.note(
                            self.tools.pc(),
                            &by(&who),
                            "send_path",
                            &path,
                            None,
                            &Err::<(), _>(why.clone()),
                        );
                        return say(&mut line.link, &Say::Refused(why));
                    }
                };
                say(&mut line.link, &Say::Ready)?;
                let mut out = line.link.sender();
                let sent = parcel
                    .write(&mut out)
                    .and_then(|()| out.finish().map_err(lost));
                self.tools.note(
                    self.tools.pc(),
                    &by(&who),
                    "send_path",
                    parcel.path(),
                    name.clone(),
                    &sent,
                );
                sent.map_err(|_| io::ErrorKind::Interrupted.into())
            }
            Ask::Put {
                who,
                to,
                replace_hash,
            } => {
                let replace = replace_hash.as_deref();
                if let Err(why) = self.tools.may_receive(&to, replace) {
                    self.tools.note(
                        self.tools.pc(),
                        &by(&who),
                        "send_path",
                        &to,
                        None,
                        &Err::<(), _>(why.clone()),
                    );
                    return say(&mut line.link, &Say::Refused(why));
                }
                say(&mut line.link, &Say::Ready)?;
                let mut parcel = line.link.receiver();
                let done = self.tools.receive(&by(&who), &to, replace, &mut parcel);
                // Whatever is left of a parcel that was refused halfway.
                parcel.finish()?;
                say(&mut line.link, &done.map_or_else(Say::Refused, Say::Done))
            }
        }
    }

    /// Works, and says now and then that it is still at it. When nobody hears that any more, a command ends.
    fn work(&self, link: &mut Link, who: String, tool: String, args: Value) -> io::Result<()> {
        let gone = Arc::new(AtomicBool::new(false));
        let (done, came) = mpsc::channel();
        let (tools, stop) = (self.tools.clone(), gone.clone());
        thread::spawn(move || {
            let _ = done.send(tools.call_until(&who, &tool, &args, &stop));
        });
        loop {
            let said = match came.recv_timeout(SIGN) {
                Ok(done) => done.map_or_else(Say::Refused, Say::Done),
                Err(mpsc::RecvTimeoutError::Timeout) => Say::Wait,
                Err(mpsc::RecvTimeoutError::Disconnected) => Say::Refused(Refusal::Lost),
            };
            let last = !matches!(said, Say::Wait);
            if let Err(error) = say(link, &said) {
                gone.store(true, Ordering::Relaxed);
                return Err(error);
            }
            if last {
                return Ok(());
            }
        }
    }
}

fn dial(address: &str, secret: &[u8; 32]) -> io::Result<Link> {
    let mut why = io::ErrorKind::AddrNotAvailable.into();
    for to in with_port(address)
        .to_socket_addrs()?
        .filter(SocketAddr::is_ipv4)
    {
        match TcpStream::connect_timeout(&to, DIAL) {
            Ok(stream) => {
                let link = Link::call(stream, secret);
                let link = link.map_err(|_| io::Error::from(io::ErrorKind::PermissionDenied))?;
                link.wait_longer()?;
                return Ok(link);
            }
            Err(error) => why = error,
        }
    }
    Err(why)
}

impl Pairs {
    /// `changed` is called, on another thread, when a PC comes, goes or gets a name.
    pub fn open(
        data: &Path,
        tools: Arc<Tools>,
        options: Options,
        changed: impl Fn() + Send + Sync + 'static,
    ) -> Arc<Self> {
        let path = data.join("pairs.json");
        let file: File = std::fs::read(&path)
            .ok()
            .and_then(|text| serde_json::from_slice(&text).ok())
            .unwrap_or_default();
        let pair = |kept: Kept| {
            Some(Pair {
                // What another user or PC has sealed is of no use here.
                key: secret::unseal(&kept.key)?,
                id: kept.id,
                name: kept.name,
                address: kept.address,
                seen: kept.seen,
                online: false,
                lines: Vec::new(),
            })
        };
        let own = Some(file.own).filter(|own| !own.is_empty());
        let inner = Arc::new(Inner {
            file: path,
            tools,
            options,
            changed: Box::new(changed),
            own: own.or_else(new_id).unwrap_or_default(),
            pairs: Mutex::new(file.pairs.into_iter().filter_map(pair).collect()),
            listening: Mutex::default(),
            port: AtomicU16::default(),
            count: AtomicUsize::default(),
            busy: AtomicUsize::default(),
            over: Mutex::default(),
            wake: Condvar::new(),
        });
        if !lock(&inner.pairs).is_empty() {
            // The window sees that it does not listen.
            let _ = inner.listen();
        }
        let greeting = Arc::downgrade(&inner);
        thread::spawn(move || {
            while let Some(inner) = greeting.upgrade() {
                let ids: Vec<_> = lock(&inner.pairs)
                    .iter()
                    .map(|pair| pair.id.clone())
                    .collect();
                let alone = ids.is_empty();
                thread::scope(|scope| {
                    for id in &ids {
                        scope.spawn(|| inner.greet(id));
                    }
                });
                let over = lock(&inner.over);
                if *over {
                    return;
                }
                // Without another PC there is nothing to do until one is paired.
                let every = if alone {
                    Duration::from_secs(3600)
                } else {
                    inner.options.every
                };
                let waited = inner.wake.wait_timeout(over, every);
                if *waited.unwrap_or_else(PoisonError::into_inner).0 {
                    return;
                }
            }
        });
        Arc::new(Self(inner))
    }

    pub fn list(&self) -> Vec<View> {
        let pairs = lock(&self.0.pairs);
        let view = |pair: &Pair| View {
            id: pair.id.clone(),
            name: pair.name.clone(),
            address: pair.address.clone().or(pair.seen.clone()),
            online: pair.online,
            waiting: pair.name.is_none(),
        };
        pairs.iter().map(view).collect()
    }

    /// Where this PC listens, if it does.
    pub fn port(&self) -> Option<u16> {
        Some(self.0.port.load(Ordering::Relaxed)).filter(|port| *port != 0)
    }

    /// Makes a key for one more PC and waits for it.
    pub fn invite(&self) -> Result<String, Problem> {
        let key = Key::random().ok_or(Problem::Disk)?;
        self.add(key, None, None)
    }

    /// The key of a PC that was invited, as long as it has not come.
    pub fn key_of(&self, id: &str) -> Option<String> {
        let pairs = lock(&self.0.pairs);
        let pair = pairs.iter().find(|pair| pair.id == id)?;
        pair.name.is_none().then(|| pair.key.text())
    }

    /// Joins a PC that made a key.
    pub fn join(&self, address: &str, key: &str) -> Result<String, Problem> {
        let key = Key::parse(key).ok_or(Problem::BadKey)?;
        let address = address.trim();
        if address.is_empty() || address.contains(char::is_whitespace) || address.contains('/') {
            return Err(Problem::BadAddress);
        }
        if lock(&self.0.pairs).iter().any(|pair| pair.key == key) {
            return Err(Problem::Known);
        }
        // The greeting says where this PC is reached, so it has to be by then.
        self.0.listen()?;
        let joined = self
            .meet(address, &key)
            .and_then(|name| self.add(key, Some(name), Some(address.into())));
        if joined.is_err() && lock(&self.0.pairs).is_empty() {
            self.0.stop_listening();
        }
        joined
    }

    /// The name of the PC at an address, if it has this key.
    fn meet(&self, address: &str, key: &Key) -> Result<String, Problem> {
        let mut link = dial(address, &key.for_links()).map_err(|error| match error.kind() {
            io::ErrorKind::PermissionDenied => Problem::WrongKey,
            _ => Problem::NoAnswer,
        })?;
        let said = say(&mut link, &self.0.hello()).and_then(|()| hear(&mut link));
        let Ok(Say::Hello { id, name }) = said else {
            return Err(Problem::NoAnswer);
        };
        if id == self.0.own {
            return Err(Problem::Known);
        }
        Ok(name)
    }

    fn add(
        &self,
        key: Key,
        name: Option<String>,
        address: Option<String>,
    ) -> Result<String, Problem> {
        let id = new_id().ok_or(Problem::Disk)?;
        self.0.listen()?;
        let mut pairs = lock(&self.0.pairs);
        let full = pairs.len() >= MOST_PAIRS;
        pairs.push(Pair {
            id: id.clone(),
            key,
            online: name.is_some(),
            name,
            address,
            seen: None,
            lines: Vec::new(),
        });
        let saved = if full {
            Err(Problem::TooMany)
        } else {
            self.0.save(&pairs)
        };
        if saved.is_err() {
            pairs.pop();
        }
        let none = pairs.is_empty();
        drop(pairs);
        if none {
            self.0.stop_listening();
        }
        saved?;
        // The other PC learns at once where this one is.
        self.0.wake.notify_all();
        (self.0.changed)();
        Ok(id)
    }

    /// Ends a pairing and whatever is going on with that PC.
    pub fn remove(&self, id: &str) -> Result<(), Problem> {
        let mut pairs = lock(&self.0.pairs);
        let Some(at) = pairs.iter().position(|pair| pair.id == id) else {
            return Ok(());
        };
        let gone = pairs.remove(at);
        for (_, line) in &gone.lines {
            let _ = line.shutdown(Shutdown::Both);
        }
        // Even when this fails, it is over until NOAH starts again, and the user is told.
        let saved = self.0.save(&pairs);
        let none = pairs.is_empty();
        drop(pairs);
        if none {
            self.0.stop_listening();
        }
        (self.0.changed)();
        saved
    }

    /// The PCs that can be named in a call. Two of the same name are told apart.
    fn named(&self) -> Vec<(String, String)> {
        let mut taken = vec![self.0.tools.pc().to_lowercase()];
        let mut named = Vec::new();
        for pair in lock(&self.0.pairs).iter() {
            let Some(name) = &pair.name else { continue };
            let more = (2..).map(|n| format!("{name} {n}"));
            let free = std::iter::once(name.clone()).chain(more);
            let name = free
                .into_iter()
                .find(|name| !taken.contains(&name.to_lowercase()));
            let name = name.unwrap_or_default();
            taken.push(name.to_lowercase());
            named.push((pair.id.clone(), name));
        }
        named
    }

    /// None for this PC, otherwise the pairing and the name.
    fn which(&self, args: &Value, name: &str) -> Result<Option<(String, String)>, Refusal> {
        let asked = match &args[name] {
            Value::Null => return Ok(None),
            Value::String(asked) => asked.to_lowercase(),
            _ => return Err(Refusal::arguments(format!("{name} must be text"))),
        };
        if asked == self.0.tools.pc().to_lowercase() {
            return Ok(None);
        }
        let mut named = self.named().into_iter();
        let found = named.find(|(_, name)| name.to_lowercase() == asked);
        found.map(Some).ok_or(Refusal::UnknownPc)
    }

    /// Does what an AI asks for, on whichever PC it names.
    pub fn call(&self, who: &str, tool: &str, args: &Value) -> Result<Value, Refusal> {
        self.call_until(who, tool, args, &AtomicBool::new(false))
    }

    /// As `call`. A command ends, also on the other PC, once `gone` says that nobody waits for it any more.
    pub fn call_until(
        &self,
        who: &str,
        tool: &str,
        args: &Value,
        gone: &AtomicBool,
    ) -> Result<Value, Refusal> {
        match tool {
            "list_pcs" => Ok(self.list_pcs(who)),
            "send_path" => self.send(who, args),
            _ => {
                let Some((id, name)) = self.which(args, "pc")? else {
                    return self.0.tools.call_until(who, tool, args, gone);
                };
                let mut inner = args.clone();
                if let Some(inner) = inner.as_object_mut() {
                    // There it is the PC itself.
                    inner.remove("pc");
                }
                let came = self.far(&id, who, tool, inner, gone);
                let path = args["path"].as_str().or(args["folder"].as_str());
                self.0
                    .tools
                    .note(&name, who, tool, path.unwrap_or_default(), None, &came);
                came
            }
        }
    }

    fn far(
        &self,
        id: &str,
        who: &str,
        tool: &str,
        args: Value,
        gone: &AtomicBool,
    ) -> Result<Value, Refusal> {
        let mut line = self.0.reach(id)?;
        let ask = Ask::Call {
            who: who.into(),
            tool: tool.into(),
            args,
        };
        say(&mut line.link, &ask).map_err(lost)?;
        match hear_out(&mut line.link, gone)? {
            Say::Done(value) => Ok(value),
            _ => Err(Refusal::Lost),
        }
    }

    fn list_pcs(&self, who: &str) -> Value {
        let own = self
            .0
            .tools
            .call(who, "list_pcs", &json!({}))
            .unwrap_or_default();
        let mut pcs = own["pcs"].as_array().cloned().unwrap_or_default();
        let named = self.named();
        let others = thread::scope(|scope| {
            let ask = |(id, name): &(String, String)| {
                let said = self.far(id, who, "list_pcs", json!({}), &AtomicBool::new(false));
                let mut about = match said {
                    Ok(said) if said["pcs"][0].is_object() => said["pcs"][0].clone(),
                    _ => json!({ "online": false }),
                };
                about["name"] = name.clone().into();
                about["here"] = false.into();
                about
            };
            let asked: Vec<_> = named
                .iter()
                .map(|pair| scope.spawn(move || ask(pair)))
                .collect();
            let answers = asked.into_iter().filter_map(|asked| asked.join().ok());
            answers.collect::<Vec<_>>()
        });
        pcs.extend(others);
        json!({ "pcs": pcs })
    }

    /// Takes something from one PC to the other. Both users' rights are asked where the files are.
    fn send(&self, who: &str, args: &Value) -> Result<Value, Refusal> {
        let text = |name: &str| {
            let missing = || Refusal::arguments(format!("{name} is missing"));
            args[name].as_str().ok_or_else(missing)
        };
        let (path, to) = (text("path")?, text("to")?);
        let replace = args["replace_hash"].as_str();
        let tools = &self.0.tools;
        match (self.which(args, "pc")?, self.which(args, "to_pc")?) {
            (None, Some((id, name))) => {
                let came = self.push(&id, who, path, to, replace);
                tools.note(
                    tools.pc(),
                    who,
                    "send_path",
                    path,
                    Some(format!("{name} {to}")),
                    &came,
                );
                came
            }
            (Some((id, name)), None) => {
                let came = self.pull(&id, who, path, to, replace);
                tools.note(
                    &name,
                    who,
                    "send_path",
                    path,
                    Some(format!("{} {to}", tools.pc())),
                    &came,
                );
                came
            }
            (None, None) => Err(Refusal::arguments("both are the same PC; use copy_path")),
            (Some(_), Some(_)) => Err(Refusal::arguments(
                "one of the PCs must be the one NOAH runs on",
            )),
        }
    }

    fn push(
        &self,
        id: &str,
        who: &str,
        path: &str,
        to: &str,
        replace: Option<&str>,
    ) -> Result<Value, Refusal> {
        let parcel = self.0.tools.parcel(path)?;
        let mut line = self.0.reach(id)?;
        let ask = Ask::Put {
            who: who.into(),
            to: to.into(),
            replace_hash: replace.map(Into::into),
        };
        say(&mut line.link, &ask).map_err(lost)?;
        let Say::Ready = hear_out(&mut line.link, &AtomicBool::new(false))? else {
            return Err(Refusal::Lost);
        };
        let mut out = line.link.sender();
        parcel.write(&mut out)?;
        out.finish().map_err(lost)?;
        match hear_out(&mut line.link, &AtomicBool::new(false))? {
            Say::Done(value) => Ok(value),
            _ => Err(Refusal::Lost),
        }
    }

    fn pull(
        &self,
        id: &str,
        who: &str,
        path: &str,
        to: &str,
        replace: Option<&str>,
    ) -> Result<Value, Refusal> {
        self.0.tools.may_receive(to, replace)?;
        let mut line = self.0.reach(id)?;
        let ask = Ask::Get {
            who: who.into(),
            path: path.into(),
        };
        say(&mut line.link, &ask).map_err(lost)?;
        let Say::Ready = hear_out(&mut line.link, &AtomicBool::new(false))? else {
            return Err(Refusal::Lost);
        };
        self.0
            .tools
            .receive(who, to, replace, &mut line.link.receiver())
    }
}

impl Drop for Pairs {
    fn drop(&mut self) {
        *lock(&self.0.over) = true;
        self.0.wake.notify_all();
        self.0.stop_listening();
        for pair in lock(&self.0.pairs).iter() {
            for (_, line) in &pair.lines {
                let _ = line.shutdown(Shutdown::Both);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_gets_noahs_port() {
        assert_eq!(with_port("laptop"), "laptop:45995");
        assert_eq!(with_port("100.64.0.9:5000"), "100.64.0.9:5000");
    }
}
