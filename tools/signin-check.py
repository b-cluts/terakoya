#!/usr/bin/env python3
"""Drives a real browser through the sign-in door and checks who gets in.

Start the trial first (it says what it needs). Needs Firefox and geckodriver.

    tools/try-signin.sh
    python3 tools/signin-check.py

To check a door somewhere else, with the same two stand-in students, name it
and the shihan's key:

    DOOR=http://the-school TERAKOYA_SHIHAN_KEY=... python3 tools/signin-check.py

It signs in as two students at the stand-in sign-in service, and checks that
the site knows each for who they are, that nobody gets in unsigned, that a
student cannot pass for another by sending the door's header themselves, and
that the shihan's key still opens the shihan pages. Where the door has a
keeper behind it (on the cluster), it also checks that each student's Rust
runs in a pod of their own.
"""

import base64
import json
import os
import subprocess
import sys
import time
import urllib.error
from pathlib import Path
import urllib.request

DOOR = os.environ.get("DOOR", "http://127.0.0.1:8138").rstrip("/")
KEY = os.environ.get("TERAKOYA_SHIHAN_KEY", "a-key-for-trying-sign-in-only")
failures = 0


def call(port, method, path, body=None):
    data = json.dumps(body).encode() if body is not None else None
    request = urllib.request.Request(f"http://127.0.0.1:{port}{path}", data=data, method=method)
    request.add_header("Content-Type", "application/json")
    with urllib.request.urlopen(request, timeout=120) as response:
        return json.loads(response.read())["value"]


class Browser:
    """A browser of its own, with its own cookies. geckodriver drives one
    browser at a time, so each gets a driver to itself, on its own port."""

    def __init__(self, port):
        self.port = port
        self.driver = subprocess.Popen(
            ["geckodriver", "--port", str(port)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        for _ in range(50):
            try:
                call(port, "GET", "/status")
                break
            except OSError:
                time.sleep(0.2)
        self.session = call(port, "POST", "/session", {
            "capabilities": {"alwaysMatch": {"moz:firefoxOptions": {"args": ["-headless"]}}}
        })["sessionId"]
        call(port, "POST", f"/session/{self.session}/timeouts", {"script": 30000})

    def go(self, path):
        call(self.port, "POST", f"/session/{self.session}/url", {"url": DOOR + path})

    def url(self):
        return call(self.port, "GET", f"/session/{self.session}/url")

    def js(self, script, *args):
        return call(self.port, "POST", f"/session/{self.session}/execute/sync", {"script": script, "args": list(args)})

    def js_async(self, script, *args):
        return call(self.port, "POST", f"/session/{self.session}/execute/async", {"script": script, "args": list(args)})

    def close(self):
        try:
            call(self.port, "DELETE", f"/session/{self.session}")
        finally:
            self.driver.terminate()

    def sign_in(self, email):
        """Opens the door, and fills in the stand-in's form when sent there."""
        self.go("/")
        sent_to = self.url()
        self.js("""
            document.querySelector('input[name=login]').value = arguments[0];
            document.querySelector('input[name=password]').value = 'password';
            document.querySelector('form').submit();
        """, email)
        for _ in range(100):
            try:
                # The stand-in may live under /dex at the door's own address.
                back = self.url().startswith(DOOR) and "/dex/" not in self.url()
                if back and self.js("return document.readyState") == "complete":
                    break
            except urllib.error.HTTPError:
                pass  # asked while one page was giving way to the next
            time.sleep(0.1)
        return sent_to

    def cookie(self):
        """The browser's cookies for the door, as a request header."""
        jar = call(self.port, "GET", f"/session/{self.session}/cookie")
        return {"Cookie": "; ".join(f"{c['name']}={c['value']}" for c in jar)}

    def fetch(self, path, headers=None, body=None):
        """A request from inside the page, so it carries the browser's cookie."""
        return self.js_async("""
            const [path, headers, body, done] = arguments;
            fetch(path, {method: body ? 'POST' : 'GET', headers, body, redirect: 'manual'})
              .then(async (r) => done({status: r.status, type: r.type, text: r.type === 'basic' ? await r.text() : ''}))
              .catch((e) => done({status: 0, type: 'error', text: String(e)}));
        """, path, headers or {}, body)


def check(what, got, want):
    global failures
    ok = want(got) if callable(want) else got == want
    if not ok:
        failures += 1
    print(f"{'ok  ' if ok else 'FAIL'} {what}" + ("" if ok else f"\n       got: {got!r}"))


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None


def outside(path, headers=None):
    """A request from no browser at all: (status, where it was sent, body)."""
    opener = urllib.request.build_opener(NoRedirect)
    try:
        with opener.open(urllib.request.Request(DOOR + path, headers=headers or {}), timeout=10) as response:
            return response.status, "", response.read().decode()
    except urllib.error.HTTPError as err:
        return err.code, err.headers.get("Location", ""), ""


def basic(key):
    return {"Authorization": "Basic " + base64.b64encode(f"shihan:{key}".encode()).decode()}


WHERE_AM_I = """
fn main() {
    let name = std::fs::read_to_string("/etc/hostname").unwrap_or_default();
    println!("{}", name.trim());
    // Something left behind, for the next program to find or not.
    let mine = std::path::Path::new("/work/left-behind-MARK");
    println!("{}", if mine.exists() { "found" } else { "new" });
    std::fs::write(mine, "x").unwrap();
}
"""


def rust(b, code):
    """Runs a Rust program as the student signed in to this browser."""
    got = b.fetch("/api/run", {"Content-Type": "application/json"}, json.dumps({"lang": "rust", "code": code}))
    return json.loads(got["text"]) if got["status"] == 200 else got


def pods(hana, taro):
    """Where the door has a keeper behind it: each student's Rust runs in a
    pod of their own."""
    # A mark of this run's own: their pods may be there from an earlier one.
    where = WHERE_AM_I.replace("MARK", str(int(time.time())))
    first = rust(hana, where)
    if first.get("status") == 404:
        print("skip the students' pods: this door has no runner behind it")
        return
    check("hana's program runs", first.get("ok"), True)
    hers = first.get("stdout", "").split()
    check("in a pod that is a student's, with nothing left there by this run", hers, lambda h: h[1:] == ["new"] and h[0].startswith("rust-"))
    his = rust(taro, where).get("stdout", "").split()
    check("taro's runs in a different pod", his, lambda h: len(h) == 2 and h[0].startswith("rust-") and h[0] != hers[0])
    check("where he finds nothing of hers", his[1:], ["new"])
    again = rust(hana, where).get("stdout", "").split()
    check("hana's next program is in her own pod again", again, [hers[0], "found"])
    liar = hana.fetch("/api/run", {"Content-Type": "application/json", "X-Terakoya-Student": "taro",
                                   "X-Forwarded-User": "taro"},
                      json.dumps({"lang": "rust", "code": where}))
    told = json.loads(liar["text"]).get("stdout", "").split() if liar["status"] == 200 else [liar]
    check("and she cannot get into taro's by naming him", told[:1], [hers[0]])


WAIT = """
const [what, done] = arguments;
const began = Date.now();
const look = () => {
  const term = document.querySelector('tera-term');
  let got = null;
  try { got = new Function('term', 'return ' + what)(term); } catch (e) {}
  if (got || Date.now() - began > 25000) return done(got);
  setTimeout(look, 150);
};
look();
"""


def terminal(b):
    """The jj page: a real terminal, in a pod of the student's own."""
    b.go("/changes/standing.html")
    b.js_async(WAIT, "term.querySelector('.open')")
    b.js("document.querySelector('tera-term .open').click()")
    opened = b.js_async(WAIT, "term.running || !term.querySelector('.word').hidden && term.querySelector('.open').disabled === false && term.querySelector('.word').textContent")
    if opened is not True:
        check("with no pods behind the door, the terminal says why it stays shut", opened, lambda t: "signed in" in str(t))
        return
    check("the terminal opens on the desk set out for the page",
          b.js_async(WAIT, "term.changes.length === 3 && term.changes.map(c => c.description)"),
          ["", "the first two lines", ""])
    check("you are standing in the top change, which is empty",
          b.js("const c = document.querySelector('tera-term').changes[0]; return [c.here, c.empty]"), [True, True])
    check("the shell's prompt is on the screen", b.js_async(WAIT, "/desk \\$/.test(term.screenText) && true"), True)
    b.js("document.querySelector('tera-term').send(\"printf 'the sound of water\\n' >> poem.txt\\r\")")
    check("a line added to the file meets the first goal only",
          b.js_async(WAIT, "term.met[0] && term.met"), [True, False, False])
    b.js("document.querySelector('tera-term').send('jj st\\r')")
    check("jj st shows the file, on the real screen",
          b.js_async(WAIT, "/M poem.txt/.test(term.screenText) && true"), True)
    check("and jj having seen it meets the second", b.js_async(WAIT, "term.met[1] && term.met"), [True, True, False])
    b.js("document.querySelector('tera-term').send('jj describe -m \"the last line\"\\r')")
    check("describing the change meets the third", b.js_async(WAIT, "term.met[2] && term.met"), [True, True, True])
    check("the picture follows: the change you stand in has its name and is no longer empty",
          b.js_async(WAIT, "term.changes[0].description && [term.changes[0].description, term.changes[0].empty]"),
          ["the last line", False])
    check("the picture is drawn", b.js("return document.querySelectorAll('tera-term .graph li').length"), 3)
    check("with each row level with its mark",
          b.js("return [...document.querySelectorAll('tera-term .graph li')].map((l) => l.offsetTop)"), [0, 48, 96])
    check("the page is filled in the copybook",
          b.js_async("const done = arguments[0]; const t = Date.now(); const look = () => { const l = document.querySelector('.leaf'); if (l && l.classList.contains('filled') || Date.now() - t > 5000) return done(!!l && l.classList.contains('filled')); setTimeout(look, 100); }; look();"), True)
    # An editor, through the page: jj describe opens nano; write a line and leave.
    b.js("document.querySelector('tera-term').send('jj describe\\r')")
    check("jj describe with no -m opens nano in the window", b.js_async(WAIT, "/GNU nano/.test(term.screenText) && true"), True)
    b.js("document.querySelector('tera-term').send('\\u000b\\u000bsaid in the editor\\r\\u000f\\r\\u0018')")
    check("and what is written there becomes the description",
          b.js_async(WAIT, "term.changes[0].description === 'said in the editor'"), True)
    b.js("document.querySelector('tera-term .open').click()")
    check("beginning afresh sets the desk out as it was",
          b.js_async(WAIT, "term.running && term.changes.length === 3 && term.changes[0].empty && term.changes[0].description === ''"), True)


def walks(b):
    """Every terminal page's task, done at the real terminal in the pod: the walk
    each desk gives (tools/check-terms.py checks the same walks against the
    jj on this machine)."""
    desks = sorted((Path(__file__).resolve().parent.parent / "assets/terms").glob("*.json"))
    for desk in desks:
        spec = json.loads(desk.read_text())
        # A desk belongs to the jj page of its own name unless it says otherwise.
        page = f"/{spec.get('page', 'changes/' + desk.stem)}.html"
        b.go(page)
        b.js_async(WAIT, "term.querySelector('.open')")
        b.js("document.querySelector('tera-term .open').click()")
        if b.js_async(WAIT, "term.running && /\\$ $/.test(term.screenText)") is not True:
            check(f"{desk.stem}: the terminal opens", False, True)
            continue
        for step in spec["walk"]:
            b.js("document.querySelector('tera-term').send(arguments[0])", step + "\r")
            # The pager, if the answer was long: leave it.
            time.sleep(0.6)
            b.js("document.querySelector('tera-term').send('q\\u0008')")
            time.sleep(0.4)
        met = b.js_async(WAIT, "term.met.every(Boolean) && term.met")
        check(f"{desk.stem}: the walk meets every goal, in the pod", met or b.js("return document.querySelector('tera-term').met"),
              [True] * len(spec["goals"]))
        if "keys" not in spec:
            continue
        # The page's own way, key by key, where it is not a row of commands.
        b.go(page)
        b.js_async(WAIT, "term.querySelector('.open')")
        b.js("document.querySelector('tera-term .open').click()")
        b.js_async(WAIT, "term.running && /\\$ $/.test(term.screenText)")
        for key in spec["keys"]:
            b.js("document.querySelector('tera-term').send(arguments[0])", key)
            time.sleep(1.5 if len(key) > 1 or key == "c" else 0.6)
        met = b.js_async(WAIT, "term.met.every(Boolean) && term.met")
        check(f"{desk.stem}: done the page's way, key by key, it meets every goal too",
              met or b.js("return document.querySelector('tera-term').met"), [True] * len(spec["goals"]))


def whoami(b, headers=None):
    got = b.fetch("/api/copybook/whoami", headers)
    return json.loads(got["text"]) if got["status"] == 200 else got


def main():
    sent = lambda got: got[0] == 302 and "/dex/auth" in got[1]
    check("unsigned: a page sends you to sign in", outside("/"), sent)
    check("unsigned: so does the ledger", outside("/api/copybook/whoami"), sent)
    check("unsigned: naming yourself in the door's header gets you nowhere",
          outside("/api/copybook/whoami", {"X-Forwarded-User": "hana", "X-Forwarded-Preferred-Username": "hana"}), sent)
    check("unsigned: the shihan's key alone does not pass the door", outside("/shihan/", basic(KEY)), sent)

    hana = taro = None
    try:
        hana = Browser(4444)
        check("hana is sent to the stand-in to sign in", hana.sign_in("hana@example.org"), lambda u: "/dex/" in u)
        check("and comes back to the school", hana.js("return document.title"), lambda t: "terakoya" in t.lower())
        me = whoami(hana)
        print(f"     the site sees hana as: {me}")
        check("the site takes her name from the door", (me.get("fixed"), me.get("name")), (True, "hana@example.org"))
        check("the pages work through the door (Pyodide is handed out)",
              hana.js_async("""
                  const done = arguments[0];
                  fetch('/assets/vendor/pyodide/pyodide.asm.wasm').then(async (r) =>
                    done([r.status, r.headers.get('content-type'), (await r.arrayBuffer()).byteLength > 1000000]));
              """), [200, "application/wasm", True])

        said = hana.fetch("/api/copybook/events", {"Content-Type": "application/json"},
                          json.dumps({"name": "Someone Else", "events": [{"kind": "page_filled", "page": "beads/the-bit"}]}))
        check("a filled page is written to the ledger", said["status"], 200)
        liar = whoami(hana, {"X-Forwarded-User": "taro", "X-Forwarded-Preferred-Username": "taro"})
        check("signed in, she cannot pass for taro by sending the header herself", liar.get("name"), "hana@example.org")
        hana.go("/copybook.html")
        check("her copybook's cover carries her name, and no box to change it",
              hana.js_async("""
                  const done = arguments[0];
                  const look = () => {
                    const name = document.querySelector('.cover-name');
                    if (!name || !name.textContent) return setTimeout(look, 100);
                    done([name.textContent, document.querySelector('.cover-form').hidden]);
                  };
                  look();
              """), ["hana@example.org", True])

        taro = Browser(4445)
        taro.sign_in("taro@example.org")
        check("taro, in another browser, is taro", whoami(taro).get("name"), "taro@example.org")
        taro.fetch("/api/copybook/events", {"Content-Type": "application/json"},
                   json.dumps({"events": [{"kind": "page_begun", "page": "beads/the-bit"}]}))

        pods(hana, taro)
        terminal(hana)
        if hana.js("return !!document.querySelector('tera-term') && document.querySelector('tera-term').running"):
            walks(hana)
        hana.go("/")

        # Asked from outside the browser, carrying its cookie: a browser
        # would stop to ask for the key in a window of its own.
        signed = hana.cookie()
        check("signed in but with no key, the shihan pages stay shut", outside("/shihan/", signed)[0], 401)
        check("and with a wrong key", outside("/shihan/", {**signed, **basic("not-the-key-at-all")})[0], 401)
        roster = outside("/shihan/", {**signed, **basic(KEY)})
        check("with the key they open", roster[0], 200)
        if "Desks in use now" in roster[2]:
            desks = roster[2].split("Desks in use now")[1]
            check("the roster says how many desks are taken, and of how many", desks, lambda t: " of 30 taken" in t)
            check("and who is at one: both students, at a Rust desk and at a jj terminal",
                  desks, lambda t: "hana@example.org" in t and "taro@example.org" in t and "<td>Rust</td>" in t and "<td>jj terminal</td>" in t)
            one = outside("/shihan/student?id=" + desks.split("student?id=")[1].split('"')[0], {**signed, **basic(KEY)})
            check("a student's own page says they are at a desk now", one[2], lambda t: "At a desk now:" in t)
        else:
            print("skip the desks: this door has no keeper behind it")
        check("the roster has both, under the names the door gave",
              roster[2], lambda t: "hana@example.org<" in t and "taro@example.org<" in t and "Someone Else" not in t)

        hana.go("/oauth2/sign_out")
        check("signed out, she is asked to sign in again", outside("/")[0], 302)
        hana.go("/")
        check("and her browser is sent back to the stand-in", hana.url(), lambda u: "/dex/" in u)
    finally:
        for browser in (hana, taro):
            if browser:
                browser.close()

    print(f"\n{failures} failure(s)" if failures else "\nall checks passed")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
