#![cfg_attr(not(test), deny(clippy::print_stdout))]
//! Gives NOAH's tools to an AI that speaks MCP over stdio. It does nothing itself: every call goes to NOAH on
//! this PC, which asks the user's rights. NOAH's address and pass are new each time it starts, so they are read
//! again whenever they do not fit any more.

use noah_files::Tools;
use serde_json::{Value, json};
use std::io::{self, BufRead, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

/// The versions of MCP in which these few messages are the same. The newest first.
const VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
const CLOSED: &str = "NOAH is not open on this PC. Ask the user to open NOAH, then try again.";
const BROKE: &str = "NOAH closed before it answered. Look whether it was done before trying again.";
const ABOUT: &str = "Reads and changes files on the user's Windows PCs through NOAH, only where the user allows it. Call list_pcs first: it says which PCs there are and what is allowed on each. Name another PC with the argument pc. Read a file before changing it, and give the hash that came with it.";

struct Door {
    address: SocketAddr,
    pass: String,
}

fn door() -> Option<Door> {
    let folder = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    let text = std::fs::read(folder.join(r"app.noah.hub\service.json")).ok()?;
    let found: Value = serde_json::from_slice(&text).ok()?;
    let address = found["url"].as_str()?.strip_prefix("http://")?;
    let address: SocketAddr = address.split('/').next()?.parse().ok()?;
    // The pass is for NOAH on this PC only.
    let pass = found["token"].as_str()?.to_string();
    address.ip().is_loopback().then_some(Door { address, pass })
}

enum Failed {
    /// Nothing was done, so it can be tried again.
    NotThere,
    Broke,
}

fn ask(door: &Door, who: &str, tool: &str, args: &Value) -> Result<(u16, Value), Failed> {
    let connected = TcpStream::connect_timeout(&door.address, Duration::from_secs(3));
    let mut stream = connected.map_err(|_| Failed::NotThere)?;
    let body = args.to_string();
    let head = format!(
        "POST /v1/tools/{tool} HTTP/1.1\r\nHost: {}\r\nAuthorization: Bearer {}\r\nX-Noah-Client: {who}\r\n\
         Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        door.address,
        door.pass,
        body.len()
    );
    // It may take as long as a command takes.
    let mut answer = Vec::new();
    let sent = stream.write_all(&[head.as_bytes(), body.as_bytes()].concat());
    let read = sent.and_then(|()| stream.read_to_end(&mut answer));
    read.map_err(|_| Failed::Broke)?;
    let border = answer
        .windows(4)
        .position(|four| four == b"\r\n\r\n")
        .ok_or(Failed::Broke)?;
    let head = String::from_utf8_lossy(&answer[..border]);
    let status = head
        .split(' ')
        .nth(1)
        .and_then(|status| status.parse().ok());
    let body = serde_json::from_slice(&answer[border + 4..]).unwrap_or_default();
    Ok((status.ok_or(Failed::Broke)?, body))
}

fn said(text: impl Into<String>, wrong: bool) -> Value {
    json!({ "content": [{ "type": "text", "text": text.into() }], "isError": wrong })
}

struct Server {
    /// The program that has the tools, as NOAH added it.
    who: Mutex<String>,
    door: Mutex<Option<Arc<Door>>>,
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Fit for a header.
fn plain(name: &str) -> String {
    let letters = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || "-_. ".contains(*c));
    letters.take(40).collect::<String>().trim().into()
}

impl Server {
    fn call(&self, params: &Value) -> Value {
        let tool = params["name"].as_str().unwrap_or_default();
        if !Tools::list().iter().any(|known| known["name"] == tool) {
            return said("There is no such tool.", true);
        }
        let args = match &params["arguments"] {
            Value::Null => json!({}),
            args => args.clone(),
        };
        let who = lock(&self.who).clone();
        let mut known = lock(&self.door).clone();
        for _ in 0..2 {
            let fresh = known.is_none();
            let Some(door) = known.take().or_else(|| door().map(Arc::new)) else {
                return said(CLOSED, true);
            };
            match ask(&door, &who, tool, &args) {
                Err(Failed::Broke) => return said(BROKE, true),
                // Another one may have come, with another pass.
                Err(Failed::NotThere) | Ok((401, _)) if !fresh => {}
                Err(Failed::NotThere) | Ok((401, _)) => return said(CLOSED, true),
                Ok((status, answer)) => {
                    *lock(&self.door) = Some(door);
                    return shown(status, answer);
                }
            }
        }
        said(CLOSED, true)
    }

    fn answer(&self, method: &str, params: &Value) -> Result<Value, (i32, &'static str)> {
        match method {
            "initialize" => {
                let mut who = lock(&self.who);
                if who.is_empty() {
                    *who = plain(params["clientInfo"]["name"].as_str().unwrap_or("mcp"));
                }
                let asked = params["protocolVersion"].as_str().unwrap_or_default();
                let version = VERSIONS.iter().find(|version| **version == asked);
                Ok(json!({
                    "protocolVersion": version.unwrap_or(&VERSIONS[0]),
                    "capabilities": { "tools": {} },
                    "serverInfo": { "name": "noah-files", "title": "NOAH", "version": env!("CARGO_PKG_VERSION") },
                    "instructions": ABOUT,
                }))
            }
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({ "tools": Tools::list() })),
            "tools/call" => Ok(self.call(params)),
            _ => Err((-32601, "Method not found")),
        }
    }
}

/// The text of a file comes as it is, so that nothing in it has to be read through JSON's signs.
fn shown(status: u16, mut answer: Value) -> Value {
    if status != 200 {
        let why = answer["error"]["message"]
            .as_str()
            .unwrap_or("NOAH could not do it.");
        return said(why, true);
    }
    let text = match answer.get_mut("text").map(Value::take) {
        Some(Value::String(text)) => text,
        _ => return said(answer.to_string(), false),
    };
    if let Some(answer) = answer.as_object_mut() {
        answer.remove("text");
    }
    let mut result = said(answer.to_string(), false);
    if let Some(content) = result["content"].as_array_mut() {
        content.push(json!({ "type": "text", "text": text }));
    }
    result
}

fn put(out: &Mutex<io::Stdout>, message: &Value) {
    // One line for each message, whoever is first.
    let mut out = lock(out);
    let _ = writeln!(out, "{message}").and_then(|()| out.flush());
}

fn main() {
    let who = std::env::args().nth(1).unwrap_or_default();
    let server = Server {
        who: Mutex::new(plain(&who)),
        door: Mutex::default(),
    };
    let out = Mutex::new(io::stdout());
    thread::scope(|scope| {
        for line in io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            if line.trim().is_empty() {
                continue;
            }
            let Ok(message) = serde_json::from_str::<Value>(&line) else {
                let error = json!({ "code": -32700, "message": "Parse error" });
                put(
                    &out,
                    &json!({ "jsonrpc": "2.0", "id": null, "error": error }),
                );
                continue;
            };
            // What has no id wants no answer.
            let (Some(id), Some(method)) = (message.get("id").cloned(), message["method"].as_str())
            else {
                continue;
            };
            let method = method.to_string();
            let (server, out) = (&server, &out);
            let work = move || {
                let answer = match server.answer(&method, &message["params"]) {
                    Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
                    Err((code, text)) => {
                        json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": text } })
                    }
                };
                put(out, &answer);
            };
            if message_is_long(&line) {
                scope.spawn(work);
            } else {
                work();
            }
        }
        // The program that started this has gone. What is still under way ends in NOAH.
        std::process::exit(0);
    });
}

/// A call may take minutes, and others may come meanwhile.
fn message_is_long(line: &str) -> bool {
    line.contains("tools/call")
}
