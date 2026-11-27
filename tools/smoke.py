#!/usr/bin/env python3
"""Drives a real browser through the site and checks that the devices work.

Needs Firefox and geckodriver, and the development server already running:

    python3 tools/dev-server.py &
    python3 tools/smoke.py [http://localhost:8000]

It clicks beads, types into the letters box, and runs every code cell on the
pages that have them, in both brushes, checking what each one prints. Exit status is
zero only if every check passes.
"""

import json
import subprocess
import sys
import time
import urllib.error
import urllib.request

BASE = sys.argv[1].rstrip("/") if len(sys.argv) > 1 else "http://localhost:8000"
DRIVER = "http://127.0.0.1:4444"
failures = 0


def call(method, path, body=None):
    data = json.dumps(body).encode() if body is not None else None
    request = urllib.request.Request(DRIVER + path, data=data, method=method)
    request.add_header("Content-Type", "application/json")
    with urllib.request.urlopen(request, timeout=120) as response:
        return json.loads(response.read())["value"]


class Browser:
    def __init__(self):
        self.session = call("POST", "/session", {
            "capabilities": {"alwaysMatch": {"moz:firefoxOptions": {"args": ["-headless"]}}}
        })["sessionId"]

    def go(self, path):
        call("POST", f"/session/{self.session}/url", {"url": BASE + path})

    def js(self, script, *args):
        return call("POST", f"/session/{self.session}/execute/sync", {"script": script, "args": list(args)})

    def js_async(self, script, *args):
        call("POST", f"/session/{self.session}/timeouts", {"script": 90000})
        return call("POST", f"/session/{self.session}/execute/async", {"script": script, "args": list(args)})

    def close(self):
        call("DELETE", f"/session/{self.session}")


def check(what, got, want):
    global failures
    ok = want(got) if callable(want) else got == want
    if not ok:
        failures += 1
    print(f"{'ok  ' if ok else 'FAIL'} {what}" + ("" if ok else f"\n       got: {got!r}"))


# Runs cell number `index` on the page and resolves with what it showed.
RUN_CELL = """
const [index, done] = arguments;
const cell = document.querySelectorAll('.tera-cell')[index];
const run = cell.querySelector('button.run');
run.click();
const timer = setInterval(() => {
  if (run.disabled) return;
  clearInterval(timer);
  done({
    out: cell.querySelector('.out').textContent,
    status: cell.querySelector('.status').textContent,
    failed: cell.classList.contains('failed'),
  });
}, 100);
"""

SET_CELL = """
const [index, code] = arguments;
const editor = document.querySelectorAll('.tera-cell')[index].querySelector('.editor');
editor.value = code;
editor.dispatchEvent(new Event('input'));
"""


def beads(b):
    b.go("/beads/the-bit.html")
    state = b.js("""
        const s = document.querySelectorAll('tera-soroban')[1];
        const rod = s.querySelector('.rod');
        const before = [s.pattern, rod.getAttribute('aria-pressed'), s.classList.contains('met')];
        rod.click();
        return [before, [s.pattern, rod.getAttribute('aria-pressed'), s.classList.contains('met'),
                         s.querySelector('.note').textContent]];
    """)
    check("a bead starts down and is not yet met", state[0], ["0", "false", False])
    check("clicking it raises it and meets the goal", state[1], ["1", "true", True, "That is it."])

    b.go("/beads/letters.html")
    state = b.js("""
        const s = document.querySelector('tera-soroban');
        const read = () => [s.pattern, s.value, [...s.querySelectorAll('.hex')].map(n => n.textContent).join(''),
                            s.querySelector('.char').textContent];
        const before = read();
        s.querySelectorAll('.rod')[6].click();   // the bead worth 2
        return [before, read()];
    """)
    check("0x41 reads as 65 and A", state[0], ["01000001", 65, "41", "as a character: A"])
    check("raising the 2 bead gives 0x43, 67, C", state[1], ["01000011", 67, "43", "as a character: C"])

    rows = b.js("""
        const box = document.querySelector('tera-letters');
        const input = box.querySelector('input');
        input.value = 'A寺';
        input.dispatchEvent(new Event('input'));
        return [...box.querySelectorAll('tbody tr')].map(r => [...r.cells].map(c => c.textContent));
    """)
    check("the letters box shows A as one byte", rows[0], ["A", "65", "41", "01000001"])
    check("and a kanji as three", rows[1][2], "E5 AF BA")


def cells(b, brush, expected):
    for page, wants in expected.items():
        b.go(f"/{page}.{brush}.html")
        count = b.js("return document.querySelectorAll('.tera-cell').length")
        check(f"{brush} {page}: has {len(wants)} cells", count, len(wants))
        for index, want in enumerate(wants):
            if want is None:
                continue
            result = b.js_async(RUN_CELL, index)
            shown = result["out"] if not result["failed"] else "!" + result["out"]
            check(f"{brush} {page}: cell {index + 1}", shown, want)


def has(*parts):
    """An error is expected, and its text must contain each part."""
    return lambda got: got.startswith("!") and all(part in got for part in parts)


PYTHON = {
    "names/naming": ["12\n", "12\n", None, "12\n13\n", "13\n", "Hana\nname\n", None, "5\n"],
    "names/kinds": [
        "<class 'int'>\n<class 'str'>\n<class 'bool'>\n", "<class 'int'>\n<class 'str'>\n", "14\n77\n",
        "65\nA\n", None, "True\nFalse\nTrue\n", "14\n77\n", None, "hahaha\n",
    ],
    "names/collide": [
        has("TypeError: can only concatenate str", 'File "your page", line 2'), "13\n", "121\n",
        has("TypeError", "line 3"), has("NameError: name 'agee' is not defined"),
        has("SyntaxError: unterminated string literal"), None,
    ],
}

RUST = {
    "names/naming": ["12\n", "12\n", None, "12\n13\n", "13\n", "Hana\nname\n", None, "5\n"],
    "names/kinds": ["12 Hana true\n", "65\nA\n", "65\n55\n", None, "true\nfalse\ntrue\n", None, "A\n"],
    "names/collide": [
        has("error[E0308]: mismatched types", "main.rs:2:20"), "12\n", "12\n", has("E0308", "main.rs:3"),
        has("E0384", "help: consider making this binding mutable"),
        has("literal out of range for `u8`", "0..=255"), has("E0425", "agee"), "4 beads\n",
    ],
}

COUNT_0_4 = "0\n1\n2\n3\n4\n"
STROKE = "stroke\n0\nstroke\n1\nstroke\n2\ndone\n"
BEADS = "1\n2\n4\n8\n16\n32\n64\n128\n"
ODD_EVEN = "1 odd\n2 even\n3 odd\n4 even\n5 odd\n6 even\n7 odd\n8 even\n"


def binary(got):
    return got.startswith("0 0000\n1 0001\n2 0010\n") and got.endswith("15 1111\n")


def silent(got):
    return got.strip() == ""


PYTHON.update({
    "strokes/in-order": [
        "360\n", has("NameError: name 'price' is not defined", "line 1"), "150 360\n", "total: 360\n", None,
        has("NameError", "change"),
    ],
    "strokes/again": [
        COUNT_0_4, STROKE, "1\n2\n3\n4\n5\n", "55\n", BEADS, None, "1024\n",
        has("Stopped after", "Only the first 1000 lines are shown"), None, binary,
    ],
    "strokes/sometimes": [
        "too big for one byte\nchecked\n", "too big for one byte\n", ODD_EVEN, None, "good afternoon\n",
        "J is a capital letter\n", has("SyntaxError", "=="), "good\n", None,
    ],
    "strokes/named": [
        "8\n42\n", silent, "8\nNone\n", "12\n20\n", None, "T\nE\nR\nA\n!\n",
        has("8\n", "NameError: name 'result' is not defined"), None, None,
    ],
})

RUST.update({
    "strokes/in-order": [
        "360\n", has("E0425", "`price`", "`count`"), "150 360\n", "total: 360\n", None, has("E0425"),
    ],
    "strokes/again": [
        COUNT_0_4, STROKE, "1\n2\n3\n4\n5\n", "55\n", BEADS, None, "1024\n", has("Stopped"), None, binary,
    ],
    "strokes/sometimes": [
        "too big for one byte\nchecked\n", "too big for one byte\n", ODD_EVEN, None, "good afternoon\n",
        "J is a capital letter\n", has("E0308", "=="), "good\n", None,
    ],
    "strokes/named": [
        "8\n42\n", silent, has("E0308", "expected `i32`, found `()`"), "12\n20\n", None,
        "T\nE\nR\nA\n!\n", has("E0425", "result"), "8\n", None, None,
    ],
})

OUTER = "outer begins\ninner begins\ninner ends\nouter ends\n"
COUNTDOWN = "3\n2\n1\ndone\n"

PYTHON.update({
    "shelves/stack": ["8\n", OUTER + "back in the program\n", COUNTDOWN, has("RecursionError"), COUNTDOWN],
    "shelves/heap": ["[70, 85, 90]\n3\n70\n", "[1, 4, 9, 16, 25]\n", None, None, None],
    "shelves/two-names": [
        "5\n", "[1, 2, 3, 4]\n", "True True\nTrue False\n", "[1, 2, 3]\n[1, 2, 3, 4]\n", "[70, 85, 100]\n",
        "[70, 85, 100]\n[70, 85, 100]\n", "[1, 2]\n", "[1, 2, 3]\n",
    ],
})

RUST.update({
    "shelves/stack": ["8\n", OUTER + "back in main\n", COUNTDOWN, has("overflowed its stack"), COUNTDOWN],
    "shelves/heap": [
        "[70, 85, 90]\n3\n70\n", "Hana\n4\n", "[1, 4, 9, 16, 25]\n", None, None,
        has("panicked", "the len is 3 but the index is 3"),
    ],
    "shelves/one-owner": [
        "5\n", has("E0382", "value moved here", "value borrowed here after move"), "Hana\nHanako\n",
        has("E0382", "main.rs:8"), "Hana!\nHana\n", has("E0382"), "65 65\n", has("E0382"), "[1, 2, 3]\n",
    ],
    "shelves/lending": [
        "Hana!\nHana\n", has("E0596", "&mut Vec<i32>"), "[70, 85, 100]\n", has("E0502"), "Hana!\nterakoya!\n",
        None, "Hana Hana\n", has("E0499", "more than once at a time"),
    ],
})

PYTHON["shelves/recursion"] = ["6\n5050\n", None, "1101\n", "8\n", None]
RUST["shelves/recursion"] = ["6\n5050\n", None, "1101\n", "8\n", None]

# Each walk-through on these pages, and the number of steps it should have.
TRACES = {
    "/shelves/stack.python.html": [6, 9],
    "/shelves/stack.rust.html": [7, 9],
    "/shelves/recursion.python.html": [9, 7],
    "/shelves/recursion.rust.html": [9, 7],
    "/shelves/heap.python.html": [6],
    "/shelves/heap.rust.html": [5],
    "/shelves/two-names.python.html": [5, 4],
    "/shelves/one-owner.rust.html": [5],
    "/shelves/lending.rust.html": [5],
}

WALK = """
const done = arguments[0];
const wait = setInterval(() => {
  const all = [...document.querySelectorAll('tera-trace')];
  if (!all.every(t => t.querySelector('.forward') || t.textContent.includes('could not'))) return;
  clearInterval(wait);
  done(all.map(t => {
    const forward = t.querySelector('.forward');
    if (!forward) return -1;
    let clicks = 0;
    while (!forward.disabled && clicks < 100) { forward.click(); clicks += 1; }
    const shelves = t.querySelectorAll('.frame').length;
    t.querySelector('.restart').click();
    return t.step === 0 && shelves >= 0 ? clicks + 1 : -2;
  }));
}, 100);
"""


def traces(b):
    for page, want in TRACES.items():
        b.go(page)
        check(f"{page}: every walk-through steps to its end", b.js_async(WALK), want)


def rust_runner():
    request = urllib.request.Request(BASE + "/api/run", data=b"{}", method="POST")
    try:
        urllib.request.urlopen(request, timeout=10)
    except urllib.error.HTTPError as err:
        return err.code == 400  # the runner answers a bad request; a plain file server does not
    except OSError:
        return False
    return True


def python_extras(b):
    b.go("/names/naming.python.html")
    b.js(SET_CELL, 0, "while True:\n    pass\n")
    result = b.js_async(RUN_CELL, 0)
    check("python: an endless program is stopped", result["out"], lambda out: "Stopped after" in out)
    b.js(SET_CELL, 0, "print('still here')\n")
    result = b.js_async(RUN_CELL, 0)
    check("python: and the next run works", result["out"], "still here\n")
    b.js(SET_CELL, 1, "x = 1\n")
    result = b.js_async(RUN_CELL, 1)
    check("python: a silent program says so", result["status"], "It ran, and printed nothing.")



def rust_extras(b):
    b.go("/names/naming.rust.html")
    b.js(SET_CELL, 0, "fn main() {\n    loop {}\n}\n")
    result = b.js_async(RUN_CELL, 0)
    check("rust: an endless program is stopped", result["out"], lambda out: "Stopped" in out)



def pager(b):
    b.go("/names/naming.rust.html")
    b.go("/beads/letters.html")
    shown = b.js("""
        return [...document.querySelectorAll('nav.pager a.next')]
            .filter(a => getComputedStyle(a).display !== 'none').map(a => a.getAttribute('href'));
    """)
    check("after visiting a Rust page, the pager leads to Rust", shown, ["../names/naming.rust.html"])


def main():
    driver = subprocess.Popen(["geckodriver", "--port", "4444"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        for _ in range(50):
            try:
                call("GET", "/status")
                break
            except OSError:
                time.sleep(0.2)
        browser = Browser()
        try:
            beads(browser)
            cells(browser, "python", PYTHON)
            python_extras(browser)
            if rust_runner():
                cells(browser, "rust", RUST)
                rust_extras(browser)
            else:
                print("skip the Rust cells: this server has no /api/run (use tools/dev-server.py)")
            traces(browser)
            pager(browser)
        finally:
            browser.close()
    finally:
        driver.terminate()
    print(f"\n{failures} failure(s)" if failures else "\nall checks passed")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
