//! The terakoya's runner: it compiles and runs the Rust programs students
//! write in the pages.
//!
//! It answers one request:
//!
//! ```text
//! POST /api/run   {"lang": "rust", "code": "...", "stdin": "...", "build_only": false}
//!   -> 200        {"stage": "compile" | "run", "ok": bool, "timed_out": bool,
//!                  "stdout": "...", "stderr": "..."}
//! ```
//!
//! and `GET /healthz`, which says `ok`.
//!
//! THIS PROGRAM RUNS CODE WRITTEN BY STRANGERS. What it does about that:
//!
//! - Each program gets a folder of its own, removed afterwards.
//! - The compiler gets a time limit. The student's program gets a time limit,
//!   a CPU limit, a memory limit and a limit on the size of any file it
//!   writes, and can be given a limit on how many processes it may start.
//!   It is given no environment.
//! - Whatever the program started is killed with it. In a container of its
//!   own, the runner also hunts down anything that slipped away.
//! - Only so many programs run at once (`TERAKOYA_RUNNER_SLOTS`).
//!
//! What it does NOT do, and so what must be done around it:
//!
//! - It does not stop the program reaching the network. Put it where there
//!   is no network to reach (the cluster's NetworkPolicy does this).
//! - It does not hide the machine's files. Run it in a container with a
//!   read-only root, as a user who owns nothing, holding no secrets.
//! - The student's program runs as the same user as this one. It can stop
//!   this program (the cluster starts it again), and while two programs run
//!   at once, one could read the other's folder.
//!
//! So: never run it on a machine you care about, outside a container. The
//! manifests in deploy/k3s/ are the place it is meant for.
//!
//! Settings, from the environment:
//!
//! ```text
//! TERAKOYA_RUNNER_LISTEN   address to listen on              (127.0.0.1:8001)
//! TERAKOYA_RUNNER_WORK     folder to build and run in        (the system's temp folder)
//! TERAKOYA_RUNNER_SLOTS    programs running at once          (2)
//! TERAKOYA_RUNNER_RUSTC    the compiler to call              (rustc)
//! TERAKOYA_RUNNER_PROCESSES  most processes and threads the runner's user
//!                          may have at once                  (no limit)
//! ```

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

const MAX_BODY: usize = 160 * 1024;
const MAX_SOURCE: usize = 64 * 1024;
const MAX_OUTPUT: usize = 64 * 1024;

/// The limits put around one program.
#[derive(Clone)]
struct Limits {
    compile: Duration,
    run: Duration,
    /// Address space for the student's program, in bytes.
    memory: u64,
    /// The largest file the compiler or the program may write, in bytes.
    file: u64,
    /// Processes and threads the user may have at once, if limited. The
    /// count is of everything that user runs on the whole machine, so it is
    /// only worth setting where the runner has a user to itself.
    processes: Option<u64>,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            compile: Duration::from_secs(30),
            run: Duration::from_secs(5),
            memory: 512 * 1024 * 1024,
            file: 64 * 1024 * 1024,
            processes: None,
        }
    }
}

struct Runner {
    work: PathBuf,
    rustc: String,
    limits: Limits,
    next: AtomicU64,
    floor: Floor,
}

#[derive(Deserialize)]
struct Ask {
    lang: String,
    code: String,
    #[serde(default)]
    stdin: String,
    #[serde(default)]
    build_only: bool,
}

#[derive(Serialize, Debug)]
struct Outcome {
    stage: &'static str,
    ok: bool,
    timed_out: bool,
    stdout: String,
    stderr: String,
}

/// What one finished (or stopped) process left behind.
struct Ended {
    ok: bool,
    timed_out: bool,
    /// Why the system stopped it, when it did and left no word of its own.
    note: Option<&'static str>,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

fn clip(data: &[u8]) -> String {
    let mut text = String::from_utf8_lossy(&data[..data.len().min(MAX_OUTPUT)]).into_owned();
    if data.len() > MAX_OUTPUT {
        text.push_str("\n(the rest was cut off)\n");
    }
    text
}

/// What has been read from one of a program's pipes so far.
struct Gathered {
    kept: Arc<Mutex<Vec<u8>>>,
    done: mpsc::Receiver<()>,
}

/// Reads everything, keeping only the first part. It goes on reading after
/// that so the writer is never left stuck with a full pipe.
fn gather(mut from: impl Read + Send + 'static) -> Gathered {
    let kept = Arc::new(Mutex::new(Vec::new()));
    let (finished, done) = mpsc::channel();
    let into = kept.clone();
    std::thread::spawn(move || {
        let mut buf = [0u8; 8192];
        while let Ok(n) = from.read(&mut buf) {
            if n == 0 {
                break;
            }
            let mut kept = into.lock().unwrap();
            let room = (MAX_OUTPUT + 1).saturating_sub(kept.len());
            kept.extend_from_slice(&buf[..n.min(room)]);
        }
        let _ = finished.send(());
    });
    Gathered { kept, done }
}

impl Gathered {
    /// What was read. The pipe closes when the last process holding it is
    /// gone; if one has slipped away and holds it still, do not wait for it.
    fn take(self) -> Vec<u8> {
        let _ = self.done.recv_timeout(Duration::from_secs(2));
        std::mem::take(&mut *self.kept.lock().unwrap())
    }
}

/// Kills the process and everything it started. Each program is put in a
/// process group of its own, so the group is all of it.
fn kill_all(child: &Child) {
    // SAFETY: a plain system call. The id is our own child's, still unreaped.
    unsafe {
        libc::kill(-(child.id() as libc::pid_t), libc::SIGKILL);
    }
}

/// `what` is one of libc's RLIMIT_ numbers. Their type differs between C
/// libraries, hence the conversions.
fn limit(what: i64, to: u64) -> std::io::Result<()> {
    let lim = libc::rlimit { rlim_cur: to as libc::rlim_t, rlim_max: to as libc::rlim_t };
    // SAFETY: a plain system call with a valid pointer.
    if unsafe { libc::setrlimit(what as _, &lim) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// The process groups of the programs now running, and whether this runner
/// has a container to itself. Held while a program is started and while
/// strays are hunted, so the hunt never meets a program half-started.
struct Floor {
    contained: bool,
    groups: Mutex<HashSet<u32>>,
}

impl Floor {
    /// Kills every process that belongs to no program now running.
    ///
    /// Killing a program's group gets all it started, except a process that
    /// has moved itself to a group of its own. Such a one would live on,
    /// holding a slot's pipes. In a container of our own, every process is
    /// this runner, the first process, or part of some running program;
    /// anything else is a stray. Outside a container the other processes are
    /// somebody's, and this does nothing.
    fn sweep(&self) {
        if !self.contained {
            return;
        }
        let groups = self.groups.lock().unwrap();
        let me = std::process::id();
        let Ok(entries) = fs::read_dir("/proc") else { return };
        for entry in entries.flatten() {
            let Some(pid) = entry.file_name().to_str().and_then(|n| n.parse::<u32>().ok()) else { continue };
            if pid == 1 || pid == me {
                continue;
            }
            // "pid (name) state parent group ...": the name may hold anything,
            // so count from the last bracket.
            let Ok(stat) = fs::read_to_string(entry.path().join("stat")) else { continue };
            let group = stat.rsplit(')').next().and_then(|rest| rest.split_whitespace().nth(2)).and_then(|g| g.parse::<u32>().ok());
            if group.is_some_and(|g| !groups.contains(&g)) {
                // SAFETY: a plain system call.
                unsafe {
                    libc::kill(pid as libc::pid_t, libc::SIGKILL);
                }
            }
        }
    }
}

/// Starts the command in its own process group, feeds it `stdin`, and waits
/// for it, but no longer than `within`.
fn watch(floor: &Floor, mut command: Command, stdin: &[u8], within: Duration) -> std::io::Result<Ended> {
    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).process_group(0);
    let mut child = {
        let mut groups = floor.groups.lock().unwrap();
        let child = command.spawn()?;
        groups.insert(child.id());
        child
    };

    let mut pipe = child.stdin.take().expect("stdin was piped");
    let input = stdin.to_vec();
    // A program that never reads must not hold us up, so this has its own thread.
    std::thread::spawn(move || {
        let _ = pipe.write_all(&input);
    });
    let stdout = gather(child.stdout.take().expect("stdout was piped"));
    let stderr = gather(child.stderr.take().expect("stderr was piped"));

    let began = Instant::now();
    let waited = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ok((Some(status), false)),
            Ok(None) if began.elapsed() >= within => break Ok((None, true)),
            Ok(None) => std::thread::sleep(Duration::from_millis(10)),
            Err(e) => break Err(e),
        }
    };
    // Also when it ended by itself: anything it left running holds the pipes
    // open, and must not outlive it in any case.
    kill_all(&child);
    let status = match waited {
        Ok((Some(status), _)) => Ok(status),
        _ => child.wait(),
    };
    floor.groups.lock().unwrap().remove(&child.id());
    floor.sweep();
    let (status, timed_out) = (status?, matches!(waited, Ok((None, true))));
    let note = match status.signal() {
        _ if timed_out => None,
        Some(libc::SIGXFSZ) => Some("(stopped: the program wrote a file larger than is allowed here)\n"),
        Some(libc::SIGXCPU) => Some("(stopped: the program used more processor time than is allowed here)\n"),
        Some(libc::SIGKILL) => Some("(stopped by the system, most likely for using more memory than is allowed here)\n"),
        Some(libc::SIGSEGV) => Some("(stopped: the program reached for memory that was not its own)\n"),
        _ => None,
    };
    Ok(Ended { ok: !timed_out && status.success(), timed_out, note, stdout: stdout.take(), stderr: stderr.take() })
}

impl Runner {
    fn run_rust(&self, code: &str, stdin: &str, build_only: bool) -> Result<Outcome, String> {
        let n = self.next.fetch_add(1, Ordering::Relaxed);
        let dir = self.work.join(format!("terakoya-{}-{n}", std::process::id()));
        fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let outcome = self.run_in(&dir, code, stdin, build_only);
        let _ = fs::remove_dir_all(&dir);
        outcome.map_err(|e| e.to_string())
    }

    fn run_in(&self, dir: &Path, code: &str, stdin: &str, build_only: bool) -> std::io::Result<Outcome> {
        fs::write(dir.join("main.rs"), code)?;
        let limits = self.limits.clone();

        // `-A unused` keeps the compiler from remarking on names a beginner
        // has made but not used yet. Every other warning still shows. These
        // are the same flags tools/check-rust.py checks the pages with.
        let mut build = Command::new(&self.rustc);
        build
            .args(["--edition", "2021", "--color", "never", "-A", "unused", "-o", "program", "main.rs"])
            .current_dir(dir)
            // The linker writes its scratch files here, not in a shared place.
            .env("TMPDIR", dir);
        let file = limits.file;
        // SAFETY: only setrlimit is called between fork and exec.
        unsafe {
            build.pre_exec(move || limit(libc::RLIMIT_FSIZE as i64, file));
        }
        let built = watch(&self.floor, build, b"", limits.compile)?;
        if !built.ok || build_only {
            return Ok(Outcome {
                stage: "compile",
                ok: built.ok,
                timed_out: built.timed_out,
                stdout: String::new(),
                stderr: if built.timed_out { String::new() } else { clip(&built.stderr) },
            });
        }

        let mut program = Command::new(dir.join("program"));
        program.current_dir(dir).env_clear();
        let cpu = limits.run.as_secs() + 1;
        // SAFETY: only setrlimit is called between fork and exec.
        unsafe {
            program.pre_exec(move || {
                limit(libc::RLIMIT_AS as i64, limits.memory)?;
                limit(libc::RLIMIT_CPU as i64, cpu)?;
                limit(libc::RLIMIT_FSIZE as i64, limits.file)?;
                if let Some(most) = limits.processes {
                    limit(libc::RLIMIT_NPROC as i64, most)?;
                }
                limit(libc::RLIMIT_CORE as i64, 0)
            });
        }
        let ran = watch(&self.floor, program, stdin.as_bytes(), limits.run)?;
        // Compiler warnings, if any, come before what the program wrote.
        let mut stderr = built.stderr;
        stderr.extend_from_slice(&ran.stderr);
        let mut stderr = clip(&stderr);
        stderr.push_str(ran.note.unwrap_or(""));
        Ok(Outcome {
            stage: "run",
            ok: ran.ok,
            timed_out: ran.timed_out,
            stdout: clip(&ran.stdout),
            stderr,
        })
    }

    /// One request in, a status and a JSON body out.
    fn handle(&self, method: &str, path: &str, body: &[u8]) -> (u16, String) {
        let error = |status: u16, text: &str| (status, serde_json::json!({ "error": text }).to_string());
        match (method, path) {
            ("GET", "/healthz") => (200, "\"ok\"".into()),
            ("POST", "/api/run") => {
                let Ok(ask) = serde_json::from_slice::<Ask>(body) else {
                    return error(400, "expected JSON with lang and code");
                };
                if ask.lang != "rust" {
                    return error(400, "this runner only runs rust");
                }
                if ask.code.len() > MAX_SOURCE || ask.stdin.len() > MAX_SOURCE {
                    return error(413, "program too long");
                }
                match self.run_rust(&ask.code, &ask.stdin, ask.build_only) {
                    Ok(outcome) => (200, serde_json::to_string(&outcome).expect("plain strings")),
                    Err(e) => {
                        eprintln!("terakoya-runner: {e}");
                        error(500, "the runner could not do its work")
                    }
                }
            }
            _ => error(404, "no such endpoint"),
        }
    }
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

/// When this is the first process in a container, it splits in two: the
/// runner proper carries on as a child, and the first process stays behind
/// doing one job only.
///
/// That job: when a program is killed, whatever it had started is handed to
/// the container's first process, which must collect each one as it dies or
/// they pile up as dead entries that still count against the process limit.
/// Says whether the split was made, which is also how the runner knows it
/// has a container to itself.
/// The runner cannot do that collecting itself without also snatching the
/// programs it is waiting for.
fn tend_the_orphans() -> bool {
    // SAFETY: plain system calls, made before any thread is started.
    unsafe {
        if libc::getpid() != 1 {
            return false;
        }
        let runner = libc::fork();
        if runner < 0 {
            return false;
        }
        if runner == 0 {
            // The child: carry on as the runner, in a container of its own.
            return true;
        }
        // A cluster stops the pod by signalling this process; pass it on.
        let _ = ctrlc::set_handler(move || {
            libc::kill(runner, libc::SIGTERM);
        });
        loop {
            let mut status = 0;
            let ended = libc::waitpid(-1, &mut status, 0);
            if ended == runner {
                std::process::exit(if libc::WIFEXITED(status) { libc::WEXITSTATUS(status) } else { 1 });
            }
            if ended < 0 && std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
                std::process::exit(1);
            }
        }
    }
}

fn main() {
    let contained = tend_the_orphans();
    let listen = env("TERAKOYA_RUNNER_LISTEN").unwrap_or_else(|| "127.0.0.1:8001".into());
    let slots: usize = env("TERAKOYA_RUNNER_SLOTS").and_then(|s| s.parse().ok()).filter(|n| *n > 0).unwrap_or(2);
    let runner = Arc::new(Runner {
        work: env("TERAKOYA_RUNNER_WORK").map(PathBuf::from).unwrap_or_else(std::env::temp_dir),
        rustc: env("TERAKOYA_RUNNER_RUSTC").unwrap_or_else(|| "rustc".into()),
        limits: Limits {
            processes: env("TERAKOYA_RUNNER_PROCESSES").and_then(|s| s.parse().ok()),
            ..Limits::default()
        },
        next: AtomicU64::new(0),
        floor: Floor { contained, groups: Mutex::new(HashSet::new()) },
    });
    if let Err(e) = fs::create_dir_all(&runner.work) {
        eprintln!("terakoya-runner: {}: {e}", runner.work.display());
        std::process::exit(1);
    }
    match Command::new(&runner.rustc).arg("--version").output() {
        Ok(out) if out.status.success() => print!("compiling with {}", String::from_utf8_lossy(&out.stdout)),
        _ => {
            eprintln!("terakoya-runner: cannot run the compiler {:?}", runner.rustc);
            std::process::exit(1);
        }
    }
    let server = match tiny_http::Server::http(&listen) {
        Ok(server) => Arc::new(server),
        Err(e) => {
            eprintln!("terakoya-runner: cannot listen on {listen}: {e}");
            std::process::exit(1);
        }
    };
    println!("the runner is at http://{listen}, {slots} program(s) at a time");
    // A cluster stops a pod with SIGTERM, which the first process in a
    // container must ask for or never receives.
    let _ = ctrlc::set_handler(|| std::process::exit(0));

    // One thread per slot: a request waits its turn in the listening queue.
    let workers: Vec<_> = (0..slots)
        .map(|_| {
            let (server, runner) = (server.clone(), runner.clone());
            std::thread::spawn(move || {
                while let Ok(mut request) = server.recv() {
                    let mut body = Vec::new();
                    let read = request.as_reader().take(MAX_BODY as u64 + 1).read_to_end(&mut body);
                    let (status, text) = if read.is_err() || body.len() > MAX_BODY {
                        (413, r#"{"error":"program too long"}"#.to_string())
                    } else {
                        let path = request.url().split('?').next().unwrap_or("").to_string();
                        runner.handle(request.method().as_str(), &path, &body)
                    };
                    let kind = tiny_http::Header::from_bytes("Content-Type", "application/json").expect("plain header");
                    let _ = request.respond(tiny_http::Response::from_string(text).with_status_code(status).with_header(kind));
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

    fn runner() -> Runner {
        // A folder for each test: they run side by side.
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let work = std::env::temp_dir().join(format!("terakoya-runner-test-{}-{n}", std::process::id()));
        fs::create_dir_all(&work).unwrap();
        Runner {
            work,
            rustc: "rustc".into(),
            limits: Limits { run: Duration::from_secs(2), ..Limits::default() },
            next: AtomicU64::new(0),
            floor: Floor { contained: false, groups: Mutex::new(HashSet::new()) },
        }
    }

    fn run(code: &str, stdin: &str) -> Outcome {
        runner().run_rust(code, stdin, false).unwrap()
    }

    #[test]
    fn a_program_runs_and_reads_its_input() {
        let out = run(
            r#"use std::io::Read;
            fn main() {
                let mut s = String::new();
                std::io::stdin().read_to_string(&mut s).unwrap();
                println!("hello, {}", s.trim());
                eprintln!("aside");
            }"#,
            "world\n",
        );
        assert!(out.ok && !out.timed_out, "{out:?}");
        assert_eq!((out.stage, out.stdout.as_str(), out.stderr.as_str()), ("run", "hello, world\n", "aside\n"));
    }

    #[test]
    fn a_mistake_is_the_compilers_to_report() {
        let out = run("fn main() { let x: i32 = \"one\"; }", "");
        assert!(!out.ok && !out.timed_out);
        assert_eq!(out.stage, "compile");
        assert!(out.stderr.contains("mismatched types"), "{}", out.stderr);
    }

    #[test]
    fn build_only_stops_after_the_compiler() {
        let out = runner().run_rust("fn main() { println!(\"never\"); }", "", true).unwrap();
        assert!(out.ok);
        assert_eq!((out.stage, out.stdout.as_str()), ("compile", ""));
    }

    #[test]
    fn a_panic_is_a_failed_run_with_its_message() {
        let out = run("fn main() { let v: Vec<i32> = Vec::new(); println!(\"{}\", v[3]); }", "");
        assert!(!out.ok && !out.timed_out);
        assert_eq!(out.stage, "run");
        assert!(out.stderr.contains("index out of bounds"), "{}", out.stderr);
    }

    #[test]
    fn a_program_that_never_ends_is_stopped() {
        let began = Instant::now();
        let out = run("fn main() { println!(\"before\"); loop { std::thread::sleep(std::time::Duration::from_millis(5)); } }", "");
        assert!(out.timed_out && !out.ok);
        assert_eq!(out.stdout, "before\n");
        assert!(began.elapsed() < Duration::from_secs(20));
    }

    #[test]
    fn what_a_program_started_is_stopped_with_it() {
        // The child inherits the pipes; were it left alive, this would hang
        // for a minute waiting for them to close.
        let began = Instant::now();
        let out = run(
            r#"fn main() {
                std::process::Command::new("/bin/sleep").arg("60").spawn().unwrap();
                println!("left one behind");
            }"#,
            "",
        );
        assert!(out.ok, "{out:?}");
        assert!(began.elapsed() < Duration::from_secs(30));
    }

    #[test]
    fn one_that_slips_its_group_does_not_hold_us_up() {
        // Outside a container it cannot be hunted down, but the answer must
        // still come back without waiting for it.
        let began = Instant::now();
        let out = run(
            r#"use std::os::unix::process::CommandExt;
            fn main() {
                std::process::Command::new("/bin/sleep").arg("20").process_group(0).spawn().unwrap();
                println!("slipped away");
            }"#,
            "",
        );
        assert!(out.ok, "{out:?}");
        assert_eq!(out.stdout, "slipped away\n");
        assert!(began.elapsed() < Duration::from_secs(15));
    }

    #[test]
    fn a_file_too_large_is_explained() {
        let mut r = runner();
        r.limits.file = 16 * 1024 * 1024;
        let out = r
            .run_rust(
                "use std::io::Write; fn main() { let mut f = std::fs::File::create(\"big\").unwrap(); loop { f.write_all(&[0u8; 65536]).unwrap(); } }",
                "",
                false,
            )
            .unwrap();
        assert!(!out.ok && !out.timed_out);
        assert!(out.stderr.contains("wrote a file larger than is allowed"), "{}", out.stderr);
    }

    #[test]
    fn a_flood_of_output_is_cut_off() {
        let out = run("fn main() { for _ in 0..200000 { println!(\"again and again\"); } }", "");
        assert!(out.stdout.ends_with("(the rest was cut off)\n"));
        assert!(out.stdout.len() < MAX_OUTPUT + 100);
    }

    #[test]
    fn a_greedy_program_is_refused_the_memory() {
        let out = run("fn main() { let v = vec![1u8; 2 << 30]; println!(\"{}\", v[v.len() - 1]); }", "");
        assert!(!out.ok, "{out:?}");
        assert_eq!(out.stage, "run");
    }

    #[test]
    fn it_has_no_environment_and_leaves_nothing_behind() {
        let r = runner();
        let out = r.run_rust("fn main() { println!(\"{}\", std::env::vars().count()); }", "", false).unwrap();
        assert_eq!(out.stdout, "0\n");
        assert_eq!(fs::read_dir(&r.work).unwrap().count(), 0);
    }

    #[test]
    fn requests_are_checked() {
        let r = runner();
        assert_eq!(r.handle("GET", "/healthz", b"").0, 200);
        assert_eq!(r.handle("POST", "/api/run", b"{}").0, 400);
        assert_eq!(r.handle("POST", "/api/run", br#"{"lang":"python","code":"1"}"#).0, 400);
        assert_eq!(r.handle("GET", "/api/run", b"").0, 404);
        let long = serde_json::json!({ "lang": "rust", "code": "x".repeat(MAX_SOURCE + 1) }).to_string();
        assert_eq!(r.handle("POST", "/api/run", long.as_bytes()).0, 413);
        let (status, body) = r.handle("POST", "/api/run", br#"{"lang":"rust","code":"fn main() { print!(\"7\"); }"}"#);
        assert_eq!(status, 200);
        let v: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!((v["ok"].as_bool(), v["stdout"].as_str()), (Some(true), Some("7")));
    }
}
