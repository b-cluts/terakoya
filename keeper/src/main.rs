//! The terakoya's keeper: it gives each student a runner pod of their own.
//!
//! The site sends it every Rust program a student runs, with a header saying
//! which student (the site knows, from the sign-in door). The keeper:
//!
//! 1. starts a pod for that student if they have none, from a template;
//! 2. passes the program to the runner in that pod and hands back its answer;
//! 3. deletes the pod once the student has been idle for a while.
//!
//! One student's programs never run in another student's pod.
//!
//! ```text
//! POST /api/run    header X-Terakoya-Student: <who>, body as the runner takes it
//! GET  /healthz    says "ok"
//! ```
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
//! TERAKOYA_KEEPER_POD_FILE   the pod template, as JSON          (student-pod.json)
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
const WORKERS: usize = 24;
/// How long a new pod may take to answer before the student is told to try again.
const POD_START: Duration = Duration::from_secs(60);
/// The runner's own limits are 30 s to compile and 5 s to run.
const RUN_PATIENCE: Duration = Duration::from_secs(60);
const LABEL: &str = "terakoya/student";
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
    /// Every student pod there is: `(name, student, being deleted)`.
    fn list(&self) -> Result<Vec<(String, String, bool)>, Trouble>;
    /// Sends a program to the runner at `address`.
    fn run(&self, address: &str, body: &[u8]) -> Result<(u16, Vec<u8>), String>;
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

    fn list(&self) -> Result<Vec<(String, String, bool)>, Trouble> {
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
                        Some((meta["name"].as_str()?.to_string(), meta["annotations"][WHO].as_str()?.to_string(), over))
                    })
                    .collect()
            })
            .unwrap_or_default())
    }

    fn run(&self, address: &str, body: &[u8]) -> Result<(u16, Vec<u8>), String> {
        http(address, "POST", "/api/run", body, RUN_PATIENCE)
    }
}

/// A student's place: their pod, if it has been started.
struct Place {
    /// Held for the whole of a run, so a student's programs go one at a time
    /// and the pod is never taken from under one.
    pod: Mutex<Option<Pod>>,
    /// Requests now waiting on or using this place.
    busy: AtomicUsize,
    last_used: Mutex<Instant>,
}

#[derive(Clone)]
struct Pod {
    name: String,
    /// Known once the pod has answered.
    address: Option<String>,
}

struct Keeper {
    cluster: Box<dyn Cluster>,
    template: Value,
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

fn answer(status: u16, error: &str) -> (u16, Vec<u8>) {
    (status, json!({ "error": error }).to_string().into_bytes())
}

impl Keeper {
    /// The template, made out to one student.
    fn pod_for(&self, student: &str) -> (String, Value) {
        let name = format!("student-{}-{:x}-{:x}", tag(student), self.born, self.next.fetch_add(1, Ordering::Relaxed));
        let mut pod = self.template.clone();
        pod["metadata"]["name"] = json!(name);
        pod["metadata"]["labels"][LABEL] = json!(tag(student));
        pod["metadata"]["annotations"][WHO] = json!(student);
        if let Some(meta) = pod["metadata"].as_object_mut() {
            meta.remove("namespace"); // the keeper's own setting says where
        }
        (name, pod)
    }

    /// Takes over the pods an earlier keeper left. Two for one student
    /// cannot both be kept; the extra is deleted.
    fn adopt(&self) -> Result<usize, Trouble> {
        let mut places = self.places.lock().unwrap();
        let mut kept = 0;
        for (name, student, over) in self.cluster.list()? {
            if over || places.contains_key(&student) {
                let _ = self.cluster.delete(&name);
                continue;
            }
            places.insert(
                student,
                Arc::new(Place {
                    pod: Mutex::new(Some(Pod { name, address: None })),
                    busy: AtomicUsize::new(0),
                    last_used: Mutex::new(Instant::now()),
                }),
            );
            kept += 1;
        }
        Ok(kept)
    }

    /// The student's place, made if they have none and there is room.
    fn place(&self, student: &str) -> Option<Arc<Place>> {
        let mut places = self.places.lock().unwrap();
        if let Some(place) = places.get(student) {
            place.busy.fetch_add(1, Ordering::SeqCst);
            return Some(place.clone());
        }
        if places.len() >= self.max_pods {
            return None;
        }
        let place = Arc::new(Place {
            pod: Mutex::new(None),
            busy: AtomicUsize::new(1),
            last_used: Mutex::new(Instant::now()),
        });
        places.insert(student.to_string(), place.clone());
        Some(place)
    }

    /// Makes sure the student's pod is there and answering; its address.
    fn ready(&self, student: &str, pod: &mut Option<Pod>) -> Result<String, Trouble> {
        if let Some(Pod { address: Some(address), .. }) = pod {
            return Ok(address.clone());
        }
        if pod.is_none() {
            let (name, made) = self.pod_for(student);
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
    fn discard(&self, pod: &mut Option<Pod>) {
        if let Some(lost) = pod.take() {
            println!("letting go of {}", lost.name);
            if let Err(e) = self.cluster.delete(&lost.name) {
                eprintln!("terakoya-keeper: {e:?}");
            }
        }
    }

    fn run(&self, student: &str, body: &[u8]) -> (u16, Vec<u8>) {
        let Some(place) = self.place(student) else {
            return answer(503, "every desk is taken just now");
        };
        let outcome = {
            let mut pod = place.pod.lock().unwrap();
            let mut last = answer(503, "your desk could not be made ready");
            // Twice: a pod that has gone away since last time is replaced once.
            for _ in 0..2 {
                match self.ready(student, &mut pod) {
                    Ok(address) => match self.cluster.run(&address, body) {
                        Ok(found) => {
                            last = found;
                            break;
                        }
                        Err(e) => {
                            eprintln!("terakoya-keeper: the runner for {student}: {e}");
                            self.discard(&mut pod);
                        }
                    },
                    Err(Trouble::Full) => {
                        last = answer(503, "every desk is taken just now");
                        break;
                    }
                    Err(Trouble::Gone) => {}
                    Err(Trouble::Other(e)) => {
                        eprintln!("terakoya-keeper: {e}");
                        self.discard(&mut pod);
                        break;
                    }
                }
            }
            *place.last_used.lock().unwrap() = Instant::now();
            last
        };
        place.busy.fetch_sub(1, Ordering::SeqCst);
        // A place with no pod holds a desk for nobody: give it back.
        self.places.lock().unwrap().retain(|_, p| {
            p.busy.load(Ordering::SeqCst) > 0 || p.pod.try_lock().map(|pod| pod.is_some()).unwrap_or(true)
        });
        outcome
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
            idle.into_iter().filter_map(|student| places.remove(&student).map(|p| (student, p))).collect()
        };
        for (student, place) in &taken {
            if let Some(pod) = place.pod.lock().unwrap().take() {
                println!("{student} has been idle: taking {}", pod.name);
                if let Err(e) = self.cluster.delete(&pod.name) {
                    eprintln!("terakoya-keeper: {e:?}");
                }
            }
        }
        taken.len()
    }

    fn handle(&self, method: &str, path: &str, student: Option<&str>, body: &[u8]) -> (u16, Vec<u8>) {
        match (method, path) {
            ("GET", "/healthz") => (200, b"\"ok\"".to_vec()),
            ("POST", "/api/run") => {
                let ok = |s: &&str| !s.is_empty() && s.len() <= 100 && !s.chars().any(|c| c.is_control());
                match student.map(str::trim).filter(ok) {
                    Some(student) => self.run(student, body),
                    None => answer(401, "nobody said whose program this is"),
                }
            }
            _ => answer(404, "no such endpoint"),
        }
    }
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
    let file = env("TERAKOYA_KEEPER_POD_FILE").unwrap_or_else(|| "student-pod.json".into());
    let template: Value = std::fs::read_to_string(&file)
        .map_err(|e| e.to_string())
        .and_then(|text| serde_json::from_str(&text).map_err(|e| e.to_string()))
        .unwrap_or_else(|e| fail(format!("{file}: {e}")));
    if template["kind"] != "Pod" {
        fail(format!("{file}: not a Pod"));
    }
    let listen = env("TERAKOYA_KEEPER_LISTEN").unwrap_or_else(|| "127.0.0.1:8002".into());
    let keeper = Arc::new(Keeper {
        cluster: Box::new(Kube {
            api: env("TERAKOYA_KEEPER_API").unwrap_or_else(|| "127.0.0.1:8003".into()),
            namespace: env("TERAKOYA_KEEPER_NAMESPACE").unwrap_or_else(|| "terakoya-students".into()),
            port: number("TERAKOYA_KEEPER_PORT", 8001),
        }),
        template,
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
                        let path = request.url().split('?').next().unwrap_or("").to_string();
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
    /// connect to. A run is answered with the name of the pod it reached.
    struct Pretend {
        listener: TcpListener,
        pods: Mutex<Vec<(String, String, bool)>>,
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
            self.pods.lock().unwrap().iter().map(|p| p.0.clone()).collect()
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
            assert!(pods.iter().all(|p| p.0 != name), "a pod name used twice");
            self.log.lock().unwrap().push(format!("create {name}"));
            pods.push((name, pod["metadata"]["annotations"][WHO].as_str().unwrap().to_string(), false));
            Ok(())
        }
        fn address(&self, name: &str) -> Result<Option<String>, Trouble> {
            if self.pods.lock().unwrap().iter().any(|p| p.0 == name) {
                // The pod's name rides along as a path the pretend run reads.
                Ok(Some(self.listener.local_addr().unwrap().to_string()))
            } else {
                Err(Trouble::Gone)
            }
        }
        fn delete(&self, name: &str) -> Result<(), Trouble> {
            self.log.lock().unwrap().push(format!("delete {name}"));
            self.pods.lock().unwrap().retain(|p| p.0 != name);
            Ok(())
        }
        fn list(&self) -> Result<Vec<(String, String, bool)>, Trouble> {
            Ok(self.pods.lock().unwrap().clone())
        }
        fn run(&self, _address: &str, body: &[u8]) -> Result<(u16, Vec<u8>), String> {
            // Which pod was meant: the one belonging to the student in the body.
            let student = String::from_utf8_lossy(body).to_string();
            let pods = self.pods.lock().unwrap();
            let pod = pods.iter().find(|p| p.1 == student).ok_or("no pod for them")?;
            if self.broken.lock().unwrap().contains(&pod.0) {
                return Err("connection refused".into());
            }
            Ok((200, format!("ran in {}", pod.0).into_bytes()))
        }
    }

    fn keeper(cluster: &Arc<Pretend>, max_pods: usize, idle: Duration) -> Keeper {
        Keeper {
            cluster: Box::new(cluster.clone()),
            template: json!({"kind": "Pod", "metadata": {"namespace": "elsewhere", "labels": {"app": "student"}}, "spec": {}}),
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
        let (name, pod) = k.pod_for("hana@example.org");
        assert!(name.starts_with("student-") && name.len() < 60);
        assert!(name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'), "{name}");
        assert_eq!(pod["metadata"]["annotations"][WHO], "hana@example.org");
        assert_eq!(pod["metadata"]["labels"][LABEL], tag("hana@example.org"));
        assert_eq!(pod["metadata"]["labels"]["app"], "student", "the template's own labels stay");
        assert!(pod["metadata"]["namespace"].is_null());
        assert_ne!(k.pod_for("hana@example.org").0, name, "never the same name twice");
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
        cluster.pods.lock().unwrap().push(("student-stray".into(), "hana".into(), false));
        cluster.pods.lock().unwrap().push(("student-leaving".into(), "yuki".into(), true));

        let new = keeper(&cluster, 10, Duration::from_secs(600));
        assert_eq!(new.adopt().unwrap(), 2);
        assert_eq!(cluster.names().len(), 2, "the stray and the leaving one are gone");
        assert_eq!(run(&new, "hana").1, hana, "hana still has her pod");
        assert_eq!(cluster.log().iter().filter(|l| l.starts_with("create")).count(), 2, "none made anew");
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
