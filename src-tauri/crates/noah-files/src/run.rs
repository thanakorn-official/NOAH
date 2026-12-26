//! Commands. They run as the user and reach whatever the user can, which is why they have a switch of their
//! own. A job of Windows holds all they start, and ends it with them.
use crate::args::Args;
use crate::place::Kind;
use crate::work::{Done, Want};
use crate::{Refusal, Tools};
use serde_json::json;
use std::collections::VecDeque;
use std::io::{self, Read};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
};
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject, TerminateJobObject,
};
use windows::Win32::System::Threading::{OpenThread, ResumeThread, THREAD_SUSPEND_RESUME};

const CREATE_SUSPENDED: u32 = 4;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const USUAL: u64 = 50;
const LONGEST: u64 = 600;
/// Of each end of what it says.
const HALF: usize = 32 * 1024;
const TICK: Duration = Duration::from_millis(50);

const BEFORE: &str = "[Console]::OutputEncoding = $OutputEncoding = New-Object Text.UTF8Encoding $false\n\
    $ProgressPreference = 'SilentlyContinue'\n";
/// The number a program gave, or 1 when the last command failed.
const AFTER: &str = "\n$noahOk = $?\nif ($null -ne $LASTEXITCODE) { exit $LASTEXITCODE }\nif (-not $noahOk) { exit 1 }";

/// Ends everything in it when it goes.
struct Job(OwnedHandle);

impl Job {
    fn new() -> windows_core::Result<Self> {
        unsafe {
            let job = CreateJobObjectW(None, None)?;
            let own = Self(OwnedHandle::from_raw_handle(job.0));
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let size = size_of_val(&limits) as u32;
            SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size,
            )?;
            Ok(own)
        }
    }

    fn handle(&self) -> HANDLE {
        HANDLE(self.0.as_raw_handle())
    }

    fn end(&self) {
        let _ = unsafe { TerminateJobObject(self.handle(), 1) };
    }
}

/// Lets a process go on that was started asleep.
fn wake(process: u32) -> windows_core::Result<()> {
    unsafe {
        let all = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0)?;
        let _all = OwnedHandle::from_raw_handle(all.0);
        let mut entry = THREADENTRY32 {
            dwSize: size_of::<THREADENTRY32>() as u32,
            ..Default::default()
        };
        Thread32First(all, &mut entry)?;
        loop {
            if entry.th32OwnerProcessID == process {
                let thread = OpenThread(THREAD_SUSPEND_RESUME, false, entry.th32ThreadID)?;
                let _thread = OwnedHandle::from_raw_handle(thread.0);
                if ResumeThread(thread) == u32::MAX {
                    return Err(windows_core::Error::from_thread());
                }
                return Ok(());
            }
            Thread32Next(all, &mut entry)?;
        }
    }
}

/// The beginning and the end of a long text.
#[derive(Default)]
struct Ends {
    first: Vec<u8>,
    last: VecDeque<u8>,
    left_out: usize,
}

impl Ends {
    fn add(&mut self, bytes: &[u8]) {
        let first = bytes.len().min(HALF - self.first.len());
        self.first.extend(&bytes[..first]);
        self.last.extend(&bytes[first..]);
        let extra = self.last.len().saturating_sub(HALF);
        self.last.drain(..extra);
        self.left_out += extra;
    }

    fn text(&mut self) -> String {
        let last = self.last.make_contiguous();
        if self.left_out == 0 {
            // A letter may lie on the border.
            return String::from_utf8_lossy(&[&self.first, &*last].concat()).into_owned();
        }
        let (first, last) = (
            String::from_utf8_lossy(&self.first),
            String::from_utf8_lossy(last),
        );
        format!("{first}\n[… {} bytes left out …]\n{last}", self.left_out)
    }
}

type Heard = Arc<Mutex<Ends>>;

fn listen(mut from: impl Read + Send + 'static) -> (Heard, JoinHandle<()>) {
    let heard = Heard::default();
    let own = heard.clone();
    let listening = thread::spawn(move || {
        let mut part = [0; 8192];
        while let Ok(length @ 1..) = from.read(&mut part) {
            own.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .add(&part[..length]);
        }
    });
    (heard, listening)
}

fn start(folder: &str, command: &str) -> Result<(Child, Job), Refusal> {
    let job = Job::new().map_err(crate::bin::refusal)?;
    let mut child = Command::new("powershell.exe")
        .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command"])
        .arg(format!("{BEFORE}{command}{AFTER}"))
        .current_dir(folder)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_SUSPENDED | CREATE_NO_WINDOW)
        .spawn()?;
    let process = HANDLE(child.as_raw_handle());
    let begun =
        unsafe { AssignProcessToJobObject(job.handle(), process) }.and_then(|()| wake(child.id()));
    if let Err(error) = begun {
        let _ = child.kill();
        let _ = child.wait();
        return Err(crate::bin::refusal(error));
    }
    Ok((child, job))
}

enum End {
    Own(Option<i32>),
    TooLong,
    Gone,
}

fn wait(child: &mut Child, limit: Duration, gone: &AtomicBool) -> io::Result<End> {
    let started = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(End::Own(status.code()));
        }
        if gone.load(Ordering::Relaxed) {
            return Ok(End::Gone);
        }
        if started.elapsed() >= limit {
            return Ok(End::TooLong);
        }
        thread::sleep(TICK);
    }
}

impl Tools {
    pub(crate) fn run_command(&self, args: &Args, gone: &AtomicBool) -> Result<Done, Refusal> {
        if !self.rights().commands {
            return Err(Refusal::NoCommands);
        }
        let (folder, command) = (args.text("folder")?, args.text("command")?);
        let limit = Duration::from_secs(args.number("timeout_seconds", USUAL, LONGEST)?);
        if command.trim().is_empty() {
            return Err(Refusal::arguments("command is empty"));
        }
        // Windows takes no longer line.
        if command.encode_utf16().count() > 30_000 {
            return Err(Refusal::TooLarge);
        }
        let place = self.place(folder, Want::Edit)?;
        match place.kind {
            Kind::Folder => {}
            Kind::Missing => return Err(Refusal::NotFound),
            _ => return Err(Refusal::NotAFolder),
        }
        let (mut child, job) = start(&place.path, command)?;
        let output = child.stdout.take().map(listen);
        let errors = child.stderr.take().map(listen);
        let end = wait(&mut child, limit, gone);
        job.end();
        let _ = child.wait();
        // With everything ended there is nobody left who could still write, but who knows.
        let patience = Instant::now() + Duration::from_secs(3);
        let mut truncated = false;
        let mut said = |heard: Option<(Heard, JoinHandle<()>)>| {
            let Some((heard, listening)) = heard else {
                return String::new();
            };
            while !listening.is_finished() && Instant::now() < patience {
                thread::sleep(TICK);
            }
            let mut heard = heard.lock().unwrap_or_else(PoisonError::into_inner);
            truncated |= heard.left_out > 0;
            heard.text()
        };
        let (output, errors) = (said(output), said(errors));
        let (code, timed_out) = match end? {
            End::Own(code) => (code, false),
            End::TooLong => (None, true),
            End::Gone => return Err(Refusal::Lost),
        };
        let value = json!({
            "exit_code": code,
            "timed_out": timed_out,
            "output": output,
            "errors": errors,
            "truncated": truncated,
        });
        Ok(Done::looked(value, place.path))
    }
}
