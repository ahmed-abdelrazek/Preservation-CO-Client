use super::Action;
use crate::world_ui::{EditTarget, View};
use std::{
    io::{self, Read, Write},
    os::{fd::OwnedFd, unix::net::UnixStream},
    process::{Child, Command, Stdio},
    sync::mpsc::{Receiver, SyncSender, sync_channel},
    thread,
    time::{Duration, Instant},
};

const MAX_BYTES: usize = 32 * 1024;
const TIMEOUT: Duration = Duration::from_secs(1);

struct Request {
    target: EditTarget,
    action: Action,
    text: Option<String>,
    deadline: Instant,
}

struct Channels {
    requests: SyncSender<Request>,
    replies: Receiver<Request>,
}

#[derive(Default)]
pub struct Worker(Option<Channels>);

impl Worker {
    pub fn request(&mut self, view: &View, action: Action) {
        let Some(target) = view.edit_target() else {
            return;
        };
        let text = match action {
            Action::Paste => None,
            _ => {
                let Some(text) = view.handle_edit_copy() else {
                    return;
                };
                Some(text)
            }
        };
        if self.0.is_none() {
            self.0 = start();
        }
        if let Some(channels) = &self.0 {
            let _ = channels.requests.try_send(Request {
                target,
                action,
                text,
                deadline: Instant::now() + TIMEOUT,
            });
        }
    }

    pub fn poll(&self, view: &mut View, active: bool) {
        let Some(channels) = &self.0 else { return };
        while let Ok(reply) = channels.replies.try_recv() {
            if !active
                || Instant::now() >= reply.deadline
                || view.edit_target() != Some(reply.target)
            {
                continue;
            }
            match reply.action {
                Action::Cut => view.finish_cut(true),
                Action::Paste => {
                    if let Some(text) = reply.text.filter(|s| !s.is_empty()) {
                        view.handle_edit_paste(&text);
                    }
                }
                Action::Copy => {}
            }
        }
    }
}

fn start() -> Option<Channels> {
    let (requests, jobs) = sync_channel::<Request>(4);
    let (results, replies) = sync_channel(4);
    thread::Builder::new()
        .name("clipboard".into())
        .spawn(move || {
            let mut fallback = None;
            for mut job in jobs {
                if Instant::now() >= job.deadline {
                    continue;
                }
                let Ok(text) = transfer(job.text.as_deref(), job.deadline, &mut fallback) else {
                    continue;
                };
                if !matches!(job.action, Action::Copy) {
                    job.text = text;
                    if results.send(job).is_err() {
                        break;
                    }
                }
            }
        })
        .ok()?;
    Some(Channels { requests, replies })
}

fn transfer(
    input: Option<&str>,
    deadline: Instant,
    fallback: &mut Option<String>,
) -> io::Result<Option<String>> {
    let helpers: &[(&str, &[&str])] = if input.is_some() {
        &[
            ("wl-copy", &[]),
            ("xclip", &["-selection", "clipboard"]),
            ("xsel", &["--clipboard", "--input"]),
        ]
    } else {
        &[
            ("wl-paste", &["--no-newline"]),
            ("xclip", &["-selection", "clipboard", "-o"]),
            ("xsel", &["--clipboard", "--output"]),
        ]
    };
    let mut failed = false;
    for (program, args) in helpers {
        match run(Command::new(program).args(*args), input, deadline) {
            Ok(text) => return Ok(text),
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) if e.kind() == io::ErrorKind::InvalidData || Instant::now() >= deadline => {
                return Err(e);
            }
            Err(_) => failed = true,
        }
    }
    if failed {
        return Err(io::Error::other("clipboard helper failed"));
    }
    // Keep in-game copy/paste available on systems without clipboard tools.
    if let Some(text) = input {
        *fallback = Some(text.to_owned());
    }
    Ok(fallback.clone())
}

fn remaining(deadline: Instant) -> io::Result<Duration> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|d| !d.is_zero())
        .ok_or_else(|| io::ErrorKind::TimedOut.into())
}

fn run(cmd: &mut Command, input: Option<&str>, deadline: Instant) -> io::Result<Option<String>> {
    remaining(deadline)?;
    // A socket pair lets us time out even when a descendant holds stdout open.
    let (mut local, remote) = UnixStream::pair()?;
    let remote = Stdio::from(OwnedFd::from(remote));
    cmd.stderr(Stdio::null());
    if input.is_some() {
        cmd.stdin(remote).stdout(Stdio::null());
    } else {
        cmd.stdout(remote).stdin(Stdio::null());
    }
    let mut child = cmd.spawn()?;
    // Command retains its own copy of the descriptor across spawns.
    cmd.stdout(Stdio::null()).stdin(Stdio::null());
    let result = exchange(&mut child, &mut local, input, deadline);
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}

fn exchange(
    child: &mut Child,
    stream: &mut UnixStream,
    input: Option<&str>,
    deadline: Instant,
) -> io::Result<Option<String>> {
    let result = if let Some(text) = input {
        stream.set_write_timeout(Some(remaining(deadline)?))?;
        stream.write_all(text.as_bytes())?;
        stream.shutdown(std::net::Shutdown::Write)?;
        None
    } else {
        let mut bytes = Vec::new();
        let mut chunk = [0; 4096];
        loop {
            stream.set_read_timeout(Some(remaining(deadline)?))?;
            let n = stream.read(&mut chunk)?;
            if n == 0 {
                break;
            }
            if bytes.len() + n > MAX_BYTES {
                return Err(io::ErrorKind::InvalidData.into());
            }
            bytes.extend_from_slice(&chunk[..n]);
        }
        Some(String::from_utf8(bytes).map_err(|_| io::ErrorKind::InvalidData)?)
    };
    loop {
        if let Some(status) = child.try_wait()? {
            return if status.success() {
                Ok(result)
            } else {
                Err(io::Error::other("clipboard command failed"))
            };
        }
        thread::sleep(remaining(deadline)?.min(Duration::from_millis(5)));
    }
}

#[test]
fn helpers_bound_output_and_runtime_and_detect_failed_writes() {
    let deadline = || Instant::now() + Duration::from_secs(2);
    assert_eq!(
        run(Command::new("printf").arg("مرحبا"), None, deadline())
            .unwrap()
            .as_deref(),
        Some("مرحبا")
    );
    assert!(run(&mut Command::new("cat"), Some("text"), deadline()).is_ok());
    assert!(run(&mut Command::new("false"), Some("text"), deadline()).is_err());
    assert_eq!(
        run(
            Command::new("head").args(["-c", "32769", "/dev/zero"]),
            None,
            deadline()
        )
        .unwrap_err()
        .kind(),
        io::ErrorKind::InvalidData
    );
    let start = Instant::now();
    assert!(
        run(
            Command::new("sleep").arg("10"),
            None,
            start + Duration::from_millis(100)
        )
        .is_err()
    );
    assert!(start.elapsed() < Duration::from_secs(3));
}
