//! The terakoya's keeper: it gives each student pods of their own.
//!
//! The site sends it what a student asks to have run, with a header saying
//! which student (the site knows, from the sign-in door). The keeper:
//!
//! 1. starts a pod for that student if they have none, from a template;
//! 2. passes the request to the program in that pod and hands back its answer;
//! 3. deletes the pod once the student has been idle for a while.
//!
//! One student's work never runs in another student's pod.
//!
//! There are four kinds of pod, and a student may have one of each:
//!
//! ```text
//! rust   POST /api/run       a Rust program, for the runner (runner/)
//! jj     /api/term/...       a terminal with jj in it (terminal/)
//! cargo  /api/cargo/...      a terminal with cargo in it (terminal/)
//! kube   /api/kube/...       a terminal with kubectl and a practice
//!                            cluster in it (terminal/)
//! ```
//!
//! The three terminals are the same program in different images. It answers
//! to any of the paths, so a request is passed on as it came.
//!
//! Every request carries the header `X-Terakoya-Student: <who>`. A Rust
//! program, or opening a terminal, starts the pod if need be. The other
//! terminal requests only reach a pod that is already there, so a window
//! left open in a browser does not bring a removed pod back, and does not
//! count as the student being busy. `GET /healthz` says "ok", and
//! `GET /desks` lists who has a pod just now, for the shihan's pages.
//!
//! HOW IT TALKS TO THE CLUSTER. It speaks plain HTTP to `kubectl proxy`,
//! which runs beside it in the same pod and holds the pod's credentials. So
//! there is no TLS in this program, and what it may do is exactly what its
//! service account is allowed: create, look at and delete pods in one
//! namespace that holds nothing but students' pods.
//!
//! WHAT IT TRUSTS. Whoever can reach it can name any student. Only the site
//! may reach it (the cluster's network rules see to that), and the site only
//! passes on a name the sign-in door gave it.
//!
//! WHAT IT REMEMBERS. Which student has which pod, in memory only. When it
//! starts it looks for pods a previous keeper left and takes them over, so a
//! restart loses nobody's pod and leaks none.
//!
//! Settings, from the environment:
//!
//! ```text
//! TERAKOYA_KEEPER_LISTEN     address to listen on               (127.0.0.1:8002)
//! TERAKOYA_KEEPER_API        host:port of kubectl proxy         (127.0.0.1:8003)
//! TERAKOYA_KEEPER_NAMESPACE  where students' pods live          (terakoya-students)
//! TERAKOYA_KEEPER_POD_FILE   the Rust pod's template, as JSON   (student-pod.json)
//! TERAKOYA_KEEPER_JJ_POD_FILE  the jj pod's template; with none,
//!                            there are no jj terminals          (none)
//! TERAKOYA_KEEPER_CARGO_POD_FILE  the cargo pod's template; with none,
//!                            there are no cargo terminals       (none)
//! TERAKOYA_KEEPER_KUBE_POD_FILE  the kube pod's template; with none,
//!                            there are no kube terminals        (none)
//! TERAKOYA_KEEPER_MAX_PODS   most pods at once                  (20)
//! TERAKOYA_KEEPER_IDLE       seconds idle before a pod is taken (900)
//! TERAKOYA_KEEPER_PORT       the runner's port in each pod      (8001)
//! ```

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const MAX_BODY: usize = 160 * 1024;
const MAX_ANSWER: usize = 4 * 1024 * 1024;
/// A terminal window waiting for output holds one for up to 20 s.
const WORKERS: usize = 96;
/// How long a new pod may take to answer before the student is told to try again.
const POD_START: Duration = Duration::from_secs(60);
/// The runner's own limits are 30 s to compile and 5 s to run, and a
/// terminal window waits up to 20 s for output.
const PATIENCE: Duration = Duration::from_secs(60);
const LABEL: &str = "terakoya/student";
const KIND: &str = "terakoya/kind";
const WHO: &str = "terakoya/student-id";

/// One request, and its status and body. HTTP/1.0 on purpose: the answer
/// then comes whole and the connection closes after it.
fn http(
    to: &str,
    method: &str,
    path: &str,
    body: &[u8],
    patience: Duration,
) -> Result<(u16, Vec<u8>), String> {
    let address = to.to_socket_addrs().map_err(|e| e.to_string())?.next().ok_or("no such host")?;
    let mut stream = TcpStream::connect_timeout(&address, Duration::from_secs(3)).map_err(|e| e.to_string())?;
    stream.set_read_timeout(Some(patience)).map_err(|e| e.to_string())?;
    stream.set_write_timeout(Some(Duration::from_secs(10))).map_err(|e| e.to_string())?;
    let head = format!(
        "{method} {path} HTTP/1.0\r\nHost: {to}\r\nContent-Type: application/json\r\nAccept: application/json\r\nContent-Length: {}\r\n\r\n",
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

/// What the keeper asks of the cluster. A trait so the tests can stand in
/// for the cluster.
trait Cluster: Send + Sync {
    /// Starts a pod; `Err(Full)` if the cluster will not hold another.
    fn create(&self, pod: &Value) -> Result<(), Trouble>;
    /// The pod's address, once it has one. `Err(Gone)` if there is no such pod.
    fn address(&self, name: &str) -> Result<Option<String>, Trouble>;
    fn delete(&self, name: &str) -> Result<(), Trouble>;
    /// Every student pod there is.
    fn list(&self) -> Result<Vec<Found>, Trouble>;
    /// Passes a request to the program in the pod at `address`.
    fn send(&self, address: &str, method: &str, path: &str, body: &[u8]) -> Result<(u16, Vec<u8>), String>;
}

/// A pod found in the cluster.
#[derive(Clone)]
struct Found {
    name: String,
    student: String,
    kind: String,
    /// Being deleted, or finished.
    over: bool,
}

#[derive(Debug, PartialEq)]
enum Trouble {
    Full,
    Gone,
    Other(String),
}

struct Kube {
    api: String,
    namespace: String,
    port: u16,
}

impl Kube {
    fn pods(&self, rest: &str) -> String {
        format!("/api/v1/namespaces/{}/pods{rest}", self.namespace)
    }

    fn call(&self, method: &str, path: &str, body: &[u8]) -> Result<(u16, Value), Trouble> {
        let (status, body) =
            http(&self.api, method, path, body, Duration::from_secs(15)).map_err(|e| Trouble::Other(format!("the cluster: {e}")))?;
        Ok((status, serde_json::from_slice(&body).unwrap_or(Value::Null)))
    }
}

fn refused(what: &str, status: u16, answer: &Value) -> Trouble {
    Trouble::Other(format!("{what}: the cluster answered {status}: {}", answer["message"].as_str().unwrap_or("")))
}

impl Cluster for Kube {
    fn create(&self, pod: &Value) -> Result<(), Trouble> {
        let (status, answer) = self.call("POST", &self.pods(""), pod.to_string().as_bytes())?;
        match status {
            200..=299 => Ok(()),
            // 403 with "exceeded quota": the namespace holds all it may.
            403 if answer["message"].as_str().is_some_and(|m| m.contains("quota")) => Err(Trouble::Full),
            _ => Err(refused("starting a pod", status, &answer)),
        }
    }

    fn address(&self, name: &str) -> Result<Option<String>, Trouble> {
        let (status, pod) = self.call("GET", &self.pods(&format!("/{name}")), b"")?;
        match status {
            200 => {
                let over = !pod["metadata"]["deletionTimestamp"].is_null()
                    || matches!(pod["status"]["phase"].as_str(), Some("Failed" | "Succeeded"));
                if over {
                    return Err(Trouble::Gone);
                }
                Ok(pod["status"]["podIP"].as_str().filter(|ip| !ip.is_empty()).map(|ip| {
                    // An IPv6 address needs brackets before a port.
                    if ip.contains(':') { format!("[{ip}]:{}", self.port) } else { format!("{ip}:{}", self.port) }
                }))
            }
            404 => Err(Trouble::Gone),
            _ => Err(refused("looking at a pod", status, &pod)),
        }
    }

    fn delete(&self, name: &str) -> Result<(), Trouble> {
        let (status, answer) = self.call("DELETE", &self.pods(&format!("/{name}?gracePeriodSeconds=2")), b"")?;
        match status {
            200..=299 | 404 => Ok(()),
            _ => Err(refused("deleting a pod", status, &answer)),
        }
    }

    fn list(&self) -> Result<Vec<Found>, Trouble> {
        let (status, answer) = self.call("GET", &self.pods(&format!("?labelSelector={}", LABEL.replace('/', "%2F"))), b"")?;
        if status != 200 {
            return Err(refused("listing pods", status, &answer));
        }
        Ok(answer["items"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .filter_map(|pod| {
                        let meta = &pod["metadata"];
                        let over = !meta["deletionTimestamp"].is_null()
                            || matches!(pod["status"]["phase"].as_str(), Some("Failed" | "Succeeded"));
                        Some(Found {
                            name: meta["name"].as_str()?.to_string(),
                            student: meta["annotations"][WHO].as_str()?.to_string(),
                            kind: meta["labels"][KIND].as_str().unwrap_or("rust").to_string(),
                            over,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default())
    }

    fn send(&self, address: &str, method: &str, path: &str, body: &[u8]) -> Result<(u16, Vec<u8>), String> {
        http(address, method, path, body, PATIENCE)
    }
}

/// A student's place: their pod, if it has been started.
struct Place {
    /// Held while the pod is being started or replaced, not while it is
    /// being used.
    pod: Mutex<Option<Pod>>,
    /// Requests now using this place. While there are any, the pod is not
    /// taken away.
    busy: AtomicUsize,
    /// Those of them that are the student doing something: a program
    /// running, a key pressed. A terminal window merely waiting for output
    /// is not among these.
    working: AtomicUsize,
    last_used: Mutex<Instant>,
    /// When the student was given this place (or when this keeper found it).
    since: Instant,
}

#[derive(Clone)]
struct Pod {
    name: String,
    /// Known once the pod has answered.
    address: Option<String>,
}

struct Keeper {
    cluster: Box<dyn Cluster>,
    /// The pod template for each kind there is.
    templates: HashMap<String, Value>,
    max_pods: usize,
    idle: Duration,
    pod_start: Duration,
    places: Mutex<HashMap<String, Arc<Place>>>,
    /// When this keeper started, in seconds: with `next`, it makes pod names
    /// that no earlier keeper can have used.
    born: u64,
    next: AtomicU64,
}

/// The part of a pod's name that stands for the student: a hash of who they
/// are. Their own name cannot be used, as pod names allow few characters.
/// The rest of the name is when the keeper started and a count, so a new pod
/// never has the name of one still being deleted.
fn tag(student: &str) -> String {
    Sha256::digest(student.as_bytes()).iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// What is answered for a kind of pod this school was given no template
/// for. The pages look for these words (assets/js/term.js).
const NO_SUCH_DESK: &str = "no desk of this kind in this school";

fn answer(status: u16, error: &str) -> (u16, Vec<u8>) {
    (status, json!({ "error": error }).to_string().into_bytes())
}

impl Keeper {
    /// The template for a kind of pod, made out to one student.
    fn pod_for(&self, kind: &str, student: &str) -> (String, Value) {
        let name =
            format!("{kind}-{}-{:x}-{:x}", tag(student), self.born, self.next.fetch_add(1, Ordering::Relaxed));
        let mut pod = self.templates[kind].clone();
        pod["metadata"]["name"] = json!(name);
        pod["metadata"]["labels"][LABEL] = json!(tag(student));
        pod["metadata"]["labels"][KIND] = json!(kind);
        pod["metadata"]["annotations"][WHO] = json!(student);
        if let Some(meta) = pod["metadata"].as_object_mut() {
            meta.remove("namespace"); // the keeper's own setting says where
        }
        (name, pod)
    }

    /// Takes over the pods an earlier keeper left. Two of a kind for one
    /// student cannot both be kept; the extra is deleted.
    fn adopt(&self) -> Result<usize, Trouble> {
        let mut places = self.places.lock().unwrap();
        let mut kept = 0;
        for found in self.cluster.list()? {
            let key = key(&found.kind, &found.student);
            // Also gone: pods of a kind this keeper no longer hands out.
            if found.over || places.contains_key(&key) || !self.templates.contains_key(&found.kind) {
                let _ = self.cluster.delete(&found.name);
                continue;
            }
            places.insert(
                key,
                Arc::new(Place {
                    pod: Mutex::new(Some(Pod { name: found.name, address: None })),
                    busy: AtomicUsize::new(0),
                    working: AtomicUsize::new(0),
                    last_used: Mutex::new(Instant::now()),
                    since: Instant::now(),
                }),
            );
            kept += 1;
        }
        Ok(kept)
    }

    /// The student's place for a kind of pod. If they have none, one is
    /// made when `start` allows and there is room.
    fn place(&self, kind: &str, student: &str, start: bool) -> Result<Arc<Place>, Trouble> {
        let mut places = self.places.lock().unwrap();
        if let Some(place) = places.get(&key(kind, student)) {
            place.busy.fetch_add(1, Ordering::SeqCst);
            return Ok(place.clone());
        }
        if !start {
            return Err(Trouble::Gone);
        }
        if places.len() >= self.max_pods {
            return Err(Trouble::Full);
        }
        let place = Arc::new(Place {
            pod: Mutex::new(None),
            busy: AtomicUsize::new(1),
            working: AtomicUsize::new(0),
            last_used: Mutex::new(Instant::now()),
            since: Instant::now(),
        });
        places.insert(key(kind, student), place.clone());
        Ok(place)
    }

    /// Makes sure the student's pod is there and answering; its address.
    fn ready(&self, kind: &str, student: &str, pod: &mut Option<Pod>) -> Result<String, Trouble> {
        if let Some(Pod { address: Some(address), .. }) = pod {
            return Ok(address.clone());
        }
        if pod.is_none() {
            let (name, made) = self.pod_for(kind, student);
            self.cluster.create(&made)?;
            println!("started {name} for {student}");
            *pod = Some(Pod { name, address: None });
        }
        let name = pod.as_ref().expect("just set").name.clone();
        let began = Instant::now();
        loop {
            match self.cluster.address(&name) {
                Ok(Some(address)) => {
                    // It has an address before the runner inside is listening.
                    if TcpStream::connect_timeout(
                        &address.to_socket_addrs().map_err(|e| Trouble::Other(e.to_string()))?.next().ok_or(Trouble::Gone)?,
                        Duration::from_secs(1),
                    )
                    .is_ok()
                    {
                        pod.as_mut().expect("set above").address = Some(address.clone());
                        return Ok(address);
                    }
                }
                Ok(None) => {}
                Err(trouble) => {
                    *pod = None;
                    return Err(trouble);
                }
            }
            if began.elapsed() >= self.pod_start {
                return Err(Trouble::Other(format!("{name} did not come up in time")));
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    /// Lets go of a pod that has failed us, so the next try starts afresh.
    /// Only if it is still the pod at `address`: another request may have
    /// replaced it already.
    fn discard(&self, pod: &mut Option<Pod>, address: Option<&str>) {
        if address.is_some() && pod.as_ref().and_then(|p| p.address.as_deref()) != address {
            return;
        }
        if let Some(lost) = pod.take() {
            println!("letting go of {}", lost.name);
            if let Err(e) = self.cluster.delete(&lost.name) {
                eprintln!("terakoya-keeper: {e:?}");
            }
        }
    }

    /// Passes one request to the student's pod of this kind.
    ///
    /// `start`: may a pod be started for it? `counts`: is this the student
    /// doing something, so that the pod should be kept a while longer?
    fn pass(&self, kind: &str, student: &str, start: bool, counts: bool, method: &str, path: &str, body: &[u8]) -> (u16, Vec<u8>) {
        let full = || answer(503, "every desk is taken just now");
        let place = match self.place(kind, student, start) {
            Ok(place) => place,
            Err(Trouble::Full) => return full(),
            Err(_) => return answer(410, "your desk has been put away"),
        };
        if counts {
            place.working.fetch_add(1, Ordering::SeqCst);
        }
        let mut last = answer(503, "your desk could not be made ready");
        // Twice: a pod that has gone away since last time is replaced once.
        for _ in 0..2 {
            // The lock is for getting the pod ready, and is let go before
            // the pod is used: a terminal has several requests in the air.
            let ready = {
                let mut pod = place.pod.lock().unwrap();
                if pod.is_none() && !start {
                    last = answer(410, "your desk has been put away");
                    break;
                }
                let ready = self.ready(kind, student, &mut pod);
                if let Err(Trouble::Other(e)) = &ready {
                    eprintln!("terakoya-keeper: {e}");
                    self.discard(&mut pod, None);
                }
                ready
            };
            match ready {
                Ok(address) => match self.cluster.send(&address, method, path, body) {
                    Ok(found) => {
                        last = found;
                        break;
                    }
                    Err(e) => {
                        eprintln!("terakoya-keeper: the {kind} pod for {student}: {e}");
                        self.discard(&mut place.pod.lock().unwrap(), Some(&address));
                    }
                },
                Err(Trouble::Full) => {
                    last = full();
                    break;
                }
                Err(Trouble::Gone) => {}
                Err(Trouble::Other(_)) => break,
            }
        }
        if counts {
            *place.last_used.lock().unwrap() = Instant::now();
            place.working.fetch_sub(1, Ordering::SeqCst);
        }
        place.busy.fetch_sub(1, Ordering::SeqCst);
        // A place with no pod holds a desk for nobody: give it back.
        self.places.lock().unwrap().retain(|_, p| {
            p.busy.load(Ordering::SeqCst) > 0 || p.pod.try_lock().map(|pod| pod.is_some()).unwrap_or(true)
        });
        last
    }

    /// Takes away the pods of students who have been idle long enough.
    /// Returns how many.
    fn reap(&self) -> usize {
        let taken: Vec<(String, Arc<Place>)> = {
            let mut places = self.places.lock().unwrap();
            let idle: Vec<String> = places
                .iter()
                .filter(|(_, p)| p.busy.load(Ordering::SeqCst) == 0 && p.last_used.lock().unwrap().elapsed() >= self.idle)
                .map(|(student, _)| student.clone())
                .collect();
            // Out of the map while it is held: a student who returns this
            // instant gets a new place and a new pod, never this one.
            idle.into_iter().filter_map(|whose| places.remove(&whose).map(|p| (whose, p))).collect()
        };
        for (student, place) in &taken {
            if let Some(pod) = place.pod.lock().unwrap().take() {
                println!("{} has been idle: taking {}", student.replace('\0', " of "), pod.name);
                if let Err(e) = self.cluster.delete(&pod.name) {
                    eprintln!("terakoya-keeper: {e:?}");
                }
            }
        }
        taken.len()
    }

    /// Who has a desk just now, for the shihan's pages: the site asks, and
    /// shows it behind the shihan's key. Names of pods and of students, how
    /// long each has had theirs and how long since they last used it.
    fn desks(&self) -> (u16, Vec<u8>) {
        let places = self.places.lock().unwrap();
        let mut desks: Vec<Value> = places
            .iter()
            .map(|(whose, place)| {
                let (kind, student) = whose.split_once('\0').unwrap_or(("", whose));
                json!({
                    "student": student,
                    "kind": kind,
                    // Not waited for: a pod being started is simply not named yet.
                    "pod": place.pod.try_lock().ok().and_then(|pod| pod.as_ref().map(|p| p.name.clone())),
                    "idle": place.last_used.lock().unwrap().elapsed().as_secs(),
                    "since": place.since.elapsed().as_secs(),
                    "busy": place.working.load(Ordering::SeqCst) > 0,
                })
            })
            .collect();
        desks.sort_by(|a, b| (a["student"].as_str(), a["kind"].as_str()).cmp(&(b["student"].as_str(), b["kind"].as_str())));
        let answer = json!({ "max": self.max_pods, "idle_after": self.idle.as_secs(), "desks": desks });
        (200, answer.to_string().into_bytes())
    }

    /// `path` is the path with its query, as it is to be passed on.
    fn handle(&self, method: &str, path: &str, student: Option<&str>, body: &[u8]) -> (u16, Vec<u8>) {
        let ok = |s: &&str| !s.is_empty() && s.len() <= 100 && !s.chars().any(|c| c.is_control());
        let student = student.map(str::trim).filter(ok);
        let bare = path.split('?').next().unwrap_or("");
        let (kind, start, counts) = match (method, bare) {
            ("GET", "/healthz") => return (200, b"\"ok\"".to_vec()),
            ("GET", "/desks") => return self.desks(),
            ("POST", "/api/run") => ("rust", true, true),
            ("POST", "/api/term/open") => ("jj", true, true),
            // A window waiting for output is not the student doing anything.
            ("GET", "/api/term/output") => ("jj", false, false),
            ("POST", "/api/term/input" | "/api/term/resize" | "/api/term/check") => ("jj", false, bare != "/api/term/check"),
            ("POST", "/api/cargo/open") => ("cargo", true, true),
            ("GET", "/api/cargo/output") => ("cargo", false, false),
            ("POST", "/api/cargo/input" | "/api/cargo/resize" | "/api/cargo/check") => ("cargo", false, bare != "/api/cargo/check"),
            ("POST", "/api/kube/open") => ("kube", true, true),
            ("GET", "/api/kube/output") => ("kube", false, false),
            ("POST", "/api/kube/input" | "/api/kube/resize" | "/api/kube/check") => ("kube", false, bare != "/api/kube/check"),
            _ => return answer(404, "no such endpoint"),
        };
        // A school may leave a kind of desk out. That is said in words a
        // page can tell from an address that does not exist at all.
        if !self.templates.contains_key(kind) {
            return answer(404, NO_SUCH_DESK);
        }
        match student {
            Some(student) => self.pass(kind, student, start, counts, method, path, body),
            None => answer(401, "nobody said whose this is"),
        }
    }
}

/// How a student's place of one kind is known. Neither part can hold the
/// character between them.
fn key(kind: &str, student: &str) -> String {
    format!("{kind}\0{student}")
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn number<T: std::str::FromStr>(name: &str, otherwise: T) -> T {
    env(name).and_then(|v| v.parse().ok()).unwrap_or(otherwise)
}

fn main() {
    let fail = |why: String| -> ! {
        eprintln!("terakoya-keeper: {why}");
        std::process::exit(1)
    };
    let template = |file: String| -> Value {
        let pod: Value = std::fs::read_to_string(&file)
            .map_err(|e| e.to_string())
            .and_then(|text| serde_json::from_str(&text).map_err(|e| e.to_string()))
            .unwrap_or_else(|e| fail(format!("{file}: {e}")));
        if pod["kind"] != "Pod" {
            fail(format!("{file}: not a Pod"));
        }
        pod
    };
    let mut templates = HashMap::new();
    templates.insert("rust".to_string(), template(env("TERAKOYA_KEEPER_POD_FILE").unwrap_or_else(|| "student-pod.json".into())));
    if let Some(file) = env("TERAKOYA_KEEPER_JJ_POD_FILE") {
        templates.insert("jj".to_string(), template(file));
    }
    if let Some(file) = env("TERAKOYA_KEEPER_CARGO_POD_FILE") {
        templates.insert("cargo".to_string(), template(file));
    }
    if let Some(file) = env("TERAKOYA_KEEPER_KUBE_POD_FILE") {
        templates.insert("kube".to_string(), template(file));
    }
    let listen = env("TERAKOYA_KEEPER_LISTEN").unwrap_or_else(|| "127.0.0.1:8002".into());
    let keeper = Arc::new(Keeper {
        cluster: Box::new(Kube {
            api: env("TERAKOYA_KEEPER_API").unwrap_or_else(|| "127.0.0.1:8003".into()),
            namespace: env("TERAKOYA_KEEPER_NAMESPACE").unwrap_or_else(|| "terakoya-students".into()),
            port: number("TERAKOYA_KEEPER_PORT", 8001),
        }),
        templates,
        max_pods: number("TERAKOYA_KEEPER_MAX_PODS", 20),
        idle: Duration::from_secs(number("TERAKOYA_KEEPER_IDLE", 900)),
        pod_start: POD_START,
        places: Mutex::new(HashMap::new()),
        born: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
        next: AtomicU64::new(0),
    });
    let server = match tiny_http::Server::http(&listen) {
        Ok(server) => Arc::new(server),
        Err(e) => fail(format!("cannot listen on {listen}: {e}")),
    };
    println!(
        "the keeper is at http://{listen}: at most {} pods, taken after {} s idle",
        keeper.max_pods,
        keeper.idle.as_secs()
    );
    let _ = ctrlc::set_handler(|| std::process::exit(0));

    // The proxy beside us may not be up yet; keep asking until it is.
    {
        let keeper = keeper.clone();
        std::thread::spawn(move || {
            loop {
                match keeper.adopt() {
                    Ok(kept) => {
                        println!("found {kept} pod(s) already here");
                        break;
                    }
                    // Usual for a moment at the start: the proxy beside us is still coming up.
                    Err(e) => eprintln!("terakoya-keeper: cannot see the cluster yet: {e:?}"),
                }
                std::thread::sleep(Duration::from_secs(2));
            }
            loop {
                std::thread::sleep(Duration::from_secs(15));
                keeper.reap();
            }
        });
    }

    let workers: Vec<_> = (0..WORKERS)
        .map(|_| {
            let (server, keeper) = (server.clone(), keeper.clone());
            std::thread::spawn(move || {
                while let Ok(mut request) = server.recv() {
                    let mut body = Vec::new();
                    let read = request.as_reader().take(MAX_BODY as u64 + 1).read_to_end(&mut body);
                    let (status, body) = if read.is_err() || body.len() > MAX_BODY {
                        answer(413, "program too long")
                    } else {
                        let student = request
                            .headers()
                            .iter()
                            .find(|h| h.field.equiv("X-Terakoya-Student"))
                            .map(|h| h.value.as_str().to_string());
                        let path = request.url().to_string();
                        keeper.handle(request.method().as_str(), &path, student.as_deref(), &body)
                    };
                    let kind = tiny_http::Header::from_bytes("Content-Type", "application/json").expect("plain header");
                    let _ = request.respond(tiny_http::Response::from_data(body).with_status_code(status).with_header(kind));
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
    use std::net::TcpListener;

    /// A pretend cluster. Every pod it "starts" shares one real listening
    /// socket, so the keeper's check that a pod answers has something to
    /// connect to. A request is answered with the name of the pod it reached.
    struct Pretend {
        listener: TcpListener,
        pods: Mutex<Vec<Found>>,
        room: usize,
        log: Mutex<Vec<String>>,
        /// Pod names whose runner has died.
        broken: Mutex<Vec<String>>,
    }

    impl Pretend {
        fn new(room: usize) -> Arc<Pretend> {
            Arc::new(Pretend {
                listener: TcpListener::bind("127.0.0.1:0").unwrap(),
                pods: Mutex::new(Vec::new()),
                room,
                log: Mutex::new(Vec::new()),
                broken: Mutex::new(Vec::new()),
            })
        }
        fn names(&self) -> Vec<String> {
            self.pods.lock().unwrap().iter().map(|p| p.name.clone()).collect()
        }
        fn log(&self) -> Vec<String> {
            self.log.lock().unwrap().clone()
        }
    }

    impl Cluster for Arc<Pretend> {
        fn create(&self, pod: &Value) -> Result<(), Trouble> {
            let mut pods = self.pods.lock().unwrap();
            if pods.len() >= self.room {
                return Err(Trouble::Full);
            }
            let name = pod["metadata"]["name"].as_str().unwrap().to_string();
            assert!(pods.iter().all(|p| p.name != name), "a pod name used twice");
            self.log.lock().unwrap().push(format!("create {name}"));
            pods.push(Found {
                name,
                student: pod["metadata"]["annotations"][WHO].as_str().unwrap().to_string(),
                kind: pod["metadata"]["labels"][KIND].as_str().unwrap().to_string(),
                over: false,
            });
            Ok(())
        }
        fn address(&self, name: &str) -> Result<Option<String>, Trouble> {
            if self.pods.lock().unwrap().iter().any(|p| p.name == name) {
                // All pretend pods share one address, with the pod's name
                // after it; connecting only looks at the part before.
                Ok(Some(self.listener.local_addr().unwrap().to_string()))
            } else {
                Err(Trouble::Gone)
            }
        }
        fn delete(&self, name: &str) -> Result<(), Trouble> {
            self.log.lock().unwrap().push(format!("delete {name}"));
            self.pods.lock().unwrap().retain(|p| p.name != name);
            Ok(())
        }
        fn list(&self) -> Result<Vec<Found>, Trouble> {
            Ok(self.pods.lock().unwrap().clone())
        }
        fn send(&self, _address: &str, method: &str, path: &str, body: &[u8]) -> Result<(u16, Vec<u8>), String> {
            // Which pod was meant: the one of the right kind belonging to
            // the student in the body.
            let student = String::from_utf8_lossy(body).to_string();
            let kind = if path.starts_with("/api/term/") {
                "jj"
            } else if path.starts_with("/api/cargo/") {
                "cargo"
            } else if path.starts_with("/api/kube/") {
                "kube"
            } else {
                "rust"
            };
            let pods = self.pods.lock().unwrap();
            let pod = pods.iter().find(|p| p.student == student && p.kind == kind).ok_or("no pod for them")?;
            if self.broken.lock().unwrap().contains(&pod.name) {
                return Err("connection refused".into());
            }
            self.log.lock().unwrap().push(format!("{method} {path} -> {}", pod.name));
            Ok((200, format!("ran in {}", pod.name).into_bytes()))
        }
    }

    fn keeper(cluster: &Arc<Pretend>, max_pods: usize, idle: Duration) -> Keeper {
        Keeper {
            cluster: Box::new(cluster.clone()),
            templates: ["rust", "jj", "cargo", "kube"]
                .iter()
                .map(|kind| {
                    let pod = json!({"kind": "Pod", "metadata": {"namespace": "elsewhere", "labels": {"app": "student"}}, "spec": {}});
                    (kind.to_string(), pod)
                })
                .collect(),
            max_pods,
            idle,
            pod_start: Duration::from_secs(2),
            places: Mutex::new(HashMap::new()),
            born: 1_800_000_000,
            next: AtomicU64::new(0),
        }
    }

    fn run(k: &Keeper, student: &str) -> (u16, String) {
        let (status, body) = k.handle("POST", "/api/run", Some(student), student.as_bytes());
        (status, String::from_utf8(body).unwrap())
    }

    #[test]
    fn each_student_gets_a_pod_of_their_own_and_keeps_it() {
        let cluster = Pretend::new(10);
        let k = keeper(&cluster, 10, Duration::from_secs(600));
        let (status, hana) = run(&k, "hana");
        assert_eq!(status, 200);
        let (_, taro) = run(&k, "taro");
        assert_ne!(hana, taro, "two students, two pods");
        assert_eq!(run(&k, "hana").1, hana, "the same pod the second time");
        assert_eq!(cluster.names().len(), 2);
        assert_eq!(cluster.log().iter().filter(|l| l.starts_with("create")).count(), 2);
    }

    #[test]
    fn the_pod_is_made_out_to_the_student() {
        let cluster = Pretend::new(10);
        let k = keeper(&cluster, 10, Duration::from_secs(600));
        let (name, pod) = k.pod_for("rust", "hana@example.org");
        assert!(name.starts_with("rust-") && name.len() < 60);
        assert!(name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'), "{name}");
        assert_eq!(pod["metadata"]["annotations"][WHO], "hana@example.org");
        assert_eq!(pod["metadata"]["labels"][LABEL], tag("hana@example.org"));
        assert_eq!(pod["metadata"]["labels"]["app"], "student", "the template's own labels stay");
        assert!(pod["metadata"]["namespace"].is_null());
        assert_eq!(pod["metadata"]["labels"][KIND], "rust");
        assert_ne!(k.pod_for("rust", "hana@example.org").0, name, "never the same name twice");
        assert_ne!(tag("hana"), tag("hanA"));
    }

    #[test]
    fn nobody_runs_without_a_name() {
        let cluster = Pretend::new(10);
        let k = keeper(&cluster, 10, Duration::from_secs(600));
        assert_eq!(k.handle("POST", "/api/run", None, b"x").0, 401);
        assert_eq!(k.handle("POST", "/api/run", Some("  "), b"x").0, 401);
        assert_eq!(k.handle("POST", "/api/run", Some("a\nb"), b"x").0, 401);
        assert_eq!(k.handle("GET", "/healthz", None, b"").0, 200);
        assert!(cluster.names().is_empty());
    }

    #[test]
    fn when_every_desk_is_taken_the_next_student_waits() {
        let cluster = Pretend::new(10);
        let k = keeper(&cluster, 2, Duration::from_secs(600));
        assert_eq!(run(&k, "hana").0, 200);
        assert_eq!(run(&k, "taro").0, 200);
        let (status, body) = run(&k, "yuki");
        assert_eq!(status, 503);
        assert!(body.contains("every desk is taken"));
        assert_eq!(run(&k, "hana").0, 200, "those seated carry on");
        assert_eq!(cluster.names().len(), 2);
    }

    #[test]
    fn a_full_cluster_is_also_a_503_and_holds_no_desk() {
        let cluster = Pretend::new(1);
        let k = keeper(&cluster, 10, Duration::from_secs(600));
        assert_eq!(run(&k, "hana").0, 200);
        assert_eq!(run(&k, "taro").0, 503);
        assert_eq!(k.places.lock().unwrap().len(), 1, "taro holds no place he cannot use");
    }

    #[test]
    fn an_idle_students_pod_is_taken_and_a_new_one_given_on_return() {
        let cluster = Pretend::new(10);
        let k = keeper(&cluster, 10, Duration::from_millis(50));
        let first = run(&k, "hana").1;
        assert_eq!(k.reap(), 0, "not idle yet");
        std::thread::sleep(Duration::from_millis(80));
        assert_eq!(k.reap(), 1);
        assert!(cluster.names().is_empty());
        let second = run(&k, "hana").1;
        assert_ne!(first, second, "a fresh pod, under a fresh name");
    }

    #[test]
    fn a_pod_that_has_died_is_replaced_once() {
        let cluster = Pretend::new(10);
        let k = keeper(&cluster, 10, Duration::from_secs(600));
        let first = run(&k, "hana").1;
        // Its runner stops answering.
        cluster.broken.lock().unwrap().push(first.trim_start_matches("ran in ").to_string());
        let (status, second) = run(&k, "hana");
        assert_eq!(status, 200);
        assert_ne!(first, second);
        assert_eq!(cluster.names().len(), 1, "the dead one was deleted");
    }

    #[test]
    fn a_pod_deleted_behind_our_back_is_replaced() {
        let cluster = Pretend::new(10);
        let k = keeper(&cluster, 10, Duration::from_secs(600));
        run(&k, "hana");
        cluster.pods.lock().unwrap().clear();
        assert_eq!(run(&k, "hana").0, 200);
        assert_eq!(cluster.names().len(), 1);
    }

    #[test]
    fn a_new_keeper_takes_over_the_pods_it_finds() {
        let cluster = Pretend::new(10);
        let old = keeper(&cluster, 10, Duration::from_secs(600));
        let hana = run(&old, "hana").1;
        run(&old, "taro");
        // A stray second pod for hana, and one already on its way out.
        let found = |name: &str, student: &str, kind: &str, over| Found {
            name: name.into(),
            student: student.into(),
            kind: kind.into(),
            over,
        };
        cluster.pods.lock().unwrap().push(found("rust-stray", "hana", "rust", false));
        cluster.pods.lock().unwrap().push(found("rust-leaving", "yuki", "rust", true));
        cluster.pods.lock().unwrap().push(found("old-kind-of-pod", "yuki", "cobol", false));

        let new = keeper(&cluster, 10, Duration::from_secs(600));
        assert_eq!(new.adopt().unwrap(), 2);
        assert_eq!(cluster.names().len(), 2, "the stray, the leaving one and the unknown kind are gone");
        assert_eq!(run(&new, "hana").1, hana, "hana still has her pod");
        assert_eq!(cluster.log().iter().filter(|l| l.starts_with("create")).count(), 2, "none made anew");
    }

    fn term(k: &Keeper, method: &str, what: &str, student: &str) -> (u16, String) {
        let (status, body) = k.handle(method, &format!("/api/term/{what}"), Some(student), student.as_bytes());
        (status, String::from_utf8(body).unwrap())
    }

    #[test]
    fn a_terminal_is_a_second_pod_of_another_kind() {
        let cluster = Pretend::new(10);
        let k = keeper(&cluster, 10, Duration::from_secs(600));
        let rust = run(&k, "hana").1;
        let (status, jj) = term(&k, "POST", "open", "hana");
        assert_eq!(status, 200);
        assert!(rust.contains("rust-") && jj.contains("jj-"), "{rust} {jj}");
        assert_eq!(term(&k, "POST", "input", "hana").1, jj, "typing goes to the same pod");
        assert_eq!(term(&k, "GET", "output?session=1&from=0", "hana").1, jj);
        assert!(cluster.log().iter().any(|l| l.starts_with("GET /api/term/output?session=1&from=0 -> jj-")), "the query is passed on");
        assert_eq!(cluster.names().len(), 2);
        assert_eq!(term(&k, "GET", "nothing", "hana").0, 404);
    }

    #[test]
    fn only_opening_a_terminal_starts_its_pod() {
        let cluster = Pretend::new(10);
        let k = keeper(&cluster, 10, Duration::from_secs(600));
        assert_eq!(term(&k, "POST", "input", "hana").0, 410);
        assert_eq!(term(&k, "GET", "output?session=1&from=0", "hana").0, 410);
        assert_eq!(term(&k, "POST", "check", "hana").0, 410);
        assert!(cluster.names().is_empty(), "nothing was started");
        assert!(k.places.lock().unwrap().is_empty());
        assert_eq!(term(&k, "POST", "open", "hana").0, 200);
    }

    #[test]
    fn a_window_left_open_does_not_keep_the_pod() {
        let cluster = Pretend::new(10);
        let k = keeper(&cluster, 10, Duration::from_millis(120));
        term(&k, "POST", "open", "hana");
        std::thread::sleep(Duration::from_millis(70));
        // Still waiting for output, and the page still looking at the state...
        assert_eq!(term(&k, "GET", "output?session=1&from=0", "hana").0, 200);
        assert_eq!(term(&k, "POST", "check", "hana").0, 200);
        std::thread::sleep(Duration::from_millis(70));
        // ...but nothing typed since it was opened.
        assert_eq!(k.reap(), 1);
        assert_eq!(term(&k, "GET", "output?session=1&from=0", "hana").0, 410, "and it is not brought back");
        // Typing, on the other hand, does keep it.
        term(&k, "POST", "open", "hana");
        std::thread::sleep(Duration::from_millis(70));
        term(&k, "POST", "input", "hana");
        std::thread::sleep(Duration::from_millis(70));
        assert_eq!(k.reap(), 0);
    }

    #[test]
    fn the_desks_in_use_can_be_listed() {
        let cluster = Pretend::new(10);
        let k = keeper(&cluster, 7, Duration::from_secs(600));
        run(&k, "taro");
        run(&k, "hana");
        term(&k, "POST", "open", "hana");
        let (status, body) = k.handle("GET", "/desks", None, b"");
        assert_eq!(status, 200);
        let got: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!((got["max"].as_u64(), got["idle_after"].as_u64()), (Some(7), Some(600)));
        let seen: Vec<(String, String)> = got["desks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| (d["student"].as_str().unwrap().to_string(), d["kind"].as_str().unwrap().to_string()))
            .collect();
        let want = [("hana", "jj"), ("hana", "rust"), ("taro", "rust")].map(|(s, k)| (s.to_string(), k.to_string()));
        assert_eq!(seen, want);
        let first = &got["desks"][0];
        assert!(first["pod"].as_str().unwrap().starts_with("jj-"));
        assert_eq!((first["busy"].as_bool(), first["idle"].as_u64().map(|s| s < 5)), (Some(false), Some(true)));
    }

    #[test]
    fn a_cargo_terminal_is_a_third_pod_and_is_not_the_jj_one() {
        let cluster = Pretend::new(10);
        let mut k = keeper(&cluster, 10, Duration::from_secs(600));
        let cargo = |k: &Keeper, method: &str, what: &str| {
            let (status, body) = k.handle(method, &format!("/api/cargo/{what}"), Some("hana"), b"hana");
            (status, String::from_utf8(body).unwrap())
        };
        assert_eq!(cargo(&k, "POST", "input").0, 410, "typing does not start a pod");
        let jj = term(&k, "POST", "open", "hana").1;
        let (status, own) = cargo(&k, "POST", "open");
        assert_eq!(status, 200);
        assert!(jj.contains("jj-") && own.contains("cargo-"), "{jj} {own}");
        assert_eq!(cargo(&k, "POST", "input").1, own, "typing goes to the cargo pod");
        assert_eq!(term(&k, "POST", "input", "hana").1, jj, "and the jj terminal is still its own");
        assert!(cluster.log().iter().any(|l| l.starts_with("GET /api/cargo/output?session=1&from=0 -> cargo-") || l.starts_with("POST /api/cargo/input -> cargo-")), "the path is passed on as it came");
        assert_eq!(cluster.names().len(), 2);
        assert_eq!(cargo(&k, "GET", "nothing").0, 404);
        k.templates.remove("cargo");
        assert_eq!(cargo(&k, "POST", "open").0, 404, "no template, no cargo terminal");
        assert_eq!(term(&k, "POST", "input", "hana").0, 200);
    }

    #[test]
    fn a_kube_terminal_is_a_fourth_pod_and_a_school_without_one_says_so() {
        let cluster = Pretend::new(10);
        let mut k = keeper(&cluster, 10, Duration::from_secs(600));
        let kube = |k: &Keeper, method: &str, what: &str| {
            let (status, body) = k.handle(method, &format!("/api/kube/{what}"), Some("hana"), b"hana");
            (status, String::from_utf8(body).unwrap())
        };
        assert_eq!(kube(&k, "POST", "input").0, 410, "typing does not start a pod");
        let jj = term(&k, "POST", "open", "hana").1;
        let (status, own) = kube(&k, "POST", "open");
        assert_eq!(status, 200);
        assert!(own.contains("kube-"), "{own}");
        assert_eq!(kube(&k, "POST", "input").1, own, "typing goes to the kube pod");
        assert_eq!(term(&k, "POST", "input", "hana").1, jj, "and the jj terminal is still its own");
        assert_eq!(cluster.names().len(), 2);

        // An address that was never there, and a desk this school leaves
        // out, are both 404, and are told apart by what is said.
        let (status, said) = kube(&k, "GET", "nothing");
        assert_eq!(status, 404);
        assert!(!said.contains(NO_SUCH_DESK), "{said}");
        k.templates.remove("kube");
        let (status, said) = kube(&k, "POST", "open");
        assert_eq!(status, 404, "no template, no kube terminal");
        assert!(said.contains(NO_SUCH_DESK), "{said}");
        assert_eq!(term(&k, "POST", "input", "hana").0, 200, "and the rest of the school is whole");
    }

    #[test]
    fn with_no_template_for_them_there_are_no_terminals() {
        let cluster = Pretend::new(10);
        let mut k = keeper(&cluster, 10, Duration::from_secs(600));
        k.templates.remove("jj");
        assert_eq!(term(&k, "POST", "open", "hana").0, 404);
        assert_eq!(run(&k, "hana").0, 200);
    }

    #[test]
    fn many_at_once_still_one_pod_each() {
        let cluster = Pretend::new(50);
        let k = Arc::new(keeper(&cluster, 50, Duration::from_secs(600)));
        let threads: Vec<_> = (0..24)
            .map(|i| {
                let k = k.clone();
                std::thread::spawn(move || run(&k, &format!("student-{}", i % 6)))
            })
            .collect();
        for t in threads {
            assert_eq!(t.join().unwrap().0, 200);
        }
        assert_eq!(cluster.names().len(), 6);
    }
}
