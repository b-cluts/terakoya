//! The terakoya's terminal: it holds one student's shell, in their own pod,
//! for the terminal window in the page.
//!
//! The page's window is a real terminal. What the student types goes to a
//! real shell here, and what the shell draws goes back. Editors work, and
//! `jj` behaves as it does anywhere.
//!
//! It is spoken to in plain requests, not over a connection held open, so
//! that everything between the browser and here can pass it along as it
//! passes anything else:
//!
//! ```text
//! POST /api/term/open     {"setup": "...", "cols": 80, "rows": 24}
//!                         empties the work folder, runs `setup` (a shell
//!                         script) in it, and starts a fresh shell there
//!                         -> {"session": n}
//! POST /api/term/input    {"session": n, "data": "ls\r"}
//! POST /api/term/resize   {"session": n, "cols": 100, "rows": 30}
//! GET  /api/term/output?session=n&from=k
//!                         waits up to 20 s for output past position k
//!                         -> {"from": k', "to": m, "data": "<base64>", "ended": bool}
//! POST /api/term/check    {"script": "..."}
//!                         runs a shell script in the work folder, for the
//!                         page to learn what state things are in
//!                         -> {"ok": bool, "stdout": "...", "stderr": "..."}
//! GET  /healthz
//! ```
//!
//! THE STUDENT HAS A SHELL HERE, so nothing in this program tries to limit
//! what `setup` and `check` may run: they can do no more than the student
//! can already type. What keeps the school safe is the pod around it: no
//! network, a read-only system, a user who owns nothing, limits on memory
//! and processes, and nobody else's work within reach. Never run this
//! outside such a pod.
//!
//! Settings, from the environment:
//!
//! ```text
//! TERAKOYA_TERM_LISTEN   address to listen on             (127.0.0.1:8001)
//! TERAKOYA_TERM_WORK     the folder the student works in  (/work)
//! TERAKOYA_TERM_SHELL    the shell to start               (/bin/bash)
//! ```

use serde::Deserialize;
use serde_json::json;
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

const MAX_BODY: usize = 256 * 1024;
/// How much of the shell's output is kept for a window that has fallen behind.
const KEEP: usize = 512 * 1024;
const WAIT: Duration = Duration::from_secs(20);
/// How long a desk's setup, or a check, may take. Most take a moment. The
/// kube pod's setup starts a practice cluster and waits for it to answer,
/// which on a small machine is the greater part of this.
const SCRIPT_TIME: Duration = Duration::from_secs(40);
const MAX_SCRIPT_OUTPUT: usize = 64 * 1024;

/// What the shell has written, as a window onto a stream: the bytes from
/// position `start` on.
#[derive(Default)]
struct Screen {
    start: u64,
    bytes: Vec<u8>,
    ended: bool,
}

struct Session {
    id: u64,
    child: Child,
    /// Our end of the terminal: written to type, read by the reader thread.
    master: File,
    screen: Arc<(Mutex<Screen>, Condvar)>,
}

struct Term {
    work: PathBuf,
    shell: String,
    session: Mutex<Option<Session>>,
    next: Mutex<u64>,
}

#[derive(Deserialize)]
struct Open {
    #[serde(default)]
    setup: String,
    #[serde(default)]
    cols: u16,
    #[serde(default)]
    rows: u16,
}

#[derive(Deserialize)]
struct Input {
    session: u64,
    data: String,
}

#[derive(Deserialize)]
struct Resize {
    session: u64,
    cols: u16,
    rows: u16,
}

#[derive(Deserialize)]
struct Check {
    script: String,
}

type Answer = (u16, serde_json::Value);

fn error(status: u16, text: &str) -> Answer {
    (status, json!({ "error": text }))
}

fn base64(data: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let n = (chunk[0] as u32) << 16 | (*chunk.get(1).unwrap_or(&0) as u32) << 8 | *chunk.get(2).unwrap_or(&0) as u32;
        out.push(ABC[(n >> 18) as usize & 63] as char);
        out.push(ABC[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { ABC[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { ABC[n as usize & 63] as char } else { '=' });
    }
    out
}

fn set_size(master: &File, cols: u16, rows: u16) {
    let size = libc::winsize {
        ws_row: rows.clamp(4, 200),
        ws_col: cols.clamp(20, 400),
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: a plain system call on a descriptor we own.
    unsafe {
        libc::ioctl(master.as_raw_fd(), libc::TIOCSWINSZ, &size);
    }
}

/// Kills a process and the whole group it leads.
fn kill_group(child: &Child) {
    // SAFETY: a plain system call; the id is our own unreaped child's.
    unsafe {
        libc::kill(-(child.id() as libc::pid_t), libc::SIGKILL);
    }
}

/// What every program the student runs is given.
fn surroundings(command: &mut Command, work: &Path) {
    command
        .env_clear()
        .env("HOME", work.join("home"))
        // The rest of the pod is read-only; editors and jj want somewhere
        // to put a scratch file.
        .env("TMPDIR", work.join("tmp"))
        .env("PATH", "/usr/local/bin:/usr/bin:/bin")
        .env("TERM", "xterm-256color")
        .env("LANG", "C.UTF-8")
        .env("EDITOR", "nano")
        // The shell writes each line it is given to a file as it goes, so
        // that a page can tell what has been run (a goal such as "look at
        // the log" leaves no other trace).
        .env("HISTFILE", work.join("home").join(".bash_history"))
        .env("PROMPT_COMMAND", "history -a")
        .env("PS1", "\\[\\e[2m\\]\\W\\[\\e[0m\\] $ ")
        // jj asks who you are before it will describe a change. A student
        // is not asked to configure anything before their first page.
        .env("JJ_USER", "A Student")
        .env("JJ_EMAIL", "student@terakoya.example")
        // Where there is cargo, it is never to go looking for the network:
        // a student's pod has none, and a project with no outside crates
        // needs none.
        .env("CARGO_NET_OFFLINE", "true");
}

impl Term {
    /// Where the student's repository and files are.
    fn desk(&self) -> PathBuf {
        self.work.join("desk")
    }

    /// Ends the session there is, if any, and everything it started.
    fn close(&self, held: &mut Option<Session>) {
        if let Some(mut old) = held.take() {
            kill_group(&old.child);
            let _ = old.child.wait();
            let (screen, changed) = &*old.screen;
            screen.lock().unwrap().ended = true;
            changed.notify_all();
        }
        // Anything that slipped its group: in the pod, every process but
        // this program and the pod's first is the student's.
        if std::process::id() != 1 && Path::new("/proc/1/cmdline").exists() && self.contained() {
            sweep();
        }
    }

    /// Are we in a pod of our own? Only then may strays be hunted: on
    /// somebody's desk machine, the other processes are theirs.
    fn contained(&self) -> bool {
        std::env::var("TERAKOYA_TERM_CONTAINED").is_ok_and(|v| v == "1")
    }

    /// A script run to its end, in the desk folder, with a time limit.
    fn script(&self, text: &str) -> std::io::Result<(bool, Vec<u8>, Vec<u8>)> {
        let mut command = Command::new("/bin/sh");
        surroundings(&mut command, &self.work);
        command
            .arg("-c")
            .arg(text)
            .current_dir(self.desk())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0);
        let mut child = command.spawn()?;
        let gather = |mut from: Box<dyn Read + Send>| {
            std::thread::spawn(move || {
                let mut kept = Vec::new();
                let mut buf = [0u8; 8192];
                while let Ok(n) = from.read(&mut buf) {
                    if n == 0 {
                        break;
                    }
                    let room = MAX_SCRIPT_OUTPUT.saturating_sub(kept.len());
                    kept.extend_from_slice(&buf[..n.min(room)]);
                }
                kept
            })
        };
        let out = gather(Box::new(child.stdout.take().expect("piped")));
        let err = gather(Box::new(child.stderr.take().expect("piped")));
        let began = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait()? {
                break Some(status);
            }
            if began.elapsed() >= SCRIPT_TIME {
                break None;
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        kill_group(&child);
        let status = match status {
            Some(status) => Some(status),
            None => child.wait().ok().and(None),
        };
        Ok((status.is_some_and(|s| s.success()), out.join().unwrap_or_default(), err.join().unwrap_or_default()))
    }

    fn open(&self, ask: Open) -> Answer {
        let mut held = self.session.lock().unwrap();
        self.close(&mut held);

        // A clean desk, and a home that is not the desk.
        for folder in [self.desk(), self.work.join("home"), self.work.join("tmp")] {
            let _ = std::fs::remove_dir_all(&folder);
            if let Err(e) = std::fs::create_dir_all(&folder) {
                eprintln!("terakoya-terminal: {}: {e}", folder.display());
                return error(500, "the desk could not be cleared");
            }
        }
        if !ask.setup.trim().is_empty() {
            match self.script(&ask.setup) {
                Ok((true, _, _)) => {}
                Ok((false, out, err)) => {
                    eprintln!(
                        "terakoya-terminal: setting the desk failed:\n{}{}",
                        String::from_utf8_lossy(&out),
                        String::from_utf8_lossy(&err)
                    );
                    return error(500, "the desk could not be set for this page");
                }
                Err(e) => {
                    eprintln!("terakoya-terminal: {e}");
                    return error(500, "the desk could not be set for this page");
                }
            }
        }

        let (master, slave) = match pty() {
            Ok(pair) => pair,
            Err(e) => {
                eprintln!("terakoya-terminal: no terminal to be had: {e}");
                return error(500, "no terminal could be made");
            }
        };
        let master = File::from(master);
        set_size(&master, if ask.cols == 0 { 80 } else { ask.cols }, if ask.rows == 0 { 24 } else { ask.rows });

        let mut command = Command::new(&self.shell);
        surroundings(&mut command, &self.work);
        let ends = (slave.try_clone(), slave.try_clone());
        let (Ok(out), Ok(err)) = ends else {
            return error(500, "no terminal could be made");
        };
        command.current_dir(self.desk()).stdin(Stdio::from(slave)).stdout(Stdio::from(out)).stderr(Stdio::from(err));
        if self.shell.ends_with("bash") {
            command.args(["--noprofile", "--norc"]);
        }
        // SAFETY: only system calls between fork and exec. A session of its
        // own makes the shell the leader of its process group and lets it
        // take the terminal as its controlling one, which job control and
        // Ctrl+C need.
        unsafe {
            command.pre_exec(|| {
                if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let child = match command.spawn() {
            Ok(child) => child,
            Err(e) => {
                eprintln!("terakoya-terminal: {}: {e}", self.shell);
                return error(500, "the shell could not be started");
            }
        };

        let screen = Arc::new((Mutex::new(Screen::default()), Condvar::new()));
        let mut reading = match master.try_clone() {
            Ok(file) => file,
            Err(_) => return error(500, "no terminal could be made"),
        };
        let into = screen.clone();
        std::thread::spawn(move || {
            let mut buf = [0u8; 8192];
            loop {
                // Ends with an error when the shell and all it started are gone.
                let n = match reading.read(&mut buf) {
                    Ok(n) if n > 0 => n,
                    _ => break,
                };
                let (screen, changed) = &*into;
                let mut screen = screen.lock().unwrap();
                screen.bytes.extend_from_slice(&buf[..n]);
                if screen.bytes.len() > KEEP {
                    let drop = screen.bytes.len() - KEEP;
                    screen.bytes.drain(..drop);
                    screen.start += drop as u64;
                }
                changed.notify_all();
            }
            let (screen, changed) = &*into;
            screen.lock().unwrap().ended = true;
            changed.notify_all();
        });

        let id = {
            let mut next = self.next.lock().unwrap();
            *next += 1;
            *next
        };
        *held = Some(Session { id, child, master, screen });
        (200, json!({ "session": id }))
    }

    fn input(&self, ask: Input) -> Answer {
        let held = self.session.lock().unwrap();
        match held.as_ref().filter(|s| s.id == ask.session) {
            Some(session) => match (&session.master).write_all(ask.data.as_bytes()) {
                Ok(()) => (200, json!({ "ok": true })),
                Err(_) => error(410, "that shell has ended"),
            },
            None => error(410, "that shell has ended"),
        }
    }

    fn resize(&self, ask: Resize) -> Answer {
        let held = self.session.lock().unwrap();
        match held.as_ref().filter(|s| s.id == ask.session) {
            Some(session) => {
                set_size(&session.master, ask.cols, ask.rows);
                (200, json!({ "ok": true }))
            }
            None => error(410, "that shell has ended"),
        }
    }

    /// Output past `from`, waiting a while if there is none yet.
    fn output(&self, session: u64, from: u64, wait: Duration) -> Answer {
        let screen = {
            let held = self.session.lock().unwrap();
            match held.as_ref().filter(|s| s.id == session) {
                Some(found) => found.screen.clone(),
                None => return error(410, "that shell has ended"),
            }
        };
        let (screen, changed) = &*screen;
        let mut seen = screen.lock().unwrap();
        let deadline = Instant::now() + wait;
        loop {
            let end = seen.start + seen.bytes.len() as u64;
            if end > from || seen.ended {
                // A window that fell too far behind starts from what is kept.
                let begin = from.clamp(seen.start, end);
                let data = &seen.bytes[(begin - seen.start) as usize..];
                return (200, json!({ "from": begin, "to": end, "data": base64(data), "ended": seen.ended }));
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return (200, json!({ "from": from, "to": end, "data": "", "ended": false }));
            }
            seen = changed.wait_timeout(seen, left).unwrap().0;
        }
    }

    fn check(&self, ask: Check) -> Answer {
        if !self.desk().is_dir() {
            return error(409, "no desk has been set yet");
        }
        match self.script(&ask.script) {
            Ok((ok, out, err)) => (
                200,
                json!({ "ok": ok, "stdout": String::from_utf8_lossy(&out), "stderr": String::from_utf8_lossy(&err) }),
            ),
            Err(e) => {
                eprintln!("terakoya-terminal: {e}");
                error(500, "the check could not be run")
            }
        }
    }

    fn handle(&self, method: &str, path: &str, query: &str, body: &[u8]) -> Answer {
        fn read<'a, T: Deserialize<'a>>(body: &'a [u8]) -> Result<T, Answer> {
            serde_json::from_slice(body).map_err(|_| error(400, "that is not what this expects"))
        }
        let number = |name: &str| -> Option<u64> {
            query.split('&').filter_map(|pair| pair.split_once('=')).find(|(k, _)| *k == name).and_then(|(_, v)| v.parse().ok())
        };
        let done = |r: Result<Answer, Answer>| r.unwrap_or_else(|e| e);
        // The same program serves the jj pod, the cargo pod and the kube
        // pod, and the keeper tells them apart by the path. Here they are
        // one.
        let renamed = path
            .strip_prefix("/api/cargo/")
            .or_else(|| path.strip_prefix("/api/kube/"))
            .map(|rest| format!("/api/term/{rest}"));
        let path = renamed.as_deref().unwrap_or(path);
        match (method, path) {
            ("GET", "/healthz") => (200, json!("ok")),
            ("POST", "/api/term/open") => done(read(body).map(|ask| self.open(ask))),
            ("POST", "/api/term/input") => done(read(body).map(|ask| self.input(ask))),
            ("POST", "/api/term/resize") => done(read(body).map(|ask| self.resize(ask))),
            ("POST", "/api/term/check") => done(read(body).map(|ask| self.check(ask))),
            ("GET", "/api/term/output") => match (number("session"), number("from")) {
                (Some(session), Some(from)) => self.output(session, from, WAIT),
                _ => error(400, "session and from are needed"),
            },
            _ => error(404, "no such endpoint"),
        }
    }
}

/// A new terminal: `(our end, the shell's end)`.
fn pty() -> std::io::Result<(OwnedFd, OwnedFd)> {
    let (mut master, mut slave) = (0, 0);
    // SAFETY: openpty fills in two descriptors, which we then own.
    unsafe {
        if libc::openpty(&mut master, &mut slave, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) != 0 {
            return Err(std::io::Error::last_os_error());
        }
        // Neither end may leak into other programs we start: one that held
        // the shell's end open would hide the shell's leaving from us. (The
        // shell gets its three copies made for it, which are not so marked.)
        libc::fcntl(master, libc::F_SETFD, libc::FD_CLOEXEC);
        libc::fcntl(slave, libc::F_SETFD, libc::FD_CLOEXEC);
        Ok((OwnedFd::from_raw_fd(master), OwnedFd::from_raw_fd(slave)))
    }
}

/// Kills every process but this one and the first. Only ever called in a
/// pod of our own, between sessions.
fn sweep() {
    let me = std::process::id();
    let Ok(entries) = std::fs::read_dir("/proc") else { return };
    for entry in entries.flatten() {
        if let Some(pid) = entry.file_name().to_str().and_then(|n| n.parse::<u32>().ok()) {
            if pid != 1 && pid != me {
                // SAFETY: a plain system call.
                unsafe {
                    libc::kill(pid as libc::pid_t, libc::SIGKILL);
                }
            }
        }
    }
}

/// When this is the first process in a container it splits in two, as the
/// runner does (see runner/src/main.rs): the first process stays behind to
/// collect the dead, and the child carries on as the terminal. Says whether
/// it did.
fn tend_the_orphans() -> bool {
    // SAFETY: plain system calls, made before any thread is started.
    unsafe {
        if libc::getpid() != 1 {
            return false;
        }
        let child = libc::fork();
        if child < 0 {
            return false;
        }
        if child == 0 {
            return true;
        }
        let _ = ctrlc::set_handler(move || {
            libc::kill(child, libc::SIGTERM);
        });
        loop {
            let mut status = 0;
            let ended = libc::waitpid(-1, &mut status, 0);
            if ended == child {
                std::process::exit(if libc::WIFEXITED(status) { libc::WEXITSTATUS(status) } else { 1 });
            }
            if ended < 0 && std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
                std::process::exit(1);
            }
        }
    }
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn main() {
    if tend_the_orphans() {
        std::env::set_var("TERAKOYA_TERM_CONTAINED", "1");
    }
    let listen = env("TERAKOYA_TERM_LISTEN").unwrap_or_else(|| "127.0.0.1:8001".into());
    let term = Arc::new(Term {
        work: PathBuf::from(env("TERAKOYA_TERM_WORK").unwrap_or_else(|| "/work".into())),
        shell: env("TERAKOYA_TERM_SHELL").unwrap_or_else(|| "/bin/bash".into()),
        session: Mutex::new(None),
        next: Mutex::new(0),
    });
    let server = match tiny_http::Server::http(&listen) {
        Ok(server) => Arc::new(server),
        Err(e) => {
            eprintln!("terakoya-terminal: cannot listen on {listen}: {e}");
            std::process::exit(1);
        }
    };
    println!("the terminal is at http://{listen}, working in {}", term.work.display());
    let _ = ctrlc::set_handler(|| std::process::exit(0));

    // A window waiting for output holds a thread for up to 20 s, so there
    // are several; one student has one window, or a few.
    let workers: Vec<_> = (0..8)
        .map(|_| {
            let (server, term) = (server.clone(), term.clone());
            std::thread::spawn(move || {
                while let Ok(mut request) = server.recv() {
                    let mut body = Vec::new();
                    let read = request.as_reader().take(MAX_BODY as u64 + 1).read_to_end(&mut body);
                    let (status, answer) = if read.is_err() || body.len() > MAX_BODY {
                        error(413, "too much")
                    } else {
                        let (path, query) = match request.url().split_once('?') {
                            Some((path, query)) => (path.to_string(), query.to_string()),
                            None => (request.url().to_string(), String::new()),
                        };
                        term.handle(request.method().as_str(), &path, &query, &body)
                    };
                    let kind = tiny_http::Header::from_bytes("Content-Type", "application/json").expect("plain header");
                    let _ = request
                        .respond(tiny_http::Response::from_string(answer.to_string()).with_status_code(status).with_header(kind));
                }
            })
        })
        .collect();
    for worker in workers {
        let _ = worker.join();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn term() -> Term {
        static NEXT: Mutex<u64> = Mutex::new(0);
        let n = {
            let mut next = NEXT.lock().unwrap();
            *next += 1;
            *next
        };
        let work = std::env::temp_dir().join(format!("terakoya-terminal-test-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&work);
        std::fs::create_dir_all(&work).unwrap();
        Term { work, shell: "/bin/sh".into(), session: Mutex::new(None), next: Mutex::new(0) }
    }

    fn post(t: &Term, path: &str, body: serde_json::Value) -> Answer {
        t.handle("POST", path, "", body.to_string().as_bytes())
    }

    fn unbase64(text: &str) -> Vec<u8> {
        let value = |c: u8| match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            _ => 63,
        };
        let mut out = Vec::new();
        for chunk in text.as_bytes().chunks(4) {
            let n = chunk.iter().fold(0u32, |n, &c| n << 6 | if c == b'=' { 0 } else { value(c) as u32 });
            let pad = chunk.iter().filter(|&&c| c == b'=').count();
            out.extend_from_slice(&n.to_be_bytes()[1..4 - pad]);
        }
        out
    }

    /// Reads the screen until `wanted` has appeared, or gives up.
    fn until(t: &Term, session: u64, wanted: &str) -> String {
        let mut all = Vec::new();
        let mut from = 0;
        let began = Instant::now();
        while began.elapsed() < Duration::from_secs(10) {
            let (status, got) = t.output(session, from, Duration::from_millis(300));
            assert_eq!(status, 200);
            all.extend_from_slice(&unbase64(got["data"].as_str().unwrap()));
            from = got["to"].as_u64().unwrap();
            if String::from_utf8_lossy(&all).contains(wanted) || got["ended"] == true {
                break;
            }
        }
        String::from_utf8_lossy(&all).into_owned()
    }

    fn open(t: &Term, setup: &str) -> u64 {
        let (status, got) = post(t, "/api/term/open", json!({ "setup": setup, "cols": 80, "rows": 24 }));
        assert_eq!(status, 200, "{got}");
        got["session"].as_u64().unwrap()
    }

    #[test]
    fn base64_is_base64() {
        for text in ["", "a", "ab", "abc", "hello, world"] {
            assert_eq!(unbase64(&base64(text.as_bytes())), text.as_bytes());
        }
        assert_eq!(base64(b"hello"), "aGVsbG8=");
    }

    #[test]
    fn what_is_typed_reaches_a_real_shell_on_a_real_terminal() {
        let t = term();
        let s = open(&t, "echo set > made-by-setup");
        post(&t, "/api/term/input", json!({ "session": s, "data": "cat made-by-setup; tty; echo done-$((40+2))\r" }));
        let seen = until(&t, s, "done-42\r\n");
        assert!(seen.contains("set\r\n"), "{seen:?}");
        assert!(seen.contains("/dev/pts/"), "the shell should be on a terminal: {seen:?}");
    }

    #[test]
    fn the_shell_knows_the_windows_size_and_its_changes() {
        let t = term();
        let s = open(&t, "");
        post(&t, "/api/term/input", json!({ "session": s, "data": "stty size; echo one-$((40+2))\r" }));
        assert!(until(&t, s, "one-42\r\n").contains("24 80"));
        post(&t, "/api/term/resize", json!({ "session": s, "cols": 100, "rows": 30 }));
        post(&t, "/api/term/input", json!({ "session": s, "data": "stty size; echo two-$((40+2))\r" }));
        assert!(until(&t, s, "two-42\r\n").contains("30 100"));
    }

    #[test]
    fn ctrl_c_stops_a_program_and_not_the_shell() {
        let t = term();
        let s = open(&t, "");
        post(&t, "/api/term/input", json!({ "session": s, "data": "sleep 30\r" }));
        std::thread::sleep(Duration::from_millis(300));
        post(&t, "/api/term/input", json!({ "session": s, "data": "\u{3}" }));
        post(&t, "/api/term/input", json!({ "session": s, "data": "echo still-here-$((40+2))\r" }));
        assert!(until(&t, s, "still-here-42\r\n").contains("still-here-42\r\n"));
    }

    #[test]
    fn opening_again_clears_the_desk_and_ends_the_old_shell() {
        let t = term();
        let first = open(&t, "");
        post(&t, "/api/term/input", json!({ "session": first, "data": "echo mine > left-behind; echo ok-$((40+2))\r" }));
        until(&t, first, "ok-42\r\n");
        let second = open(&t, "");
        assert_ne!(first, second);
        assert_eq!(post(&t, "/api/term/input", json!({ "session": first, "data": "x" })).0, 410);
        assert_eq!(t.output(first, 0, Duration::from_millis(10)).0, 410);
        let (_, got) = post(&t, "/api/term/check", json!({ "script": "ls -A | wc -l" }));
        assert_eq!(got["stdout"].as_str().unwrap().trim(), "0");
    }

    #[test]
    fn programs_are_given_a_scratch_folder_that_exists() {
        let t = term();
        open(&t, "");
        let (_, got) = post(&t, "/api/term/check", json!({ "script": "test -d \"$TMPDIR\" && touch \"$TMPDIR/x\" && test -d \"$HOME\"" }));
        assert_eq!(got["ok"], true, "{got}");
    }

    #[test]
    fn a_check_reports_what_it_found() {
        let t = term();
        assert_eq!(post(&t, "/api/term/check", json!({ "script": "true" })).0, 409, "no desk yet");
        open(&t, "echo one > a; echo two > b");
        let (status, got) = post(&t, "/api/term/check", json!({ "script": "cat a b; echo oops >&2; test -f a" }));
        assert_eq!(status, 200);
        assert_eq!((got["ok"].as_bool(), got["stdout"].as_str(), got["stderr"].as_str()), (Some(true), Some("one\ntwo\n"), Some("oops\n")));
        assert_eq!(post(&t, "/api/term/check", json!({ "script": "test -f nothing" })).1["ok"], false);
    }

    #[test]
    fn a_setup_that_fails_opens_nothing() {
        let t = term();
        assert_eq!(post(&t, "/api/term/open", json!({ "setup": "exit 3" })).0, 500);
        assert!(t.session.lock().unwrap().is_none());
    }

    #[test]
    fn leaving_the_shell_is_noticed() {
        let t = term();
        let s = open(&t, "");
        post(&t, "/api/term/input", json!({ "session": s, "data": "exit\r" }));
        let began = Instant::now();
        loop {
            let (_, got) = t.output(s, 0, Duration::from_millis(200));
            if got["ended"] == true {
                break;
            }
            assert!(began.elapsed() < Duration::from_secs(10), "the shell's end was never seen");
        }
    }

    #[test]
    fn requests_are_checked() {
        let t = term();
        assert_eq!(t.handle("GET", "/healthz", "", b"").0, 200);
        assert_eq!(t.handle("POST", "/api/term/open", "", b"not json").0, 400);
        assert_eq!(t.handle("GET", "/api/term/output", "session=1", b"").0, 400);
        assert_eq!(t.handle("GET", "/api/term/output", "session=1&from=0", b"").0, 410);
        assert_eq!(t.handle("GET", "/api/run", "", b"").0, 404);
    }
}
