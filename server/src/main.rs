//! The terakoya's server.
//!
//! It does three things:
//!
//! 1. Hands out the built site from `dist/`.
//! 2. Keeps the copybook ledger: an append-only file of what each student's
//!    browser has reported (a page begun, a page filled, a name written on
//!    the cover).
//! 3. Shows that ledger to the shihan, behind a key.
//! 4. Says, from the ledger, whether a student's letter of introduction is
//!    due: it is when every page on their brush's path is filled.
//!
//! It does NOT run programs. Rust cells need `api/run`. If `TERAKOYA_RUNNER`
//! names a runner (see runner/), this server passes those requests on to it
//! and hands back what it says. Otherwise it answers 404 for them.
//!
//! Settings come from the environment:
//!
//! ```text
//! TERAKOYA_LISTEN            address to listen on        (127.0.0.1:8000)
//! TERAKOYA_SITE              the built site              (dist)
//! TERAKOYA_DATA              folder for ledger.jsonl     (data)
//! TERAKOYA_SHIHAN_KEY_FILE   file holding the shihan's key (a mounted secret)
//! TERAKOYA_SHIHAN_KEY        the key itself, if there is no file
//! TERAKOYA_USER_HEADER       a request header that names the student, set
//!                            by whatever guards the door (optional)
//! TERAKOYA_NAME_HEADER       more headers from the same guard, giving the
//!                            name to show for them: a list with commas,
//!                            the first one present is used (optional)
//! TERAKOYA_RUNNER            host:port of the Rust runner, or of the
//!                            keeper that gives each student a runner of
//!                            their own (optional)
//! ```
//!
//! With no key set, the shihan pages are closed to everyone. They are never
//! open without one.
//!
//! WHO A STUDENT IS. If `TERAKOYA_USER_HEADER` is set, the student is whoever
//! that header says, and the header must only ever be set by a proxy you
//! trust. Otherwise a copybook is known by a long random id its browser made
//! up, and carries whatever name the student wrote on its cover. That name is
//! NOT checked: anyone may write any name. It is enough for a village school
//! with no grades, and not enough to prove anything.
//!
//! WHAT THE LEDGER PROVES. Every line is something a browser said. The server
//! did not watch the work being done. Read "filled" as "this browser reports
//! it filled".

use base64::Engine;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MAX_BODY: usize = 64 * 1024;
const MAX_EVENTS: usize = 400;
const MAX_STUDENTS: usize = 5000;
const MAX_NAME: usize = 40;

/// Threads answering requests, and how many of them may wait on the runner.
/// There are many because each terminal window open in a browser holds one
/// most of the time, waiting for its shell to say something.
const WORKERS: usize = 96;
const MAX_RUNNING: usize = 8;
/// The runner's limits are 30 s to compile and 5 s to run.
const RUNNER_PATIENCE: Duration = Duration::from_secs(60);
const MAX_ANSWER: usize = 1024 * 1024;

// ------------------------------------------------------------------ the site

/// `dist/manifest.json`, written by the builder: every page, in order.
#[derive(Deserialize, Clone)]
struct Manifest {
    /// `[id, name]` pairs, e.g. `["python", "Python"]`.
    brushes: Vec<(String, String)>,
    /// The school's paths: the first path first, then its branches. A
    /// site built before there were paths has none, and is all one path.
    #[serde(default)]
    paths: Vec<PathInfo>,
    subjects: Vec<String>,
    pages: Vec<PageInfo>,
}

#[derive(Deserialize, Clone)]
struct PathInfo {
    id: String,
    title: String,
    /// Is a letter of introduction written for those who fill it?
    letter: bool,
}

#[derive(Deserialize, Clone)]
struct PageInfo {
    id: String,
    title: String,
    /// Index into `subjects`.
    subject: usize,
    /// Index into `paths`.
    #[serde(default)]
    path: usize,
    lang: Option<String>,
    side: bool,
}

impl Manifest {
    /// The pages of path `way` that a reader holding `brush` walks, side
    /// paths left out.
    fn way<'a>(&'a self, way: usize, brush: &'a str) -> impl Iterator<Item = &'a PageInfo> {
        self.pages
            .iter()
            .filter(move |p| p.path == way && !p.side && p.lang.as_deref().is_none_or(|l| l == brush))
    }

    /// Is any page of this path written for one brush only? Where none is,
    /// the path is the same walk whatever brush its reader holds.
    fn brushed(&self, way: usize) -> bool {
        self.pages.iter().any(|p| p.path == way && p.lang.is_some())
    }

    /// The branches that have pages: `(index, path)`.
    fn branches(&self) -> impl Iterator<Item = (usize, &PathInfo)> {
        self.paths.iter().enumerate().skip(1).filter(|(w, _)| self.pages.iter().any(|p| p.path == *w))
    }
}

// ---------------------------------------------------------------- the ledger

/// One line of `ledger.jsonl`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Entry {
    /// When the server wrote the line.
    at: String,
    student: String,
    /// `named`, `page_begun` or `page_filled`.
    kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    page: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    /// When the browser says it happened. Not to be trusted far.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    said_at: Option<String>,
}

#[derive(Default, Clone)]
struct PageState {
    begun: Option<String>,
    filled: Option<String>,
}

#[derive(Default, Clone)]
struct Student {
    name: Option<String>,
    first: String,
    last: String,
    pages: BTreeMap<String, PageState>,
}

/// The ledger, folded: what is true of each student now.
#[derive(Default)]
struct Book {
    students: BTreeMap<String, Student>,
}

impl Book {
    /// Would this entry say anything the ledger does not already hold?
    fn is_news(&self, e: &Entry) -> bool {
        let student = self.students.get(&e.student);
        let page = e.page.as_ref().and_then(|p| student.and_then(|s| s.pages.get(p)));
        match e.kind.as_str() {
            "named" => student.is_none_or(|s| s.name != e.name),
            "page_begun" => page.is_none_or(|p| p.begun.is_none() && p.filled.is_none()),
            "page_filled" => page.is_none_or(|p| p.filled.is_none()),
            _ => false,
        }
    }

    fn apply(&mut self, e: &Entry) {
        let student = self.students.entry(e.student.clone()).or_default();
        if student.first.is_empty() {
            student.first = e.at.clone();
        }
        student.last = e.at.clone();
        match (e.kind.as_str(), &e.page) {
            ("named", _) => student.name = e.name.clone(),
            ("page_begun", Some(page)) => {
                student.pages.entry(page.clone()).or_default().begun.get_or_insert(e.at.clone());
            }
            ("page_filled", Some(page)) => {
                student.pages.entry(page.clone()).or_default().filled.get_or_insert(e.at.clone());
            }
            _ => {}
        }
    }
}

struct Ledger {
    book: Book,
    file: Option<File>,
    /// Where the file is, for handing the shihan a copy.
    path: Option<PathBuf>,
}

impl Ledger {
    /// Reads every line already written, then keeps the file open to add to.
    fn open(path: &Path) -> Result<Ledger, String> {
        let mut book = Book::default();
        if let Ok(old) = File::open(path) {
            for (n, line) in BufReader::new(old).lines().enumerate() {
                let line = line.map_err(|e| format!("{}: {e}", path.display()))?;
                if line.trim().is_empty() {
                    continue;
                }
                let entry: Entry = serde_json::from_str(&line)
                    .map_err(|e| format!("{}: line {}: {e}", path.display(), n + 1))?;
                book.apply(&entry);
            }
        }
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Ledger { book, file: Some(file), path: Some(path.to_path_buf()) })
    }

    /// Adds an entry if it is news. The line reaches the file before the
    /// folded book changes, so the two cannot disagree after a failure.
    fn record(&mut self, entry: Entry) -> Result<bool, String> {
        if !self.book.is_news(&entry) {
            return Ok(false);
        }
        if !self.book.students.contains_key(&entry.student) && self.book.students.len() >= MAX_STUDENTS {
            return Err("the ledger holds as many copybooks as it will take".into());
        }
        if let Some(file) = &mut self.file {
            let mut line = serde_json::to_string(&entry).map_err(|e| e.to_string())?;
            line.push('\n');
            file.write_all(line.as_bytes()).and_then(|_| file.flush()).map_err(|e| e.to_string())?;
        }
        self.book.apply(&entry);
        Ok(true)
    }
}

// ------------------------------------------------------------------ requests

struct Req {
    method: String,
    /// The path, without the query.
    path: String,
    query: String,
    /// Header names in lower case.
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Req {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
}

struct Resp {
    status: u16,
    kind: &'static str,
    body: Vec<u8>,
    headers: Vec<(&'static str, String)>,
}

impl Resp {
    fn new(status: u16, kind: &'static str, body: impl Into<Vec<u8>>) -> Resp {
        Resp { status, kind, body: body.into(), headers: Vec::new() }
    }
    fn text(status: u16, body: &str) -> Resp {
        Resp::new(status, "text/plain; charset=utf-8", body)
    }
    fn json(status: u16, body: serde_json::Value) -> Resp {
        Resp::new(status, "application/json", body.to_string())
    }
    fn html(status: u16, body: String) -> Resp {
        Resp::new(status, "text/html; charset=utf-8", body)
    }
}

struct App {
    site: PathBuf,
    manifest: Manifest,
    ledger: Mutex<Ledger>,
    key: Option<String>,
    user_header: Option<String>,
    /// More headers from the same door, giving the name to show for them.
    /// The first that is present and not empty is used.
    name_headers: Vec<String>,
    /// `host:port` of the Rust runner, if there is one.
    runner: Option<String>,
    /// How many programs are with the runner right now.
    running: AtomicUsize,
}

#[derive(Deserialize)]
struct Report {
    name: Option<String>,
    #[serde(default)]
    events: Vec<Said>,
}

#[derive(Deserialize)]
struct Said {
    kind: String,
    page: String,
    at: Option<String>,
}

impl App {
    fn handle(&self, req: &Req) -> Resp {
        let mut resp = match (req.method.as_str(), req.path.as_str()) {
            ("GET", "/api/copybook/whoami") => self.whoami(req),
            ("POST", "/api/copybook/events") => self.events(req),
            ("GET", "/api/copybook/letter") => self.letter(req),
            ("POST", "/api/run") if self.runner.is_some() => self.run(req),
            ("GET" | "POST", p) if (p.starts_with("/api/term/") || p.starts_with("/api/cargo/") || p.starts_with("/api/kube/")) && self.runner.is_some() => {
                self.term(req)
            }
            (_, p) if p.starts_with("/api/") => Resp::json(404, serde_json::json!({"error": "no such endpoint"})),
            ("GET", p) if p == "/shihan" || p.starts_with("/shihan/") => self.shihan(req),
            ("GET" | "HEAD", _) => self.file(req),
            _ => Resp::text(405, "method not allowed\n"),
        };
        if req.path.starts_with("/api/") || req.path.starts_with("/shihan") {
            resp.headers.push(("Cache-Control", "no-store".into()));
        }
        resp
    }

    // ---------------------------------------------------------- the runner

    /// Passes a program on to the runner and hands back its answer. The
    /// runner is never reachable from outside; this is its only door.
    fn run(&self, req: &Req) -> Resp {
        let busy = |why: &str| Resp::json(503, serde_json::json!({ "error": why }));
        let Some(runner) = &self.runner else {
            return Resp::json(404, serde_json::json!({"error": "no such endpoint"}));
        };
        // Where a door names the students, say whose program this is, so
        // that it can be run in a place of their own (see keeper/). Nobody
        // the door has not named gets to run anything.
        let student = match (self.user_header.is_some(), self.student(req)) {
            (true, Ok((id, _))) => Some(id),
            (true, Err(resp)) => return resp,
            (false, _) => None,
        };
        // A slow compile holds one of this server's few threads. Keep enough
        // of them free that pages are still handed out meanwhile.
        if self.running.fetch_add(1, Ordering::SeqCst) >= MAX_RUNNING {
            self.running.fetch_sub(1, Ordering::SeqCst);
            return busy("too many programs are being run just now");
        }
        let answer = ask_runner(runner, "POST", "/api/run", student.as_deref(), &req.body);
        self.running.fetch_sub(1, Ordering::SeqCst);
        match answer {
            Ok((status, body)) => Resp::new(status, "application/json", body),
            Err(e) => {
                eprintln!("terakoya-server: the runner at {runner}: {e}");
                busy("the runner did not answer")
            }
        }
    }

    /// Passes a request from the terminal window in a page on to the keeper,
    /// which has it answered in the student's own pod. Only where a door
    /// names the students: a terminal is a shell, and is given to nobody
    /// whose name is not known.
    fn term(&self, req: &Req) -> Resp {
        let gone = || Resp::json(404, serde_json::json!({"error": "no such endpoint"}));
        let (Some(runner), true) = (&self.runner, self.user_header.is_some()) else {
            return gone();
        };
        let student = match self.student(req) {
            Ok((id, _)) => id,
            Err(resp) => return resp,
        };
        // Only what a path and a query are made of goes into the request.
        let fits = |text: &str| text.len() <= 200 && text.chars().all(|c| c.is_ascii_alphanumeric() || "/_-=&.".contains(c));
        if !fits(&req.path) || !fits(&req.query) {
            return gone();
        }
        let path = if req.query.is_empty() { req.path.clone() } else { format!("{}?{}", req.path, req.query) };
        match ask_runner(runner, &req.method, &path, Some(&student), &req.body) {
            Ok((status, body)) => Resp::new(status, "application/json", body),
            Err(e) => {
                eprintln!("terakoya-server: the keeper at {runner}: {e}");
                Resp::json(503, serde_json::json!({ "error": "the terminal could not be reached" }))
            }
        }
    }

    // -------------------------------------------------------------- static

    fn file(&self, req: &Req) -> Resp {
        let mut path = self.site.clone();
        for part in req.path.split('/').filter(|p| !p.is_empty()) {
            // Nothing above the site, and no hidden files.
            if part.starts_with('.') || part.contains('\\') || part.contains('\0') {
                return Resp::text(404, "not found\n");
            }
            path.push(part);
        }
        if path.is_dir() {
            path.push("index.html");
        }
        match fs::read(&path) {
            Ok(body) => Resp::new(200, content_type(&path), body),
            Err(_) => Resp::text(404, "not found\n"),
        }
    }

    // ------------------------------------------------------------ copybook

    /// Who the request is from: `(id, fixed)`. `fixed` means the door named
    /// them, so they do not get to choose a name.
    fn student(&self, req: &Req) -> Result<(String, bool), Resp> {
        if let Some(header) = &self.user_header {
            let who: String = req
                .header(header)
                .unwrap_or("")
                .trim()
                .chars()
                .take(100)
                .map(|c| if c.is_ascii_alphanumeric() || "._@-".contains(c) { c } else { '_' })
                .collect();
            return if who.is_empty() {
                Err(Resp::json(401, serde_json::json!({"error": "the door did not say who you are"})))
            } else {
                Ok((who, true))
            };
        }
        let id = req.header("x-copybook-id").unwrap_or("");
        let fits = (16..=64).contains(&id.len()) && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
        if fits {
            Ok((id.to_string(), false))
        } else {
            Err(Resp::json(400, serde_json::json!({"error": "a copybook id is needed"})))
        }
    }

    /// The name the door gives a student it has named: what the name header
    /// says, or failing that the id itself.
    fn door_name(&self, req: &Req, id: &str) -> String {
        self.name_headers
            .iter()
            .filter_map(|header| req.header(header))
            .map(|name| name.chars().filter(|c| !c.is_control()).take(MAX_NAME).collect::<String>().trim().to_string())
            .find(|name| !name.is_empty())
            .unwrap_or_else(|| id.chars().take(MAX_NAME).collect())
    }

    fn whoami(&self, req: &Req) -> Resp {
        let fixed = self.user_header.is_some();
        let name = match self.student(req) {
            Ok((id, true)) => Some(self.door_name(req, &id)),
            Ok((id, false)) => self.ledger.lock().unwrap().book.students.get(&id).and_then(|s| s.name.clone()),
            Err(_) => None,
        };
        Resp::json(200, serde_json::json!({"ledger": true, "fixed": fixed, "name": name}))
    }

    fn events(&self, req: &Req) -> Resp {
        let (student, fixed) = match self.student(req) {
            Ok(found) => found,
            Err(resp) => return resp,
        };
        let report: Report = match serde_json::from_slice(&req.body) {
            Ok(report) => report,
            Err(_) => return Resp::json(400, serde_json::json!({"error": "expected JSON with events"})),
        };
        if report.events.len() > MAX_EVENTS {
            return Resp::json(413, serde_json::json!({"error": "too many events at once"}));
        }
        let now = now_iso();
        let mut entries = Vec::new();
        // The name on the cover: the door's if it named them, else their own.
        let cover = if fixed { Some(self.door_name(req, &student)) } else { report.name.clone() };
        if let Some(name) = cover {
            let name: String = name.chars().filter(|c| !c.is_control()).take(MAX_NAME).collect();
            let name = name.trim().to_string();
            if !name.is_empty() {
                entries.push(Entry {
                    at: now.clone(),
                    student: student.clone(),
                    kind: "named".into(),
                    page: None,
                    name: Some(name),
                    said_at: None,
                });
            }
        }
        for said in &report.events {
            let known_kind = said.kind == "page_begun" || said.kind == "page_filled";
            let known_page = self.manifest.pages.iter().any(|p| p.id == said.page);
            if !known_kind || !known_page {
                continue; // an old page, or nonsense: let it pass in silence
            }
            entries.push(Entry {
                at: now.clone(),
                student: student.clone(),
                kind: said.kind.clone(),
                page: Some(said.page.clone()),
                name: None,
                said_at: said.at.clone().filter(|at| at.len() <= 40 && at.is_ascii()),
            });
        }
        let mut ledger = self.ledger.lock().unwrap();
        let mut written = 0;
        for entry in entries {
            match ledger.record(entry) {
                Ok(true) => written += 1,
                Ok(false) => {}
                Err(e) => return Resp::json(507, serde_json::json!({"error": e})),
            }
        }
        // `ok` means everything sent is now in the ledger, new or not.
        Resp::json(200, serde_json::json!({"ok": true, "written": written}))
    }

    // -------------------------------------------------------------- letter

    /// For each path that has a letter: is the path full, and when was its
    /// last page filled? A letter is due when every page of the path that a
    /// reader holding one brush walks is filled. The first path's letters
    /// come first, one for each brush. A branch has one for each brush too,
    /// unless none of its pages is written for a brush: then it has one
    /// letter, which names no brush.
    fn letters(&self, student: &Student) -> Vec<serde_json::Value> {
        let done = |p: &PageInfo| student.pages.get(&p.id).and_then(|s| s.filled.clone());
        let one = |way: usize, id: &str, title: &str, brush: Option<&(String, String)>| {
            // A path with no brush of its own is walked the same with any.
            let held = brush.map(|(id, _)| id.as_str()).unwrap_or("");
            let (filled, of) = self.length_on(way, student, held);
            let on = self.manifest.way(way, held).filter_map(done).max();
            let side: Vec<&str> = self
                .manifest
                .pages
                .iter()
                .filter(|p| p.path == way && p.side && p.lang.as_deref().is_none_or(|l| l == held) && done(p).is_some())
                .map(|p| p.title.as_str())
                .collect();
            serde_json::json!({
                "path": id,
                "path_title": title,
                "brush": brush.map(|(id, _)| id),
                "brush_name": brush.map(|(_, name)| name),
                "due": of > 0 && filled == of,
                "filled": filled,
                "of": of,
                "on": on.map(|at| at.chars().take(10).collect::<String>()),
                "side": side,
            })
        };
        let (first_id, first_title) = match self.manifest.paths.first() {
            Some(path) => (path.id.as_str(), path.title.as_str()),
            None => ("first", "the school"),
        };
        let mut letters: Vec<serde_json::Value> =
            self.manifest.brushes.iter().map(|brush| one(0, first_id, first_title, Some(brush))).collect();
        for (w, path) in self.manifest.branches().filter(|(_, path)| path.letter) {
            if self.manifest.brushed(w) {
                letters.extend(self.manifest.brushes.iter().map(|brush| one(w, &path.id, &path.title, Some(brush))));
            } else {
                letters.push(one(w, &path.id, &path.title, None));
            }
        }
        letters
    }

    fn letter(&self, req: &Req) -> Resp {
        let (id, fixed) = match self.student(req) {
            Ok(found) => found,
            Err(resp) => return resp,
        };
        let ledger = self.ledger.lock().unwrap();
        let blank = Student::default();
        let student = ledger.book.students.get(&id).unwrap_or(&blank);
        let name = if fixed { Some(self.door_name(req, &id)) } else { student.name.clone() };
        Resp::json(200, serde_json::json!({"name": name, "letters": self.letters(student)}))
    }

    // -------------------------------------------------------------- shihan

    fn shihan(&self, req: &Req) -> Resp {
        let Some(key) = &self.key else {
            return Resp::text(404, "The shihan pages are closed: this server was started without a key.\n");
        };
        if !holds_key(req, key) {
            let mut resp = Resp::text(401, "The shihan pages need the shihan's key.\n");
            resp.headers.push(("WWW-Authenticate", "Basic realm=\"terakoya shihan\", charset=\"UTF-8\"".into()));
            return resp;
        }
        // Asked before the ledger is taken: the keeper may be slow to answer,
        // and students' reports must not wait on it.
        let desks = match req.path.as_str() {
            "/shihan" | "/shihan/" | "/shihan/student" => self.desks(),
            _ => Desks::None,
        };
        let ledger = self.ledger.lock().unwrap();
        match req.path.as_str() {
            "/shihan" | "/shihan/" => Resp::html(200, self.roster(&ledger.book, &desks)),
            "/shihan/student" => {
                let id = query(&req.query, "id").unwrap_or_default();
                match ledger.book.students.get(&id) {
                    Some(student) => Resp::html(200, self.one(&id, student, &desks)),
                    None => Resp::html(404, shell("No such copybook", "<p>The ledger has no copybook by that id.</p>")),
                }
            }
            // The ledger itself, to keep a copy of somewhere safe. Read while
            // the ledger is held, so no line is caught half-written.
            "/shihan/ledger.jsonl" => match ledger.path.as_ref().map(fs::read) {
                Some(Ok(lines)) => Resp::new(200, "application/x-ndjson", lines),
                _ => Resp::text(404, "not found\n"),
            },
            _ => Resp::text(404, "not found\n"),
        }
    }

    /// `(filled, of)` on the first path, as a reader holding `brush` walks it.
    fn length(&self, student: &Student, brush: &str) -> (usize, usize) {
        self.length_on(0, student, brush)
    }

    /// `(filled, of)` on the path `way`, as a reader holding `brush` walks it.
    fn length_on(&self, way: usize, student: &Student, brush: &str) -> (usize, usize) {
        let filled = |p: &&PageInfo| student.pages.get(&p.id).is_some_and(|s| s.filled.is_some());
        (self.manifest.way(way, brush).filter(filled).count(), self.manifest.way(way, brush).count())
    }

    /// `(filled, of)` on a branch, for the roster. Where the branch differs
    /// by brush, it is counted for the brush the student is further along in.
    fn branch_length(&self, way: usize, student: &Student) -> (usize, usize) {
        self.manifest
            .brushes
            .iter()
            .map(|(brush, _)| self.length_on(way, student, brush))
            .max_by_key(|(filled, _)| *filled)
            .unwrap_or((0, 0))
    }

    /// Has the student touched any page written for this brush?
    fn holds(&self, student: &Student, brush: &str) -> bool {
        self.manifest
            .pages
            .iter()
            .any(|p| p.lang.as_deref() == Some(brush) && student.pages.contains_key(&p.id))
    }

    /// Who has a pod of their own just now, as the keeper tells it.
    fn desks(&self) -> Desks {
        let Some(runner) = &self.runner else { return Desks::None };
        // Only where a door names the students is there a keeper to ask; a
        // lone runner shared by all has no desks to list.
        if self.user_header.is_none() {
            return Desks::Shared;
        }
        let told = ask_runner(runner, "GET", "/desks", None, b"")
            .ok()
            .filter(|(status, _)| *status == 200)
            .and_then(|(_, body)| serde_json::from_slice::<serde_json::Value>(&body).ok());
        let Some(told) = told else { return Desks::Unknown };
        let list = told["desks"]
            .as_array()
            .map(|desks| {
                desks
                    .iter()
                    .filter_map(|d| {
                        Some(Desk {
                            student: d["student"].as_str()?.to_string(),
                            kind: d["kind"].as_str()?.to_string(),
                            pod: d["pod"].as_str().map(String::from),
                            idle: d["idle"].as_u64()?,
                            since: d["since"].as_u64()?,
                            busy: d["busy"].as_bool().unwrap_or(false),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        Desks::Own {
            max: told["max"].as_u64().unwrap_or(0),
            idle_after: told["idle_after"].as_u64().unwrap_or(0),
            list,
        }
    }

    /// The part of the roster that says who is at a desk now.
    fn desks_html(&self, book: &Book, desks: &Desks) -> String {
        match desks {
            Desks::None => String::new(),
            Desks::Shared => "<section class=\"desks\"><h2>Desks</h2>\n<p>Rust programs here are run in one runner \
                shared by all, so there are no desks of anyone's own to show.</p></section>\n"
                .to_string(),
            Desks::Unknown => "<section class=\"desks\"><h2>Desks</h2>\n<p>The keeper did not answer, so who has \
                a desk just now cannot be shown. Students' work is not affected by this page failing.</p></section>\n"
                .to_string(),
            Desks::Own { max, idle_after, list } => {
                let mut html = format!(
                    "<section class=\"desks\"><h2>Desks in use now</h2>\n\
                     <p class=\"desk-count\">{} of {max} taken. A desk is a pod of the student's own: one for Rust, \
                     one for each of the jj, cargo and kube terminals. It is put away after {} without use.</p>\n",
                    list.len(),
                    span(*idle_after)
                );
                if !list.is_empty() {
                    html.push_str(
                        "<table class=\"roster\">\n<thead><tr><th>Student</th><th>Desk</th><th>Has had it</th>\
                         <th>Last used</th><th>Pod</th></tr></thead>\n<tbody>\n",
                    );
                    for desk in list {
                        let who = match book.students.get(&desk.student) {
                            Some(student) => format!(
                                "<a href=\"/shihan/student?id={}\">{}</a>",
                                esc(&desk.student),
                                label(&desk.student, student)
                            ),
                            // At a desk, with nothing yet in the ledger.
                            None => format!("<code>{}</code>", esc(&desk.student)),
                        };
                        html.push_str(&format!(
                            "<tr><td>{who}</td><td>{}</td><td>{}</td><td>{}</td><td><code>{}</code></td></tr>\n",
                            desk_name(&desk.kind),
                            span(desk.since),
                            if desk.busy { "in use this moment".to_string() } else { format!("{} ago", span(desk.idle)) },
                            esc(desk.pod.as_deref().unwrap_or("being made ready")),
                        ));
                    }
                    html.push_str("</tbody></table>\n");
                }
                html.push_str("</section>\n");
                html
            }
        }
    }

    fn roster(&self, book: &Book, desks: &Desks) -> String {
        let mut rows: Vec<(&String, &Student)> = book.students.iter().collect();
        rows.sort_by(|a, b| b.1.last.cmp(&a.1.last));
        let mut main = format!(
            "<p class=\"lede\">Every copybook the ledger knows, most lately seen first.</p>\n\
             <p>{} in all. A count is of pages on that brush's path, the shared pages included. \
             It is dimmed where the student has not opened a page in that brush.</p>\n\
             <p><a href=\"/shihan/ledger.jsonl\" download>Save a copy of the ledger</a>, \
             to keep somewhere safe.</p>\n",
            match rows.len() {
                0 => "No copybooks yet".to_string(),
                1 => "One copybook".to_string(),
                n => format!("{n} copybooks"),
            }
        );
        if !rows.is_empty() {
            main.push_str("<table class=\"roster\">\n<thead><tr><th>Student</th>");
            for (_, name) in &self.manifest.brushes {
                main.push_str(&format!("<th>{}</th>", esc(name)));
            }
            for (_, path) in self.manifest.branches() {
                main.push_str(&format!("<th>{}</th>", esc(short(&path.title))));
            }
            main.push_str("<th>Last seen</th></tr></thead>\n<tbody>\n");
            for (id, student) in rows {
                main.push_str(&format!("<tr><td><a href=\"/shihan/student?id={}\">{}</a></td>", esc(id), label(id, student)));
                for (brush, _) in &self.manifest.brushes {
                    let (filled, of) = self.length(student, brush);
                    let class = if self.holds(student, brush) { "" } else { " class=\"unheld\"" };
                    main.push_str(&format!("<td{class}>{filled} of {of}</td>"));
                }
                for (w, _) in self.manifest.branches() {
                    let (filled, of) = self.branch_length(w, student);
                    let class = if filled > 0 { "" } else { " class=\"unheld\"" };
                    main.push_str(&format!("<td{class}>{filled} of {of}</td>"));
                }
                main.push_str(&format!("<td>{}</td></tr>\n", when(&student.last)));
            }
            main.push_str("</tbody></table>\n");
        }
        main.push_str(&self.desks_html(book, desks));
        main.push_str(CAVEAT);
        shell("The shihan's roster", &main)
    }

    fn one(&self, id: &str, student: &Student, desks: &Desks) -> String {
        let mut main = format!(
            "<p class=\"lede\">First seen {}, last seen {}.</p>\n<p><a href=\"/shihan/\">Back to the roster</a></p>\n",
            when(&student.first),
            when(&student.last)
        );
        for (brush, name) in &self.manifest.brushes {
            let (filled, of) = self.length(student, brush);
            let held = if self.holds(student, brush) { "" } else { " (no page opened in this brush)" };
            main.push_str(&format!("<p class=\"length\">{}: {filled} of {of} pages filled{held}</p>\n", esc(name)));
        }
        for (w, path) in self.manifest.branches() {
            let (filled, of) = self.branch_length(w, student);
            main.push_str(&format!("<p class=\"length\">{}: {filled} of {of} pages filled</p>\n", esc(short(&path.title))));
        }
        if let Desks::Own { list, .. } = desks {
            for desk in list.iter().filter(|desk| desk.student == id) {
                main.push_str(&format!(
                    "<p class=\"length\">At a desk now: {}, for {}, last used {}.</p>\n",
                    desk_name(&desk.kind),
                    span(desk.since),
                    if desk.busy { "this moment".to_string() } else { format!("{} ago", span(desk.idle)) }
                ));
            }
        }
        for letter in self.letters(student) {
            if letter["due"] == true {
                // The first path's letter is known by its brush, a branch's by its path.
                let which = match letter["brush_name"].as_str() {
                    Some(brush) if letter["path"] == self.manifest.paths.first().map_or("first", |p| p.id.as_str()) => brush.to_string(),
                    Some(brush) => format!("{} ({brush})", short(letter["path_title"].as_str().unwrap_or(""))),
                    None => short(letter["path_title"].as_str().unwrap_or("")).to_string(),
                };
                main.push_str(&format!(
                    "<p class=\"length\">A letter of introduction is due: {}, last page filled {}.</p>\n",
                    esc(&which),
                    esc(letter["on"].as_str().unwrap_or(""))
                ));
            }
        }
        for (s, subject) in self.manifest.subjects.iter().enumerate() {
            main.push_str(&format!("<h2>{}</h2>\n<table class=\"roster\">\n<tbody>\n", esc(subject)));
            for page in self.manifest.pages.iter().filter(|p| p.subject == s) {
                let brush = page
                    .lang
                    .as_ref()
                    .and_then(|l| self.manifest.brushes.iter().find(|(id, _)| id == l))
                    .map(|(_, name)| format!(" <span class=\"brushes\">{}</span>", esc(name)))
                    .unwrap_or_default();
                let side = if page.side { " <span class=\"side-path\">a side path</span>" } else { "" };
                let state = match student.pages.get(&page.id) {
                    Some(PageState { filled: Some(at), .. }) => format!("<td class=\"page-filled\">filled {}</td>", when(at)),
                    Some(PageState { begun: Some(at), .. }) => format!("<td class=\"page-begun\">begun {}</td>", when(at)),
                    _ => "<td class=\"page-ahead\">ahead</td>".to_string(),
                };
                main.push_str(&format!(
                    "<tr><td><a href=\"/{}.html\">{}</a>{brush}{side}</td>{state}</tr>\n",
                    esc(&page.id),
                    esc(&page.title)
                ));
            }
            main.push_str("</tbody></table>\n");
        }
        main.push_str(CAVEAT);
        shell(&format!("The copybook of {}", label(id, student)), &main)
    }
}

/// What the keeper says of who has a pod of their own.
enum Desks {
    /// No runner at all: nothing to say.
    None,
    /// One runner shared by everybody.
    Shared,
    /// There is a keeper, and it did not answer.
    Unknown,
    Own { max: u64, idle_after: u64, list: Vec<Desk> },
}

struct Desk {
    student: String,
    kind: String,
    pod: Option<String>,
    /// Seconds since it was last used, and since the student was given it.
    idle: u64,
    since: u64,
    busy: bool,
}

/// What a kind of pod is called on the shihan's pages.
fn desk_name(kind: &str) -> String {
    match kind {
        "rust" => "Rust".to_string(),
        "jj" => "jj terminal".to_string(),
        "cargo" => "cargo terminal".to_string(),
        "kube" => "kube terminal".to_string(),
        other => esc(other),
    }
}

/// A length of time, said roughly: "40 seconds", "12 minutes", "3 hours".
fn span(seconds: u64) -> String {
    let (n, unit) = match seconds {
        0..=89 => (seconds, "second"),
        90..=5399 => ((seconds + 30) / 60, "minute"),
        _ => ((seconds + 1800) / 3600, "hour"),
    };
    format!("{n} {unit}{}", if n == 1 { "" } else { "s" })
}

const CAVEAT: &str = "<section class=\"keeping\"><h2>What this record is</h2>\n\
    <p>Each line is what a student's browser reported. The server did not watch the work, and it does \
    not mark it. Times are the server's, in UTC, and say when the report arrived.</p></section>\n";

/// A student's name for the shihan, with a mark where there is none.
fn label(id: &str, student: &Student) -> String {
    match &student.name {
        Some(name) => esc(name),
        None => format!("<em>unnamed</em> <code>{}</code>", esc(&id.chars().take(8).collect::<String>())),
    }
}

fn shell(title: &str, main: &str) -> String {
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <meta name=\"robots\" content=\"noindex\">\n<title>{plain} · terakoya</title>\n\
         <link rel=\"stylesheet\" href=\"/assets/css/terakoya.css\">\n</head>\n<body>\n\
         <header class=\"site\"><a class=\"home\" href=\"/index.html\"><span lang=\"ja\">寺子屋</span> terakoya</a>\
         <span class=\"crumb\"><span lang=\"ja\">師範</span> shihan</span></header>\n\
         <main>\n<article class=\"page book shihan\">\n<h1>{title}</h1>\n{main}</article>\n</main>\n</body>\n</html>\n",
        plain = strip_tags(title),
    )
}

fn strip_tags(html: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for c in html.chars() {
        match c {
            '<' => inside = true,
            '>' => inside = false,
            c if !inside => out.push(c),
            _ => {}
        }
    }
    out
}

// ------------------------------------------------------------------- helpers

/// Is the shihan's key the password of the request's Basic credentials?
/// Any user name will do. The comparison takes the same time whatever the
/// guess, so that timing tells a guesser nothing.
fn holds_key(req: &Req, key: &str) -> bool {
    let Some(given) = req.header("authorization").and_then(|h| h.strip_prefix("Basic ")) else {
        return false;
    };
    let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(given.trim()) else {
        return false;
    };
    let Ok(pair) = String::from_utf8(decoded) else {
        return false;
    };
    let guess = pair.split_once(':').map(|(_, password)| password).unwrap_or("");
    let (a, b) = (guess.as_bytes(), key.as_bytes());
    let mut differ = a.len() ^ b.len();
    for i in 0..b.len() {
        differ |= (a.get(i).copied().unwrap_or(0) ^ b[i]) as usize;
    }
    differ == 0
}

/// One value from a query string. Enough for ids, which need no decoding
/// beyond `%40`.
fn query(q: &str, name: &str) -> Option<String> {
    q.split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(k, _)| *k == name)
        .map(|(_, v)| v.replace("%40", "@"))
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "wasm" => "application/wasm",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "txt" | "md" => "text/plain; charset=utf-8",
        "zip" | "whl" => "application/zip",
        _ => "application/octet-stream",
    }
}

/// The time now, as `2026-11-28T10:04:05Z`.
fn now_iso() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    iso(secs)
}

fn iso(secs: u64) -> String {
    // Days to a calendar date, after Howard Hinnant's `civil_from_days`.
    let days = (secs / 86400) as i64;
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    let t = secs % 86400;
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z", t / 3600, t % 3600 / 60, t % 60)
}

/// `2026-11-28T10:04:05Z` as `2026-11-28 10:04`.
fn when(at: &str) -> String {
    match (at.get(..10), at.get(11..16)) {
        (Some(day), Some(time)) => format!("{} {}", esc(day), esc(time)),
        _ => esc(at),
    }
}

/// One request to the runner (or the keeper), and its status and body.
///
/// It speaks HTTP/1.0 on purpose: the answer then comes whole and the
/// connection closes after it, so reading to the end is reading all of it.
fn ask_runner(
    runner: &str,
    method: &str,
    path: &str,
    student: Option<&str>,
    body: &[u8],
) -> Result<(u16, Vec<u8>), String> {
    let address = runner.to_socket_addrs().map_err(|e| e.to_string())?.next().ok_or("no such host")?;
    let mut stream = TcpStream::connect_timeout(&address, Duration::from_secs(5)).map_err(|e| e.to_string())?;
    // Longer than the runner's own limits, which are what should end a run.
    stream.set_read_timeout(Some(RUNNER_PATIENCE)).map_err(|e| e.to_string())?;
    stream.set_write_timeout(Some(Duration::from_secs(10))).map_err(|e| e.to_string())?;
    // The id has been through `student`, which leaves it no line breaks.
    let whose = student.map(|id| format!("X-Terakoya-Student: {id}\r\n")).unwrap_or_default();
    let head = format!(
        "{method} {path} HTTP/1.0\r\nHost: {runner}\r\nContent-Type: application/json\r\n{whose}Content-Length: {}\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).and_then(|_| stream.write_all(body)).map_err(|e| e.to_string())?;
    let mut answer = Vec::new();
    (&stream).take(MAX_ANSWER as u64).read_to_end(&mut answer).map_err(|e| e.to_string())?;
    let split = answer.windows(4).position(|w| w == b"\r\n\r\n").ok_or("an answer with no end to its head")?;
    let status = std::str::from_utf8(&answer[..split])
        .ok()
        .and_then(|head| head.split(' ').nth(1))
        .and_then(|code| code.parse::<u16>().ok())
        .ok_or("an answer with no status")?;
    Ok((status, answer[split + 4..].to_vec()))
}

// ---------------------------------------------------------------------- main

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn start() -> Result<(App, String), String> {
    let site = PathBuf::from(env("TERAKOYA_SITE").unwrap_or_else(|| "dist".into()));
    let manifest = site.join("manifest.json");
    let text = fs::read_to_string(&manifest)
        .map_err(|e| format!("{}: {e} (build the site first)", manifest.display()))?;
    let manifest: Manifest = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", manifest.display()))?;

    let data = PathBuf::from(env("TERAKOYA_DATA").unwrap_or_else(|| "data".into()));
    fs::create_dir_all(&data).map_err(|e| format!("{}: {e}", data.display()))?;
    let ledger = Ledger::open(&data.join("ledger.jsonl"))?;

    let key = match env("TERAKOYA_SHIHAN_KEY_FILE") {
        Some(file) => Some(fs::read_to_string(&file).map_err(|e| format!("{file}: {e}"))?.trim().to_string()),
        None => env("TERAKOYA_SHIHAN_KEY").map(|k| k.trim().to_string()),
    };
    if key.as_ref().is_some_and(|k| k.len() < 16) {
        return Err("the shihan's key is shorter than 16 characters; use a long random one".into());
    }
    let listen = env("TERAKOYA_LISTEN").unwrap_or_else(|| "127.0.0.1:8000".into());
    let app = App {
        site,
        manifest,
        ledger: Mutex::new(ledger),
        key,
        user_header: env("TERAKOYA_USER_HEADER").map(|h| h.to_ascii_lowercase()),
        name_headers: env("TERAKOYA_NAME_HEADER")
            .map(|list| list.split(',').map(|h| h.trim().to_ascii_lowercase()).filter(|h| !h.is_empty()).collect())
            .unwrap_or_default(),
        runner: env("TERAKOYA_RUNNER"),
        running: AtomicUsize::new(0),
    };
    Ok((app, listen))
}

fn main() {
    let (app, listen) = match start() {
        Ok(started) => started,
        Err(e) => {
            eprintln!("terakoya-server: {e}");
            std::process::exit(1);
        }
    };
    let server = match tiny_http::Server::http(&listen) {
        Ok(server) => Arc::new(server),
        Err(e) => {
            eprintln!("terakoya-server: cannot listen on {listen}: {e}");
            std::process::exit(1);
        }
    };
    println!("the terakoya is at http://{listen}");
    println!(
        "the shihan pages are {}",
        if app.key.is_some() { "at /shihan/, behind the key" } else { "closed (no key set)" }
    );
    match &app.runner {
        Some(runner) => println!("Rust programs go to the runner at {runner}"),
        None => println!("Rust programs are not run (no runner set)"),
    }
    let app = Arc::new(app);
    // A cluster stops a pod with SIGTERM, and a program that is the only one
    // in its container must ask for that signal or it is never delivered.
    // Hold the ledger while leaving, so no line is cut off half-written.
    let leaving = app.clone();
    let asked = ctrlc::set_handler(move || {
        let _held = leaving.ledger.lock();
        std::process::exit(0);
    });
    if let Err(e) = asked {
        eprintln!("terakoya-server: cannot listen for the signal to stop: {e}");
    }
    let workers: Vec<_> = (0..WORKERS)
        .map(|_| {
            let (server, app) = (server.clone(), app.clone());
            std::thread::spawn(move || {
                while let Ok(mut request) = server.recv() {
                    let (path, query) = match request.url().split_once('?') {
                        Some((path, query)) => (path.to_string(), query.to_string()),
                        None => (request.url().to_string(), String::new()),
                    };
                    let mut body = Vec::new();
                    let read = request.as_reader().take(MAX_BODY as u64 + 1).read_to_end(&mut body);
                    let resp = if read.is_err() || body.len() > MAX_BODY {
                        Resp::text(413, "too much\n")
                    } else {
                        let req = Req {
                            method: request.method().as_str().to_string(),
                            path,
                            query,
                            headers: request
                                .headers()
                                .iter()
                                .map(|h| (h.field.as_str().as_str().to_ascii_lowercase(), h.value.as_str().to_string()))
                                .collect(),
                            body,
                        };
                        app.handle(&req)
                    };
                    let mut out = tiny_http::Response::from_data(resp.body)
                        .with_status_code(resp.status)
                        .with_header(tiny_http::Header::from_bytes("Content-Type", resp.kind).unwrap());
                    for (name, value) in resp.headers {
                        if let Ok(header) = tiny_http::Header::from_bytes(name, value) {
                            out = out.with_header(header);
                        }
                    }
                    let _ = request.respond(out);
                }
            })
        })
        .collect();
    for worker in workers {
        let _ = worker.join();
    }
}

/// A path's title without what follows its colon: "Changes" from
/// "Changes: keeping history with jj".
fn short(title: &str) -> &str {
    title.split(':').next().unwrap_or(title).trim()
}

// --------------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "a-long-key-for-the-test";
    const ID: &str = "0123456789abcdef0123";

    fn app(user_header: Option<&str>) -> App {
        let on = |path: usize, id: &str, lang: Option<&str>, side| PageInfo {
            id: id.into(),
            title: format!("Title of {id}"),
            subject: 0,
            path,
            lang: lang.map(String::from),
            side,
        };
        let page = |id: &str, lang: Option<&str>, side| on(0, id, lang, side);
        let path = |id: &str, title: &str, letter| PathInfo { id: id.into(), title: title.into(), letter };
        App {
            site: PathBuf::from("/nonexistent"),
            manifest: Manifest {
                brushes: vec![("python".into(), "Python".into()), ("rust".into(), "Rust".into())],
                paths: vec![
                    path("first", "The first path", true),
                    path("changes", "Changes: keeping history", true),
                    path("unsung", "Unsung: a branch with no letter", false),
                    path("ahead", "Ahead: not yet written", true),
                ],
                subjects: vec!["Beads".into()],
                pages: vec![
                    on(1, "changes/history", None, false),
                    on(1, "changes/standing", None, false),
                    on(2, "unsung/only", None, false),
                    page("beads/the-bit", None, false),
                    page("names/naming.python", Some("python"), false),
                    page("names/naming.rust", Some("rust"), false),
                    page("shelves/lending.rust", Some("rust"), false),
                    page("shelves/recursion.rust", Some("rust"), true),
                ],
            },
            ledger: Mutex::new(Ledger { book: Book::default(), file: None, path: None }),
            key: Some(KEY.into()),
            user_header: user_header.map(String::from),
            name_headers: Vec::new(),
            runner: None,
            running: AtomicUsize::new(0),
        }
    }

    fn req(method: &str, url: &str, headers: &[(&str, &str)], body: &str) -> Req {
        let (path, query) = url.split_once('?').unwrap_or((url, ""));
        Req {
            method: method.into(),
            path: path.into(),
            query: query.into(),
            headers: headers.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
            body: body.as_bytes().to_vec(),
        }
    }

    fn report(app: &App, id: &str, body: &str) -> Resp {
        app.handle(&req("POST", "/api/copybook/events", &[("x-copybook-id", id)], body))
    }

    fn basic(password: &str) -> String {
        format!("Basic {}", base64::engine::general_purpose::STANDARD.encode(format!("shihan:{password}")))
    }

    fn shihan(app: &App, url: &str) -> String {
        let resp = app.handle(&req("GET", url, &[("authorization", &basic(KEY))], ""));
        assert_eq!(resp.status, 200);
        String::from_utf8(resp.body).unwrap()
    }

    #[test]
    fn a_report_is_written_once() {
        let app = app(None);
        let body = r#"{"name":"Hana","events":[
            {"kind":"page_begun","page":"beads/the-bit","at":"2026-11-28T10:00:00Z"},
            {"kind":"page_filled","page":"beads/the-bit","at":"2026-11-28T10:05:00Z"},
            {"kind":"page_filled","page":"names/naming.python"},
            {"kind":"page_filled","page":"no/such-page"},
            {"kind":"graded","page":"beads/the-bit"}]}"#;
        let first = String::from_utf8(report(&app, ID, body).body).unwrap();
        assert_eq!(first, r#"{"ok":true,"written":4}"#);
        let again = String::from_utf8(report(&app, ID, body).body).unwrap();
        assert_eq!(again, r#"{"ok":true,"written":0}"#);
    }

    #[test]
    fn begun_after_filled_is_not_news() {
        let app = app(None);
        report(&app, ID, r#"{"events":[{"kind":"page_filled","page":"beads/the-bit"}]}"#);
        let resp = report(&app, ID, r#"{"events":[{"kind":"page_begun","page":"beads/the-bit"}]}"#);
        assert_eq!(String::from_utf8(resp.body).unwrap(), r#"{"ok":true,"written":0}"#);
    }

    #[test]
    fn a_copybook_needs_an_id() {
        let app = app(None);
        assert_eq!(report(&app, "short", r#"{"events":[]}"#).status, 400);
        assert_eq!(report(&app, "../../etc/passwd-and-more", r#"{"events":[]}"#).status, 400);
        assert_eq!(report(&app, ID, "not json").status, 400);
    }

    #[test]
    fn the_shihan_pages_need_the_key() {
        let app = app(None);
        assert_eq!(app.handle(&req("GET", "/shihan/", &[], "")).status, 401);
        assert_eq!(app.handle(&req("GET", "/shihan/", &[("authorization", &basic("wrong"))], "")).status, 401);
        assert_eq!(app.handle(&req("GET", "/shihan/", &[("authorization", &basic(""))], "")).status, 401);
        let longer = format!("{KEY}x");
        assert_eq!(app.handle(&req("GET", "/shihan/", &[("authorization", &basic(&longer))], "")).status, 401);
        assert_eq!(app.handle(&req("GET", "/shihan/", &[("authorization", &basic(KEY))], "")).status, 200);
    }

    #[test]
    fn with_no_key_the_shihan_pages_are_closed() {
        let mut app = app(None);
        app.key = None;
        assert_eq!(app.handle(&req("GET", "/shihan/", &[("authorization", &basic(""))], "")).status, 404);
    }

    #[test]
    fn the_roster_counts_each_brush_for_itself() {
        let app = app(None);
        report(&app, ID, r#"{"name":"Hana <b>","events":[
            {"kind":"page_filled","page":"beads/the-bit"},
            {"kind":"page_filled","page":"names/naming.rust"},
            {"kind":"page_filled","page":"shelves/recursion.rust"},
            {"kind":"page_begun","page":"shelves/lending.rust"}]}"#);
        let roster = shihan(&app, "/shihan/");
        assert!(roster.contains("One copybook"));
        assert!(roster.contains("Hana &lt;b&gt;"), "names are escaped");
        // Python path: the-bit, naming.python. Rust path: the-bit, naming.rust, lending.rust.
        assert!(roster.contains("<td class=\"unheld\">1 of 2</td><td>2 of 3</td>"), "{roster}");

        let one = shihan(&app, &format!("/shihan/student?id={ID}"));
        assert!(one.contains("Rust: 2 of 3 pages filled"));
        assert!(one.contains("Python: 1 of 2 pages filled (no page opened in this brush)"));
        assert!(one.contains("class=\"page-begun\">begun "));
        let resp = app.handle(&req("GET", "/shihan/student?id=nobody", &[("authorization", &basic(KEY))], ""));
        assert_eq!(resp.status, 404);
    }

    #[test]
    fn a_branch_has_a_letter_of_its_own() {
        let app = app(None);
        let ask = |app: &App| {
            let resp = app.handle(&req("GET", "/api/copybook/letter", &[("x-copybook-id", ID)], ""));
            serde_json::from_slice::<serde_json::Value>(&resp.body).unwrap()
        };
        let before = ask(&app);
        let letters = before["letters"].as_array().unwrap();
        assert_eq!(letters.len(), 3, "two brushes of the first path, and the one branch with a letter and pages");
        assert_eq!(letters[2]["path"], "changes");
        assert_eq!(letters[2]["brush"], serde_json::Value::Null, "a branch with no brush of its own names none");
        assert_eq!(letters[2]["of"], 2);

        report(&app, ID, r#"{"name":"Hana","events":[
            {"kind":"page_filled","page":"changes/history"},
            {"kind":"page_filled","page":"unsung/only"}]}"#);
        assert_eq!(ask(&app)["letters"][2]["due"], false);
        report(&app, ID, r#"{"events":[{"kind":"page_filled","page":"changes/standing"}]}"#);
        let after = ask(&app);
        assert_eq!(after["letters"][2]["due"], true, "the branch is full, though the first path is untouched");
        assert_eq!(after["letters"][0]["due"], false);
        assert_eq!(after["letters"][0]["filled"], 0, "a branch's pages are not counted on the first path");
        let one = shihan(&app, &format!("/shihan/student?id={ID}"));
        assert!(one.contains("A letter of introduction is due: Changes,"), "{one}");
        assert!(one.contains("Changes: 2 of 2 pages filled"));
        assert!(one.contains("Unsung: 1 of 1 pages filled"));
        let roster = shihan(&app, "/shihan/");
        assert!(roster.contains("<th>Changes</th><th>Unsung</th><th>Last seen</th>"), "{roster}");
    }

    #[test]
    fn a_letter_is_due_when_the_path_is_full() {
        let app = app(None);
        let ask = |app: &App| {
            let resp = app.handle(&req("GET", "/api/copybook/letter", &[("x-copybook-id", ID)], ""));
            serde_json::from_slice::<serde_json::Value>(&resp.body).unwrap()
        };
        let before = ask(&app);
        assert_eq!(before["name"], serde_json::Value::Null);
        assert_eq!(before["letters"][0]["due"], false);

        report(&app, ID, r#"{"name":"Hana","events":[
            {"kind":"page_filled","page":"beads/the-bit"},
            {"kind":"page_filled","page":"names/naming.rust"},
            {"kind":"page_begun","page":"shelves/lending.rust"}]}"#);
        let partway = ask(&app);
        assert_eq!(partway["letters"][1]["due"], false, "a page begun is not a page filled");
        assert_eq!(partway["letters"][1]["filled"], 2);

        report(&app, ID, r#"{"events":[
            {"kind":"page_filled","page":"shelves/lending.rust"},
            {"kind":"page_filled","page":"shelves/recursion.rust"}]}"#);
        let after = ask(&app);
        assert_eq!(after["name"], "Hana");
        assert_eq!(after["letters"][0]["due"], false, "the Python path is not walked");
        assert_eq!(after["letters"][1]["due"], true);
        assert_eq!(after["letters"][1]["side"][0], "Title of shelves/recursion.rust");
        assert_eq!(after["letters"][1]["on"].as_str().unwrap().len(), 10);
        assert!(shihan(&app, &format!("/shihan/student?id={ID}")).contains("A letter of introduction is due: Rust"));
    }

    #[test]
    fn the_door_can_name_the_student() {
        let app = app(Some("x-forwarded-user"));
        let who = [("x-forwarded-user", "hana@example.org"), ("x-copybook-id", ID)];
        let body = r#"{"name":"Someone Else","events":[{"kind":"page_filled","page":"beads/the-bit"}]}"#;
        let resp = app.handle(&req("POST", "/api/copybook/events", &who, body));
        // Two lines: the name the door gave, and the page.
        assert_eq!(String::from_utf8(resp.body).unwrap(), r#"{"ok":true,"written":2}"#);
        let roster = shihan(&app, "/shihan/");
        assert!(roster.contains("student?id=hana@example.org"));
        assert!(!roster.contains("Someone Else"), "a named door ignores names from the browser");
        assert_eq!(app.handle(&req("POST", "/api/copybook/events", &[("x-copybook-id", ID)], body)).status, 401);
        shihan(&app, "/shihan/student?id=hana%40example.org");
    }

    #[test]
    fn the_door_can_give_a_name_to_show_beside_the_id() {
        let mut app = app(Some("x-forwarded-user"));
        app.name_headers = vec!["x-forwarded-preferred-username".into(), "x-forwarded-email".into()];
        let who = [("x-forwarded-user", "4217"), ("x-forwarded-preferred-username", "hana")];
        let body = r#"{"name":"Someone Else","events":[{"kind":"page_filled","page":"beads/the-bit"}]}"#;
        app.handle(&req("POST", "/api/copybook/events", &who, body));
        let roster = shihan(&app, "/shihan/");
        assert!(roster.contains("student?id=4217") && roster.contains("hana"), "{roster}");
        assert!(!roster.contains("Someone Else"));
        let me: serde_json::Value =
            serde_json::from_slice(&app.handle(&req("GET", "/api/copybook/whoami", &who, "")).body).unwrap();
        assert_eq!((me["fixed"].as_bool(), me["name"].as_str()), (Some(true), Some("hana")));
        let letter: serde_json::Value =
            serde_json::from_slice(&app.handle(&req("GET", "/api/copybook/letter", &who, "")).body).unwrap();
        assert_eq!(letter["name"], "hana");
        // The second header serves when the first is missing or empty.
        let by_email = [("x-forwarded-user", "4217"), ("x-forwarded-preferred-username", " "), ("x-forwarded-email", "hana@example.org")];
        let second: serde_json::Value =
            serde_json::from_slice(&app.handle(&req("GET", "/api/copybook/whoami", &by_email, "")).body).unwrap();
        assert_eq!(second["name"], "hana@example.org");
        // With no name given, the id stands in.
        let bare: serde_json::Value = serde_json::from_slice(
            &app.handle(&req("GET", "/api/copybook/whoami", &[("x-forwarded-user", "4217")], "")).body,
        )
        .unwrap();
        assert_eq!(bare["name"], "4217");
    }

    #[test]
    fn the_ledger_is_read_back() {
        let dir = std::env::temp_dir().join(format!("terakoya-ledger-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ledger.jsonl");
        let _ = fs::remove_file(&path);
        let entry = |kind: &str| Entry {
            at: "2026-11-28T10:00:00Z".into(),
            student: ID.into(),
            kind: kind.into(),
            page: Some("beads/the-bit".into()),
            name: None,
            said_at: None,
        };
        {
            let mut ledger = Ledger::open(&path).unwrap();
            assert!(ledger.record(entry("page_begun")).unwrap());
            assert!(ledger.record(entry("page_filled")).unwrap());
            assert!(!ledger.record(entry("page_filled")).unwrap());
        }
        let mut ledger = Ledger::open(&path).unwrap();
        assert!(ledger.book.students[ID].pages["beads/the-bit"].filled.is_some());
        assert!(!ledger.record(entry("page_filled")).unwrap());
        assert_eq!(fs::read_to_string(&path).unwrap().lines().count(), 2);

        // The shihan may take a copy of it, and nobody else may.
        let mut app = app(None);
        app.ledger = Mutex::new(ledger);
        let copy = app.handle(&req("GET", "/shihan/ledger.jsonl", &[("authorization", &basic(KEY))], ""));
        assert_eq!((copy.status, copy.body), (200, fs::read(&path).unwrap()));
        assert_eq!(app.handle(&req("GET", "/shihan/ledger.jsonl", &[], "")).status, 401);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn files_above_the_site_are_not_served() {
        let app = app(None);
        assert_eq!(app.handle(&req("GET", "/../Cargo.toml", &[], "")).status, 404);
        assert_eq!(app.handle(&req("GET", "/.hidden", &[], "")).status, 404);
        assert_eq!(app.handle(&req("POST", "/api/run", &[], "{}")).status, 404);
    }

    #[test]
    fn programs_are_passed_to_the_runner_and_its_answer_handed_back() {
        // A stand-in runner: it answers one request, saying what it was sent.
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let stand_in = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut got = Vec::new();
            let mut buf = [0u8; 1024];
            while !got.ends_with(b"}") {
                let n = stream.read(&mut buf).unwrap();
                got.extend_from_slice(&buf[..n]);
            }
            let body = r#"{"stage":"run","ok":true,"timed_out":false,"stdout":"7\n","stderr":""}"#;
            write!(stream, "HTTP/1.0 200 OK\r\nContent-Length: {}\r\n\r\n{body}", body.len()).unwrap();
            String::from_utf8(got).unwrap()
        });
        let mut app = app(None);
        app.runner = Some(address);
        let sent = r#"{"lang":"rust","code":"fn main() {}"}"#;
        let resp = app.handle(&req("POST", "/api/run", &[], sent));
        assert_eq!(resp.status, 200);
        let answer: serde_json::Value = serde_json::from_slice(&resp.body).unwrap();
        assert_eq!(answer["stdout"], "7\n");
        let got = stand_in.join().unwrap();
        assert!(got.starts_with("POST /api/run HTTP/1.0\r\n"), "{got}");
        assert!(got.ends_with(sent), "{got}");
        assert_eq!(app.running.load(Ordering::SeqCst), 0);
        assert!(!got.contains("X-Terakoya-Student"), "with no door, nobody is named");
    }

    #[test]
    fn behind_a_door_the_runner_is_told_whose_program_it_is() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let stand_in = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut got = Vec::new();
            let mut buf = [0u8; 1024];
            while !got.ends_with(b"}") {
                let n = stream.read(&mut buf).unwrap();
                got.extend_from_slice(&buf[..n]);
            }
            write!(stream, "HTTP/1.0 200 OK\r\nContent-Length: 2\r\n\r\n{{}}").unwrap();
            String::from_utf8(got).unwrap()
        });
        let mut app = app(Some("x-forwarded-user"));
        app.runner = Some(address);
        let sent = r#"{"lang":"rust","code":"fn main() {}"}"#;
        // Unnamed, nothing is run and the runner is never called.
        assert_eq!(app.handle(&req("POST", "/api/run", &[], sent)).status, 401);
        let who = [("x-forwarded-user", "hana\r\nX-Evil: 1"), ("x-terakoya-student", "taro")];
        assert_eq!(app.handle(&req("POST", "/api/run", &who, sent)).status, 200);
        let got = stand_in.join().unwrap();
        assert!(got.contains("\r\nX-Terakoya-Student: hana__X-Evil__1\r\n"), "{got}");
        assert!(!got.contains("taro"), "a name the browser sends is not passed on");
    }

    #[test]
    fn terminal_requests_go_to_the_keeper_only_for_named_students() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let stand_in = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut got = Vec::new();
            let mut buf = [0u8; 1024];
            while !got.ends_with(b"\r\n\r\n") {
                let n = stream.read(&mut buf).unwrap();
                got.extend_from_slice(&buf[..n]);
            }
            write!(stream, "HTTP/1.0 200 OK\r\nContent-Length: 2\r\n\r\n{{}}").unwrap();
            String::from_utf8(got).unwrap()
        });
        // With no door there are no terminals at all, runner or not.
        let mut open = app(None);
        open.runner = Some(address.clone());
        assert_eq!(open.handle(&req("GET", "/api/term/output?session=1&from=0", &[], "")).status, 404);

        let mut app = app(Some("x-forwarded-user"));
        app.runner = Some(address);
        assert_eq!(app.handle(&req("GET", "/api/term/output?session=1&from=0", &[], "")).status, 401);
        let who = [("x-forwarded-user", "hana")];
        assert_eq!(app.handle(&req("GET", "/api/term/output?from=0 HTTP/1.0\r\nX-Evil: 1", &who, "")).status, 404);
        assert_eq!(app.handle(&req("GET", "/api/term/output?session=1&from=0", &who, "")).status, 200);
        // The cargo terminal is passed on by the same rules. The stand-in
        // answers once, so here it is the refusals that are looked at, and
        // that the request was sent on at all (the keeper is gone: 503).
        assert_eq!(app.handle(&req("GET", "/api/cargo/output?session=1&from=0", &[], "")).status, 401);
        assert_eq!(open.handle(&req("GET", "/api/cargo/output?session=1&from=0", &[], "")).status, 404);
        assert_eq!(app.handle(&req("GET", "/api/cargo/output?session=1&from=0", &who, "")).status, 503);
        // And the kube terminal.
        assert_eq!(app.handle(&req("GET", "/api/kube/output?session=1&from=0", &[], "")).status, 401);
        assert_eq!(open.handle(&req("GET", "/api/kube/output?session=1&from=0", &[], "")).status, 404);
        assert_eq!(app.handle(&req("GET", "/api/kube/output?session=1&from=0", &who, "")).status, 503);
        let got = stand_in.join().unwrap();
        assert!(got.starts_with("GET /api/term/output?session=1&from=0 HTTP/1.0\r\n"), "{got}");
        assert!(got.contains("\r\nX-Terakoya-Student: hana\r\n"), "{got}");
    }

    /// A stand-in keeper that answers one request with `body`.
    fn keeper_saying(body: &'static str) -> (String, std::thread::JoinHandle<String>) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let thread = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut got = Vec::new();
            let mut buf = [0u8; 1024];
            while !got.ends_with(b"\r\n\r\n") {
                let n = stream.read(&mut buf).unwrap();
                got.extend_from_slice(&buf[..n]);
            }
            write!(stream, "HTTP/1.0 200 OK\r\nContent-Length: {}\r\n\r\n{body}", body.len()).unwrap();
            String::from_utf8(got).unwrap()
        });
        (address, thread)
    }

    #[test]
    fn the_shihan_sees_who_is_at_a_desk() {
        let (address, keeper) = keeper_saying(
            r#"{"max":30,"idle_after":900,"desks":[
                {"student":"hana","kind":"jj","pod":"jj-1","idle":40,"since":700,"busy":false},
                {"student":"hana","kind":"rust","pod":null,"idle":0,"since":2,"busy":true},
                {"student":"newcomer","kind":"rust","pod":"rust-9","idle":5400,"since":7200,"busy":false}]}"#,
        );
        let mut app = app(Some("x-forwarded-user"));
        app.runner = Some(address);
        app.name_headers = vec!["x-name".into()];
        let who = [("x-forwarded-user", "hana"), ("x-name", "Hana of Edo")];
        app.handle(&req("POST", "/api/copybook/events", &who, r#"{"events":[{"kind":"page_begun","page":"beads/the-bit"}]}"#));

        let roster = shihan(&app, "/shihan/");
        assert!(keeper.join().unwrap().starts_with("GET /desks HTTP/1.0\r\n"));
        assert!(roster.contains("3 of 30 taken"), "{roster}");
        assert!(roster.contains("put away after 15 minutes without use"));
        assert!(roster.contains(">Hana of Edo</a></td><td>jj terminal</td><td>12 minutes</td><td>40 seconds ago</td><td><code>jj-1</code>"));
        assert!(roster.contains("<td>Rust</td><td>2 seconds</td><td>in use this moment</td><td><code>being made ready</code>"));
        assert!(roster.contains("<code>newcomer</code></td><td>Rust</td><td>2 hours</td><td>2 hours ago</td>"), "one at a desk who is not yet in the ledger");

        // And on the student's own page.
        let (address, keeper) = keeper_saying(r#"{"max":30,"idle_after":900,"desks":[{"student":"hana","kind":"jj","pod":"jj-1","idle":40,"since":700,"busy":false}]}"#);
        app.runner = Some(address);
        let one = shihan(&app, "/shihan/student?id=hana");
        keeper.join().unwrap();
        assert!(one.contains("At a desk now: jj terminal, for 12 minutes, last used 40 seconds ago."), "{one}");
    }

    #[test]
    fn the_roster_still_comes_when_the_keeper_does_not_answer() {
        let mut app = app(Some("x-forwarded-user"));
        let gone = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().to_string();
        app.runner = Some(gone);
        assert!(shihan(&app, "/shihan/").contains("The keeper did not answer"));
        // A lone shared runner, with no door: said plainly, and nobody is asked.
        let mut plain = super::tests::app(None);
        plain.runner = Some("127.0.0.1:1".into());
        assert!(shihan(&plain, "/shihan/").contains("one runner shared by all"));
        // No runner at all: nothing is said of desks.
        assert!(!shihan(&super::tests::app(None), "/shihan/").contains("Desks"));
    }

    #[test]
    fn lengths_of_time_are_said_roughly() {
        assert_eq!([span(0), span(1), span(89), span(90), span(900), span(5399), span(5400), span(86400)],
                   ["0 seconds", "1 second", "89 seconds", "2 minutes", "15 minutes", "90 minutes", "2 hours", "24 hours"]);
    }

    #[test]
    fn a_runner_that_is_away_or_full_is_a_503() {
        let mut app = app(None);
        // Nothing listens here: the port was open a moment ago and is closed.
        let gone = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().to_string();
        app.runner = Some(gone);
        assert_eq!(app.handle(&req("POST", "/api/run", &[], "{}")).status, 503);
        app.running.store(MAX_RUNNING, Ordering::SeqCst);
        assert_eq!(app.handle(&req("POST", "/api/run", &[], "{}")).status, 503);
        assert_eq!(app.running.load(Ordering::SeqCst), MAX_RUNNING);
    }

    #[test]
    fn dates_come_out_right() {
        assert_eq!(iso(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(iso(1_795_860_245), "2026-11-28T10:04:05Z");
        assert_eq!(when("2026-11-28T10:04:05Z"), "2026-11-28 10:04");
    }
}
