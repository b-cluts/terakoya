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
import pathlib
import re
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
document.querySelectorAll('.tera-cell')[index].code = code;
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
        "8\n42\n", silent, has("E0308", "expected `i32`, found `()`"), has("E0308", "remove this semicolon"), "12\n20\n", None,
        "T\nE\nR\nA\n!\n", has("E0425", "square"), None, None,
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

# The sabi branch: Rust only.
RUST.update({
    "sabi/compiler": [
        has("E0308", "main.rs:2:22", "expected due to this"), has("E0425", "similar name exists"),
        has("E0384", "consider making this binding mutable"), has("E0425", "mrak", "nme"), has("E0425", "E0308"),
    ],
    "sabi/three-refusals": [
        has("E0382", "this parameter takes ownership", "clone"), has("E0502"), "[70, 85, 90, 100, 100]\n",
        has("E0515", "text"), "Good morning, Hana.\n", has("E0382"), has("E0502"), has("E0515", "loud"),
    ],
    "sabi/structs": [
        "Hana is in year 2\n[70, 85, 90]\n", has("E0277", "#[derive(Debug)]"), 'Student { name: "Hana", year: 2 }\n',
        "Hana has 155\n", has("E0599", "average"), has("E0596", "consider changing this to be mutable"),
    ],
    "sabi/enums": [
        "Hana writes with the Rust brush\n", "Hana came\nKen was 10 minutes late\nSora was away\n", "true\nfalse\n",
        has("E0425", "minutes_lost"), "passed\ntry again\nnot a mark\n",
    ],
    "sabi/option": [
        "Some(70)\nNone\n", has("E0369"), "the first mark is 70\n", "the last mark is 90\n", "90 0\n", "Some(90)\nNone\n",
        has("E0425", "find_long"), has("called `Option::unwrap()` on a `None` value"),
    ],
    "sabi/result": [
        "Ok(85)\nErr(ParseIntError { kind: InvalidDigit })\n", 'could not read "eighty": invalid digit found in string\n',
        'Ok(85)\nErr("\\"eighty\\" is not a number")\nErr("140 is not between 0 and 100")\n',
        'Ok(155)\nErr("\\"eighty\\" is not a number")\n', has("E0425", "average_of"), has("the mark should be a number"),
    ],
    "sabi/collections": [
        "285\n155\n130\n", '[wed hana 85]\nwed\nhana\n85\n["wed", "hana", "85"]\nhana came on wed\n', "hana: 85\nhana: 85\n",
        "Some(85)\nNone\n", "hana 3\nken 2\nsora 1\nyuki 1\n", None,
    ],
    "sabi/traits": [
        'Hana, year 2\n"an old pond" and 2 more lines\n', 'Next: the student Hana.\nNext: the poem "an old pond".\n',
        "** THE STUDENT HANA **\n", 'Hana (year 2)\nStudent { name: "Hana", year: 2 }\ntrue\n', has("E0277", "Summary"),
    ],
    # The last four pages are at a real terminal: no code boxes.
    "sabi/cargo": [], "sabi/tests": [], "sabi/two-readers": [], "sabi/kata": [],
    "sabi/iterators": [
        "42\n85\n", "[140, 170, 180, 80]\n[70, 85, 90]\n285\n", "260\n", '["DAFFODIL", "EVENING"]\n["DAFFODIL", "EVENING"]\n',
        "3\nSome(90)\nfalse\nSome(85)\n", None, "done\n",
    ],
})

# The mushitori branch: Rust only. Its boxes hold programs that are wrong
# on purpose, so what is expected here is the wrong answer each begins with.
RUST.update({
    "mushitori/two-stories": ["the average is 58\n", "the average is 58\n", "the highest is 40\n"],
    "mushitori/again": ["3 passed of 4\n", "5 passed of 8\n", "5 passed of 8\n", "0 passed of 1\n5 passed of 8\n"],
    "mushitori/read": [
        has("main.rs:3:21", "the len is 3 but the index is 3"), has("main.rs:5:38", "ParseIntError { kind: InvalidDigit }"),
        has("main.rs:3:5", "attempt to divide by zero"), has("attempt to divide by zero"),
    ],
    "mushitori/expect": [
        "2\n", "70 1 0\n85 2 0\n40 0 2\n90 1 2\n65 2 2\n75 3 2\n2\n", "2\n2\n",
        # dbg! writes to the complaints of a program that does not fail.
        lambda got: "[main.rs:4:19] total = 245" in got and "[main.rs:4:33] marks.len() as i32 = 3" in got and "81" in got,
    ],
    "mushitori/halve": ["130\n", '["hana:70", "ken: 85", "yuki:ninety", "sora:60"]\n', "130\n"],
    "mushitori/one-thing": ["81\n75\n", "81\n75\n"],
    "mushitori/belief": [
        "0%\n", "0\n3\n75\n", "45\n", has("end byte index 3 is not a char boundary; it is inside 'ë'"),
        "false\n0.30000000000000004\n", "0%\n100%\n0%\n",
    ],
    # The last five pages are at a real terminal, or have nothing to run.
    "mushitori/backtrace": [], "mushitori/test": [], "mushitori/history": [], "mushitori/asking": [], "mushitori/kata": [],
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
    "/oku/real-stack.html": [13, 13],
    "/oku/jumps.html": [17],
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

# Each picture on these pages: how many steps it has, and how many of them
# are questions.
SCENES = {
    "/containers/walls.html": (12, 2),
    "/containers/layers.html": (11, 2),
    "/containers/names.html": (7, 2),
    "/containers/running.html": (10, 2),
    "/kubernetes/control-plane.html": (9, 2),
    "/kubernetes/loop.html": (9, 2),
    "/kubernetes/finding.html": (9, 2),
    "/kubernetes/placing.html": (9, 2),
    "/kubernetes/reach.html": (9, 2),
}

SCENE = """
const done = arguments[0];
const wait = setInterval(() => {
  const s = document.querySelector('tera-scene');
  if (!s || !s.length) return;
  clearInterval(wait);
  const got = { length: s.length, asked: 0, hinted: 0, heldBack: true, metEarly: false };
  let guard = 0;
  while ((s.at < s.length - 1 || s.asking) && guard++ < 200) {
    if (s.asking) {
      const want = s.asking, at = s.at;
      got.asked += 1;
      s.step();                               // Step must wait for the answer
      if (s.at !== at) got.heldBack = false;
      const said = s.said;
      s.choose('no-such-box');                // a wrong box is answered with a hint
      if (s.said !== said && s.asking === want) got.hinted += 1;
      if (s.met) got.metEarly = true;
      s.querySelector(`[data-id="${want}"]`).click();
      if (s.asking) got.heldBack = false;
    } else {
      s.step();
    }
  }
  got.met = s.met;
  got.leaf = document.querySelector('.leaf')?.classList.contains('filled') ?? null;
  s.again();
  got.again = s.at;
  done(got);
}, 100);
"""


def scenes(b):
    for page, (length, questions) in SCENES.items():
        b.go(page)
        b.js("localStorage.clear()")
        b.go(page)
        got = b.js_async(SCENE)
        check(f"{page}: the picture steps to its end, stopping at each question until it is answered", got,
              {"length": length, "asked": questions, "hinted": questions, "heldBack": True, "metEarly": False,
               "met": True, "leaf": True, "again": 0})


# The last page has listings and practice desks, and no cells.
PYTHON["desk/your-program"] = []
RUST["desk/your-program"] = []

# Types each line at desk number `index` on the page, then reports what is
# on its screen and which of its goals are met.
DESK = """
const [index, lines, done] = arguments;
const wait = setInterval(async () => {
  const desk = document.querySelectorAll('tera-desk')[index];
  if (!desk || !desk.querySelector('input')) return;
  clearInterval(wait);
  for (const line of lines) await desk.enter(line);
  done({ screen: desk.screen, met: desk.met });
}, 100);
"""

# Starts a program that asks a question, answers it by typing, and reports.
DESK_ASK = """
const [index, line, answer, done] = arguments;
const desk = document.querySelectorAll('tera-desk')[index];
const input = desk.querySelector('input');
const finished = desk.enter(line);
const wait = setInterval(() => {
  if (!desk.screen.includes('What is your name?')) return;
  clearInterval(wait);
  input.value = answer;
  input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
  finished.then(() => done({ screen: desk.screen, met: desk.met }));
}, 100);
"""

# Opens the desk's editor on a file, writes into it and saves.
DESK_EDIT = """
const [index, name, text, done] = arguments;
const desk = document.querySelectorAll('tera-desk')[index];
desk.enter('edit ' + name).then(() => {
  desk.draft = text;
  desk.querySelector('.save').click();
  done(true);
});
"""


def desk(b):
    def at(index, *lines):
        return b.js_async(DESK, index, list(lines))

    def shows(*parts):
        return lambda got: all(part in got["screen"] for part in parts)

    def all_met(got):
        return got["met"] and all(got["met"])

    b.go("/desk/desk.html")
    got = at(0, "echo Hana", "whoami", "hello")
    check("desk: echo, whoami, and an unknown word", got, shows("Hana\n", "student\n", "hello: command not found"))
    check("desk: first goals met", got, all_met)

    b.go("/desk/files.html")
    got = at(0, "pwd", "ls", "cat poem.txt", "cd lessons", "cat lessons/beads.txt", "cd ..",
             "mkdir copybook", "cd copybook", "touch page1.txt", "cd", "ls copybook")
    check("desk: looking and moving", got, shows(
        "/home/student\n", "lessons/\npoem.txt\n", "a frog jumps in", "student@terakoya:~/lessons$ ",
        "cat: lessons/beads.txt: No such file or directory", "page1.txt\n"))
    check("desk: files goals met", got, all_met)
    got = at(1, "cp poem.txt copybook", "mv draft.txt page1.txt", "rm rubbish.txt", "rm copybook", "ls", "ls copybook")
    check("desk: copy, rename, remove", got, shows(
        "rm: cannot remove 'copybook': Is a directory", "copybook/\npage1.txt\npoem.txt\n"))
    check("desk: tidy goals met", got, all_met)

    b.go("/desk/pipes.html")
    got = at(0, "echo an old pond > mine.txt", "echo a frog jumps in >> mine.txt", "cat mine.txt",
             "wc -l words.txt", "sort marks.txt", "sort -n marks.txt", "sort -n marks.txt | tail -n 1",
             "grep bead words.txt | wc -l")
    check("desk: redirection and pipes", got, shows(
        "an old pond\na frog jumps in\n", "9 words.txt\n", "100\n42\n70\n85\n9\n", "9\n42\n70\n85\n100\n",
        "tail -n 1\n100\n", "wc -l\n3\n"))
    check("desk: pipes goals met", got, all_met)
    got = at(0, "clear", "sort marks.txt > marks.txt", "wc -c marks.txt", "sort -n -r words.txt | head -2 | wc -w",
             "cat nothing.txt", "echo 'two  spaces' | grep -c two", "cat < poem.txt | head -n 1")
    check("desk: a file written while it is read is emptied", got, shows(
        "0 marks.txt\n", "wc -w\n2\n", "cat: nothing.txt: No such file or directory", "-c two\n1\n", "an old pond\n"))

    b.go("/desk/your-program.python.html")
    got = at(0, "python3 hello.py", "echo Hana | python3 greet.py", "echo 21 | python3 double.py",
             "python3 hello.py > out.txt", "cat out.txt", "echo 7 | python3 double.py | python3 double.py",
             "python3 missing.py", "python3 double.py < marks.txt")
    check("desk: python programs, piped", got, shows(
        "hello from a file\n", "Good morning, Hana\n", "double.py\n42\n", "out.txt\nhello from a file\n",
        "python3 double.py\n28\n", "python3: missing.py: No such file or directory", "marks.txt\n140\n"))
    got = b.js_async(DESK_ASK, 0, "python3 greet.py", "Yuki")
    check("desk: a program that asks is answered from the keyboard", got,
          shows("What is your name?\nYuki\nGood morning, Yuki\n"))
    check("desk: and its question is not printed twice", got["screen"].count("What is your name?"), 2)
    check("desk: program goals met", got, all_met)
    b.js_async(DESK_EDIT, 1, "triple.py", "number = int(input())\nprint(number * 3)")
    got = at(1, "cat triple.py", "echo 7 | python3 double.py | python3 triple.py")
    check("desk: a program written with edit runs in a pipe", got, shows("print(number * 3)\n", "triple.py\n42\n"))
    check("desk: own-program goals met", got, all_met)


LEAF = "return document.querySelector('.leaf .leaf-state').textContent"

# Runs the n-th cell among those matching `selector`, first writing `code`
# into it if code is given.
RUN_IN = """
const [selector, n, code, done] = arguments;
const cell = document.querySelectorAll(selector)[n];
if (code !== null) cell.code = code;
const run = cell.querySelector('button.run');
run.click();
const timer = setInterval(() => {
  if (run.disabled) return;
  clearInterval(timer);
  done(document.querySelector('.leaf .leaf-state').textContent);
}, 100);
"""


def copybook(b):
    b.go("/index.html")
    b.js("localStorage.removeItem('copybook')")

    b.go("/beads/the-bit.html")
    check("copybook: a fresh page has nothing done", b.js(LEAF), "0 of 2 done on this page.")
    b.js("document.querySelectorAll('tera-soroban')[1].querySelector('.rod').click()")
    check("copybook: meeting the bead's goal does one", b.js(LEAF), "1 of 2 done on this page.")
    b.js("document.querySelectorAll('tera-soroban')[2].querySelector('.rod').click()")
    check("copybook: moving the free beads fills the page", b.js(LEAF), "This page is filled.")
    b.go("/beads/the-bit.html")
    check("copybook: and it is still filled on coming back", b.js(LEAF), "This page is filled.")

    b.go("/names/naming.python.html")
    check("copybook: a page of three boxes", b.js(LEAF), "0 of 3 done on this page.")
    got = b.js_async(RUN_IN, ".step-copy .tera-cell", 0, None)
    check("copybook: running an empty box fills nothing", got, "0 of 3 done on this page.")
    got = b.js_async(RUN_IN, ".step-copy .tera-cell", 0, "age = 41\nprint(age)\n")
    check("copybook: a program written and run does", got, "1 of 3 done on this page.")
    got = b.js_async(RUN_IN, ".step-vary .tera-cell", 0, "print(nobody)\n")
    check("copybook: a program that fails does not", got, "1 of 3 done on this page.")
    # This box has a rule of its own: three names, each printed.
    got = b.js_async(RUN_IN, ".step-vary .tera-cell", 0, "print('mended')\n")
    check("copybook: nor does one that runs but is not what the box asked for", got, "1 of 3 done on this page.")
    check("copybook: the box says what is missing, and gives no mark",
          b.js("return document.querySelector('.step-vary .tera-cell .status').textContent"),
          lambda t: t.startswith("It runs. This box asks for three names"))
    got = b.js_async(RUN_IN, ".step-vary .tera-cell", 0, "name = 'Hana'\nage = 12\ntown = 'Edo'\nprint(name, age, town)\n")
    check("copybook: three names printed, in the student's own way, does", got, "2 of 3 done on this page.")
    check("copybook: and then the box has nothing to add",
          b.js("return document.querySelector('.step-vary .tera-cell .status').textContent"), "")
    got = b.js_async(RUN_IN, ".step-vary .tera-cell", 1, None)
    check("copybook: running the model to read fills the page", got, "This page is filled.")
    b.go("/names/naming.python.html")
    kept = b.js("return document.querySelector('.step-copy .tera-cell').code")
    check("copybook: the student's own writing is put back", kept, "age = 41\nprint(age)\n")
    b.js("document.querySelector('.step-copy .tera-cell button.reset').click()")
    b.go("/names/naming.python.html")
    kept = b.js("return document.querySelector('.step-copy .tera-cell').code")
    check("copybook: until they clear the box", kept, "")
    check("copybook: which does not unfill the page", b.js(LEAF), "This page is filled.")

    # A box whose task is to make the machine complain.
    b.go("/names/collide.python.html")
    got = b.js_async(RUN_IN, ".step-vary .tera-cell", 0, "print('all is well')\n")
    check("copybook: a box that asks for an error is not done by a program that runs",
          b.js("return document.querySelector('.step-vary .tera-cell .status').textContent"),
          lambda t: t.startswith("That ran without complaint."))
    before = got
    got = b.js_async(RUN_IN, ".step-vary .tera-cell", 0, "print('beads: ' + 8)\n")
    check("copybook: and is done by one the machine refuses", (before != got, "TypeError" in b.js("return document.querySelector('.step-vary .tera-cell .out').textContent")), (True, True))

    # A box that asks for a particular function.
    b.go("/strokes/named.python.html")
    before = b.js_async(RUN_IN, ".step-vary .tera-cell", 0, "for n in range(1, 11):\n    print(n)\n")
    check("copybook: printing every number is not printing the even ones",
          b.js("return document.querySelector('.step-vary .tera-cell').classList.contains('wanting')"), True)
    got = b.js_async(RUN_IN, ".step-vary .tera-cell", 0,
                     "def is_even(n):\n    return n % 2 == 0\n\nfor n in range(1, 11):\n    if is_even(n):\n        print(n)\n")
    check("copybook: the function asked for, used as asked, is", (before != got, b.js("return document.querySelector('.step-vary .tera-cell').classList.contains('wanting')")), (True, False))

    b.go("/desk/desk.html")
    b.js_async(DESK, 0, ["echo Hana", "whoami", "hello"])
    check("copybook: meeting the desk's goals fills its page", b.js(LEAF), "This page is filled.")

    b.go("/names/kinds.rust.html")
    b.go("/copybook.html")
    got = b.js("""
        const cls = (id) => [...document.querySelector(`a[data-page="${id}"]`).classList].join(' ');
        const line = (brush) => {
          const p = document.querySelector(`[data-length="${brush}"]`);
          return p.hidden ? null : p.textContent;
        };
        return [cls('beads/the-bit'), cls('names/naming.python'), cls('names/naming.rust'), cls('beads/columns'),
                line('python'), line('rust')];
    """)
    check("copybook: the book marks pages filled and ahead", got[:4],
          ["page-filled", "page-filled", "page-ahead", "page-ahead"])
    check("copybook: it counts each brush for itself", got[4:], [
        "The first path, with the Python brush: 3 of 19 pages filled.",
        "The first path, with the Rust brush: 2 of 20 pages filled.",
    ])
    b.js("localStorage.removeItem('copybook')")


# Answers the questions on the sheet now showing. `miss` is the number of the
# question to answer "I do not know yet", or None to answer all correctly.
SHEET = """
const [miss] = arguments;
const brush = document.documentElement.dataset.brush;
const sheet = [...document.querySelectorAll('.sheet')].find(s => !s.hidden);
const asked = [...sheet.querySelectorAll('.question')].filter(q => !q.dataset.lang || q.dataset.lang === brush);
asked.forEach((q, i) => q.querySelector(`input[value="${i === miss ? -1 : q.dataset.answer}"]`).click());
sheet.querySelector('.sheet-done').click();
const next = [...document.querySelectorAll('.sheet')].find(s => !s.hidden);
const result = document.querySelector('.place-result');
return { sheet: next ? next.dataset.subject : null, result: result.hidden ? null : result.textContent,
         link: result.querySelector('.begin a')?.getAttribute('href') ?? null };
"""


def placement(b):
    b.go("/placement.html")
    got = b.js("""
        document.querySelector('.pick-brush[data-pick="rust"]').click();
        const sheet = [...document.querySelectorAll('.sheet')].find(s => !s.hidden);
        sheet.querySelector('.sheet-done').click();
        return [sheet.dataset.subject, sheet.querySelector('.sheet-note').textContent,
                document.querySelector('.place-start').hidden];
    """)
    check("placement: choosing a brush opens the first sheet", [got[0], got[2]], ["beads", True])
    check("placement: a sheet left blank is not passed", got[1], lambda note: "Answer each one" in note)
    got = b.js(SHEET, None)
    check("placement: beads known, on to names", got["sheet"], "names")
    shown = b.js("""
        const sheet = [...document.querySelectorAll('.sheet')].find(s => !s.hidden);
        return [...sheet.querySelectorAll('.question')].filter(q => getComputedStyle(q).display !== 'none')
            .map(q => q.dataset.lang);
    """)
    check("placement: only the Rust questions show", shown, ["rust", "rust", "rust"])
    got = b.js(SHEET, 1)
    check("placement: a miss ends it at that page, in that brush", got["link"], "names/kinds.rust.html")
    check("placement: and says what was known", got["result"], lambda text: "everything about beads" in text)
    b.go("/index.html")
    check("placement: the index remembers", b.js("return document.querySelector('.door .placed').textContent"),
          "Last time, with the Rust brush, it pointed you to Kinds of values.")

    b.go("/placement.html")
    b.js("""document.querySelector('.pick-brush[data-pick="python"]').click()""")
    for _ in range(4):
        got = b.js(SHEET, None)
    check("placement: four sheets known, the desk is last", got["sheet"], "the desk")
    got = b.js(SHEET, None)
    check("placement: everything known, walk on", got["result"], lambda text: text and text.startswith("Walk on"))
    b.js("localStorage.removeItem('placement')")


ANSWER = """
const [how] = arguments;
const brush = document.documentElement.dataset.brush;
const asked = [...document.querySelectorAll('.selfcheck .question')].filter((q) => !q.dataset.lang || q.dataset.lang === brush);
asked.forEach((q, n) => {
  const right = q.dataset.answer;
  const pick = how === 'all' || (how === 'miss-first' && n > 0) ? right : how === 'miss-first' ? '-1' : null;
  for (const input of q.querySelectorAll('input')) input.checked = pick !== null && input.value === pick;
});
document.querySelector('.check-done').click();
const result = document.querySelector('.check-result');
return {
  asked: asked.length,
  heading: result.querySelector('h2').textContent,
  pages: [...result.querySelectorAll('ul a')].map((a) => a.textContent),
  first: asked[0].dataset.title,
  titles: [...new Set(asked.map((q) => q.dataset.title))],
  text: result.textContent,
};
"""


def selfcheck(b):
    """The questions offered at the end of a subject: unmarked, and unkept."""
    b.go("/names/collide.python.html")
    check("self-check: the last page of a subject offers it",
          b.js("const a = document.querySelector('.self-check a'); return a && a.getAttribute('href')"), "../check-names.html")
    b.go("/names/naming.python.html")
    check("self-check: and no other page does", b.js("return document.querySelector('.self-check')"), None)
    b.go("/shelves/two-names.python.html")
    check("self-check: a Python reader is offered it on their own last page of the subject",
          b.js("return !!document.querySelector('.self-check a')"), True)

    b.go("/check-names.html")
    kept = "return JSON.stringify(Object.keys(localStorage).sort().map((k) => [k, localStorage.getItem(k)]))"
    before = b.js(kept)
    got = b.js(ANSWER, "all")
    check("self-check: every question answered rightly: walk on", (got["heading"], got["pages"]), ("It has stayed with you", []))
    check("self-check: and it says where the path goes on", got["text"], lambda t: "The path goes on at" in t)
    check("self-check: only this brush's questions are asked",
          b.js("return [...document.querySelectorAll('.selfcheck .question')].filter((q) => q.dataset.lang === 'rust').every((q) => getComputedStyle(q).display === 'none')"), True)
    got = b.js(ANSWER, "miss-first")
    check("self-check: one not known points back to its page, and to no other",
          (got["heading"], got["pages"]), ("Worth another look", [got["first"]]))
    check("self-check: with no count and no mark", got["text"], lambda t: not any(ch.isdigit() for ch in t.replace(got["first"], "")))
    got = b.js(ANSWER, "none")
    check("self-check: a sheet left blank points back to every page it asks about", got["pages"], got["titles"])
    check("self-check: nothing at all is kept", b.js(kept), before)
    b.js("[...document.querySelectorAll('.check-result button')].pop().click()")
    check("self-check: the answers can be cleared",
          b.js("return [document.querySelectorAll('.selfcheck input:checked').length, document.querySelector('.check-result').hidden]"), [0, True])
    b.go("/check-desk.html")
    got = b.js(ANSWER, "all")
    check("self-check: after the last subject there is nowhere further to send them", got["text"], lambda t: "last subject on the path" in t)


def has_ledger():
    try:
        with urllib.request.urlopen(BASE + "/api/copybook/whoami", timeout=10) as response:
            return json.loads(response.read()).get("ledger") is True
    except (OSError, ValueError):
        return False


NAME_COVER = """
const [name, done] = arguments;
const wait = setInterval(() => {
  const form = document.querySelector('.cover-form');
  if (form.hidden) return;
  clearInterval(wait);
  form.elements.name.value = name;
  form.querySelector('button').click();
  const told = setInterval(() => {
    const note = form.querySelector('.cover-note').textContent;
    if (note) { clearInterval(told); done(note); }
  }, 50);
}, 50);
"""


def ledger(b):
    """The copybook reaching the server, and the shihan reading it there."""
    import base64
    import os

    name = f"Smoke {int(time.time())}"
    b.go("/index.html")
    b.js("for (const k of ['copybook', 'copybook-id', 'copybook-sent']) localStorage.removeItem(k)")
    b.go("/beads/the-bit.html")
    b.js("document.querySelectorAll('tera-soroban')[1].querySelector('.rod').click()")
    b.js("document.querySelectorAll('tera-soroban')[2].querySelector('.rod').click()")
    b.go("/beads/columns.html")
    b.js("document.querySelector('.step-vary tera-soroban:not([goal]) .rod').click()")
    b.go("/copybook.html")
    check("ledger: a name can be written on the cover", b.js_async(NAME_COVER, name), "Written.")
    sent = b.js("return JSON.parse(localStorage.getItem('copybook-sent'))")
    check("ledger: the browser knows what it has reported", sent,
          lambda sent: {"page_begun beads/columns", "page_filled beads/the-bit"} <= set(sent))

    def get(path, key=None):
        request = urllib.request.Request(BASE + path)
        if key is not None:
            request.add_header("Authorization", "Basic " + base64.b64encode(f"shihan:{key}".encode()).decode())
        try:
            with urllib.request.urlopen(request, timeout=10) as response:
                return response.status, response.read().decode()
        except urllib.error.HTTPError as err:
            return err.code, ""

    check("ledger: the shihan pages are shut without the key", get("/shihan/")[0], lambda code: code in (401, 404))
    check("ledger: and with a wrong one", get("/shihan/", "not-the-key")[0], lambda code: code in (401, 404))
    key = os.environ.get("TERAKOYA_SHIHAN_KEY")
    if not key:
        print("skip reading the shihan pages: set TERAKOYA_SHIHAN_KEY to the server's key to check them")
    else:
        status, roster = get("/shihan/", key)
        row = next((line for line in roster.splitlines() if name in line), "")
        check("ledger: the roster shows the student, counted per brush", row,
              lambda row: row.count("1 of 19") == 1 and row.count("1 of 20") == 1)
        link = row.split('href="')[1].split('"')[0] if row else "/shihan/none"
        status, one = get(link, key)
        check("ledger: and their own page shows what is filled and begun", one,
              lambda one: status == 200 and 'class="page-filled">filled' in one and 'class="page-begun">begun' in one)
    letter(b, get, name)
    b.js("for (const k of ['copybook', 'copybook-id', 'copybook-sent']) localStorage.removeItem(k)")


LETTER = """
const done = arguments[0];
const wait = setInterval(() => {
  const state = document.querySelector('.letter-state');
  if (state && state.textContent.startsWith('Asking')) return;
  clearInterval(wait);
  done({ state: state ? state.textContent : null,
         letters: [...document.querySelectorAll('.letter')].map(l => l.textContent.replace(/\\s+/g, ' ')) });
}, 50);
"""


def letter(b, get, name):
    """The letter of introduction: not before the copybook is full, then written."""
    b.go("/letter.html")
    got = b.js_async(LETTER)
    check("letter: none while pages are ahead", got,
          lambda got: not got["letters"] and "No letter is written" in got["state"] and "1 of " in got["state"])

    # Fill the rest of the first path, in Rust, by telling the ledger so, as the browser would.
    manifest = json.loads(get("/manifest.json")[1])

    def fill(way):
        path = [p["id"] for p in manifest["pages"] if p["path"] == way and p["lang"] in (None, "rust") and not p["side"]]
        body = json.dumps({"events": [{"kind": "page_filled", "page": page} for page in path]}).encode()
        request = urllib.request.Request(BASE + "/api/copybook/events", data=body, method="POST")
        request.add_header("X-Copybook-Id", b.js("return localStorage.getItem('copybook-id')"))
        urllib.request.urlopen(request, timeout=10).read()

    fill(0)

    b.go("/letter.html")
    got = b.js_async(LETTER)
    check("letter: one letter, for the brush whose path is full", len(got["letters"]), 1)
    text = got["letters"][0] if got["letters"] else ""
    check("letter: it carries the name and the brush", text,
          lambda text: f"carried by {name}," in text and "with the Rust brush" in text)
    check("letter: it says what that brush taught, and not the other's", text,
          lambda text: "one owner" in text and "two names" not in text and "side path" not in text)
    b.go("/copybook.html")
    time.sleep(1)
    check("letter: the copybook points to it", b.js("return document.querySelector('.letter-due').hidden"), False)

    # A branch has a letter of its own, to its own dojo.
    branch = next((w for w, path in enumerate(manifest["paths"])
                   if w and path["letter"] and any(p["path"] == w for p in manifest["pages"])), None)
    if branch is None:
        print("skip letter: no branch has a letter yet")
        return
    fill(branch)
    b.go("/letter.html")
    got = b.js_async(LETTER)
    check("letter: a branch that is full has a letter of its own", len(got["letters"]), 2)
    text = got["letters"][1] if len(got["letters"]) > 1 else ""
    check("letter: it carries the name and names its path, and no brush", text,
          lambda text: f"carried by {name}," in text and manifest["paths"][branch]["title"] in text
          and "brush" not in text and "Receive them kindly" in text)
    b.go("/copybook.html")
    # The book's counts are the browser's own, and this browser filled none of the branch.
    check("copybook: a branch is counted by itself",
          b.js("return document.querySelector('.book-way:not([data-first]) .way-count').textContent"),
          f"0 of {sum(1 for p in manifest['pages'] if p['path'] == branch)} pages filled.")
    check("copybook: and the first path's count leaves the branch out",
          b.js("return document.querySelector('[data-length=rust] .count').textContent"),
          lambda said: f"of {sum(1 for p in manifest['pages'] if p['path'] == 0 and p['lang'] in (None, 'rust') and not p['side'])} pages" in said)


def editor(b):
    """The code box: colours, and a keyboard that is never trapped."""
    b.go("/names/naming.python.html")
    got = b.js("""
        const cell = document.querySelector('.tera-cell');
        return [cell.querySelectorAll('.cm-line').length > 0, cell.querySelectorAll('.cm-line span').length > 0,
                cell.querySelector('.cm-content').getAttribute('aria-label')];
    """)
    check("editor: the box is the editor, with colours and a label", got, [True, True, "Python program"])
    content = call("POST", f"/session/{b.session}/element", {"using": "css selector", "value": ".tera-cell .cm-content"})
    element = next(iter(content.values()))

    def keys(text):
        call("POST", f"/session/{b.session}/element/{element}/value", {"text": text})

    b.js("document.querySelector('.tera-cell').code = ''")
    keys("x\ue004y")
    check("editor: Tab indents to the next stop", b.js("return document.querySelector('.tera-cell').code"), "x   y")
    keys("\ue00c\ue004")
    inside = b.js("return document.querySelector('.tera-cell .cm-content').contains(document.activeElement)")
    check("editor: Escape then Tab leaves the box", inside, False)
    check("editor: without adding to it", b.js("return document.querySelector('.tera-cell').code"), "x   y")
    b.js("document.querySelector('.tera-cell button.reset').click()")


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

    # A Rust box with a rule: a function called is_even, printing the even numbers.
    b.go("/strokes/named.rust.html")
    wanting = "return document.querySelector('.step-vary .tera-cell').classList.contains('wanting')"
    said = "return document.querySelector('.step-vary .tera-cell .status').textContent"
    b.js_async(RUN_IN, ".step-vary .tera-cell", 0, "fn main() {\n    for n in 1..11 {\n        println!(\"{}\", n);\n    }\n}\n")
    check("rust: a program that runs but is not what the box asked for is told so",
          (b.js(wanting), b.js(said)), lambda got: got[0] is True and got[1].startswith("It runs, but it is not yet a function called is_even"))
    b.js_async(RUN_IN, ".step-vary .tera-cell", 0,
               "fn is_even(n: i32) -> bool {\n    n % 2 == 0\n}\n\nfn main() {\n    for n in 1..11 {\n        if is_even(n) {\n            println!(\"{}\", n);\n        }\n    }\n}\n")
    check("rust: the function asked for meets the rule", (b.js(wanting), b.js(said)), (False, ""))
    b.go("/names/collide.rust.html")
    b.js_async(RUN_IN, ".step-vary .tera-cell", 0, None)
    check("rust: a box that asks to be broken is not done by running it whole", b.js(said), lambda t: t.startswith("That ran without complaint."))
    b.js_async(RUN_IN, ".step-vary .tera-cell", 0, "fn main() {\n    let count: i32 = \"3\";\n    println!(\"{}\", count);\n}\n")
    check("rust: and is done once Rust refuses it",
          (b.js(wanting), "mismatched types" in b.js("return document.querySelector('.step-vary .tera-cell .out').textContent")), (False, True))



def pager(b):
    b.go("/names/naming.rust.html")
    b.go("/beads/letters.html")
    shown = b.js("""
        return [...document.querySelectorAll('nav.pager a.next')]
            .filter(a => getComputedStyle(a).display !== 'none').map(a => a.getAttribute('href'));
    """)
    check("after visiting a Rust page, the pager leads to Rust", shown, ["../names/naming.rust.html"])


def oku(b):
    """A door leads to its room, and the room leads back through that door."""
    ways = """
        return [...document.querySelectorAll('.oku-ways a')]
            .filter(a => getComputedStyle(a).display !== 'none').map(a => a.getAttribute('href'));
    """
    b.go("/shelves/stack.python.html")
    door = b.js("return document.querySelector('#door-real-stack a').href")
    check("a door says where its reader is coming from", door.endswith("/oku/real-stack.html?from=shelves%2Fstack.python"), True)
    b.go("/shelves/stack.rust.html")
    b.go(door.removeprefix(BASE))
    check("a room leads back through the door its reader came in by, whatever their brush",
          b.js(ways), ["../shelves/stack.python.html#door-real-stack"])
    check("a room is no page of the copybook", b.js("return document.querySelector('article[data-page], .leaf') === null"), True)
    b.go("/oku/real-stack.html")
    # With no door come in by, a room offers every place that holds a door to
    # it; of a page written per brush, only the one for the reader's brush.
    every = lambda got: ("../shelves/stack.rust.html#door-real-stack" in got and len(got) > 1
                         and not any("stack.python" in way for way in got))
    check("a room reached some other way leads back to every door, by the reader's brush", b.js(ways), every)
    b.go("/oku/real-stack.html?from=https://example.com,nowhere/at-all")
    check("a trail that names nowhere known changes nothing", b.js(ways), every)
    # Rooms off rooms: each room down a chain leads back to the one before,
    # and the first leads back to the page the student left, though every
    # one of these rooms has other doors to it as well. (A way back that
    # still has a trail to carry is a whole address; one that has none is
    # as the page wrote it.)
    follow = "return document.querySelector(arguments[0]).href"
    back_to = lambda room, door: (lambda got: len(got) == 1 and got[0].startswith(f"{BASE}/oku/{room}.html?from=")
                                  and got[0].endswith(f"#door-{door}"))
    b.go("/kubernetes/reach.html")
    b.go(b.js(follow, "#door-pretending a").removeprefix(BASE))
    b.go(b.js(follow, "#door-who-leads a").removeprefix(BASE))
    b.go(b.js(follow, "#door-same-wish a").removeprefix(BASE))
    check("three rooms deep, the only way back is the room before", b.js(ways), back_to("who-leads", "same-wish"))
    b.go(b.js(ways)[0].removeprefix(BASE))
    check("and from there, the room before that", b.js(ways), back_to("pretending", "who-leads"))
    b.go(b.js(ways)[0].removeprefix(BASE))
    check("and from the first room, the page the student left", b.js(ways), ["../kubernetes/reach.html#door-pretending"])
    b.go("/sabi/traits.rust.html")
    b.go(b.js(follow, "#door-many-kinds a").removeprefix(BASE))
    b.go(b.js(follow, "#door-real-stack a").removeprefix(BASE))
    check("a room with doors on the path too leads back to the room its reader came from",
          b.js(ways), back_to("many-kinds", "real-stack"))
    b.go("/index.html")
    check("the front page leads to the rooms", b.js("return document.querySelector('.oku-way a').getAttribute('href')"), "oku/index.html")
    check("a path not yet written is shown with nothing to follow",
          b.js("return [...document.querySelectorAll('.way-ahead')].every((w) => w.closest('.ways-ahead') && !w.querySelector('a'))"), True)
    check("and a path that is written can be opened",
          b.js("return document.querySelectorAll('.way:not(.way-ahead) h2 a').length >= 2"), True)
    b.go("/oku/index.html")
    check("the rooms have a page that lists them", b.js("return document.querySelectorAll('.oku-list li a').length > 0"), True)


ROOM_BOX = re.compile(r"(?:^<!-- (prints|fails): (.*?) -->\n)?^```(python|rust)-cell\n", re.S | re.M)


def rooms(b, rust):
    """Every code box in the oku rooms does what the line above it in the room's source says
    (the same lines tools/check-rooms.py checks without a browser)."""
    root = pathlib.Path(__file__).resolve().parent.parent
    for source in sorted((root / "pages/oku").glob("*.md")):
        boxes = ROOM_BOX.findall(source.read_text())
        if not boxes:
            continue
        b.go(f"/oku/{source.stem}.html")
        count = b.js("return document.querySelectorAll('.tera-cell').length")
        check(f"oku {source.stem}: has {len(boxes)} boxes", count, len(boxes))
        for index, (kind, pattern, lang) in enumerate(boxes):
            if lang == "rust" and not rust:
                continue
            result = b.js_async(RUN_CELL, index)
            good = result["failed"] == (kind == "fails") and re.search(pattern, result["out"]) is not None
            check(f"oku {source.stem}: box {index + 1} ({lang}) {kind} /{pattern}/", good or result, True)


def headings(b):
    """A path whose only subject shares its character and title says them once, on its own
    page and in the copybook; a path of several subjects still heads each."""
    b.go("/index.html")
    ways = b.js("return [...new Set([...document.querySelectorAll('a[href^=\"path-\"]')].map(a => a.getAttribute('href')))]")
    check("the front page leads to every path", len(ways) >= 5, True)
    most = 0
    for way in ways:
        b.go("/" + way)
        got = b.js("""
            const text = (e) => e.textContent.replace(/\\s+/g, ' ').trim();
            const page = document.querySelector('.way-page');
            return { head: text(page.querySelector('h1')), lede: text(page.querySelector('.lede')),
                     subjects: [...page.querySelectorAll('.subject > h2')].map(text),
                     said: [...page.querySelectorAll('.subject > p')].map(text) };
        """)
        most = max(most, len(got["subjects"]))
        check(f"{way}: no subject repeats the path's heading", got["head"] in got["subjects"], False)
        check(f"{way}: no subject repeats the path's summary", got["lede"] in got["said"], False)
    check("a path of several subjects still heads each of them", most > 1, True)
    b.go("/copybook.html")
    echoes = b.js("""
        const text = (e) => e.textContent.replace(/\\s+/g, ' ').trim();
        return [...document.querySelectorAll('.book-way')].filter((way) =>
            [...way.querySelectorAll('.subject > h3')].map(text).includes(text(way.querySelector('h2')))).length;
    """)
    check("copybook: no subject repeats its path's heading", echoes, 0)


def core(b):
    """The patch of core memory: half a pulse turns nothing, two halves turn one ring, and reading wipes."""
    b.go("/oku/core-memory.html")
    b.js_async("const done = arguments[0]; customElements.whenDefined('tera-core').then(() => done(true));")
    got = b.js("""
        const [write, read] = document.querySelectorAll('tera-core');
        const out = {};
        write.press('one'); out.none = write.said;
        write.choose('row', 0); write.press('one'); out.half = [write.said, write.pattern];
        write.choose('col', 0); write.press('one'); out.both = write.pattern;
        write.press('zero'); out.back = write.pattern;
        write.choose('row', 0); write.choose('col', 0);  // let go of both wires
        for (const i of [0, 1, 2, 3]) { write.choose('row', i); write.choose('col', i); write.press('one'); write.choose('row', i); write.choose('col', i); }
        out.goal = [write.pattern, write.classList.contains('met')];
        const before = read.pattern;
        read.choose('row', 0); read.choose('col', 1); read.press('read');
        out.wiped = [before[1], read.pattern[1], read.said.includes('kick')];
        read.press('back'); out.restored = read.pattern === before;
        read.choose('col', 1); read.choose('col', 0); read.press('read');
        out.zero = [read.pattern === before, read.said.includes('felt nothing')];
        return out;
    """)
    check("core: with no wire chosen nothing is pulsed", "No wire is chosen" in got["none"], True)
    check("core: half a pulse turns no ring", ["Half a pulse" in got["half"][0], got["half"][1]], [True, "0" * 16])
    check("core: two halves turn the one ring where the wires cross", got["both"], "1" + "0" * 15)
    check("core: and the other pulse turns it back", got["back"], "0" * 16)
    check("core: the goal is known when it is made", got["goal"], ["1000010000100001", True])
    check("core: reading a 1 wipes it, and the sense wire feels it", got["wiped"], ["1", "0", True])
    check("core: putting it back restores what was there", got["restored"], True)
    check("core: reading a 0 changes nothing and is felt as nothing", got["zero"], [True, True])


def beadwork(b):
    """Work on the beads, a step at a time: shifts lose a bead, rotations do not, and two rows settle by column."""
    b.go("/oku/bits.html")
    b.js_async("const done = arguments[0]; customElements.whenDefined('tera-beadwork').then(() => done(true));")
    got = b.js("""
        const [shift, round, rows] = document.querySelectorAll('tera-beadwork');
        const out = {};
        shift.step(); out.doubled = [shift.pattern, shift.said.includes('5 became 10')];
        shift.choose('shift-right'); shift.step(); shift.step();
        out.halved = [shift.pattern, shift.said.includes('odd one is gone')];
        shift.again(); out.again = shift.pattern;
        round.step(); out.lost = [round.pattern, round.said.includes('a 1 is lost')];
        round.again(); round.choose('rotate-left'); round.step(); out.round = round.pattern;
        for (let i = 0; i < 7; i++) round.step();
        out.ring = [round.pattern, round.said.includes('back where it began')];
        out.empty = rows.answer;
        rows.step(); out.first = [rows.answer, rows.said.includes('Both are up')];
        rows.step(); rows.step(); rows.step(); out.and = [rows.answer, rows.done];
        const made = {};
        for (const kind of ['or', 'xor', 'not']) {
            rows.choose(kind);
            const fresh = rows.answer;
            while (!rows.done) rows.step();
            made[kind] = [fresh, rows.answer];
        }
        out.made = made;
        rows.querySelector('.cell.row-a button.rod').click();
        out.changed = [rows.pattern, rows.answer];
        out.hidden = getComputedStyle(rows.querySelector('.cell.row-b')).display;
        return out;
    """)
    check("beadwork: a shift left doubles", got["doubled"], ["00001010", True])
    check("beadwork: shifting right drops the odd one", got["halved"], ["00000010", True])
    check("beadwork: Start again puts the row back", got["again"], "00000101")
    check("beadwork: a bead shifted off the end is lost", got["lost"], ["10010000", True])
    check("beadwork: a rotation brings it round", got["round"], "10010001")
    check("beadwork: eight rotations of eight beads come back to the start", got["ring"], ["11001000", True])
    check("beadwork: the answer starts empty", got["empty"], "....")
    check("beadwork: a step settles one column and says why", got["first"], ["1...", True])
    check("beadwork: and, settled", got["and"], ["1000", True])
    check("beadwork: or, xor and not each start empty and settle", got["made"],
          {"or": ["....", "1110"], "xor": ["....", "0110"], "not": ["....", "0011"]})
    check("beadwork: changing a bead clears the answer", got["changed"], ["0100", "...."])
    check("beadwork: not shows one row", got["hidden"], "none")
    ran = b.js_async("""
        const done = arguments[0];
        const rows = document.querySelectorAll('tera-beadwork')[2];
        rows.choose('and');
        rows.querySelector('button.do:nth-child(2)').click();
        const label = rows.querySelector('button.do:nth-child(2)').textContent;
        rows.addEventListener('beadwork-change', () => { if (rows.done) done([label, rows.answer]); });
    """)
    check("beadwork: Run plays the steps to the end", ran, ["Stop", "0000"])


def utf8(b):
    """A character's bytes taken apart: the markers set aside, and what is left read as its number."""
    b.go("/oku/beyond-ascii.html")
    b.js_async("const done = arguments[0]; customElements.whenDefined('tera-utf8').then(() => done(true));")
    got = b.js("""
        const box = document.querySelector('tera-utf8');
        const out = {};
        out.start = [box.char, box.bytes, box.number, box.stage];
        out.marks = Array.from(box.querySelectorAll('.byte')).map((byte) =>
            Array.from(byte.querySelectorAll('.bit.mark')).map((bit) => bit.textContent).join(''));
        out.kept = [box.kept, parseInt(box.kept, 2)];
        box.step(); out.one = box.said.includes('begins 1110');
        box.step(); out.two = box.said.includes('4, then 6, then 6: 16 beads');
        box.step(); out.three = [box.said.includes('5BFA in hex'),
            Array.from(box.querySelectorAll('.joined .hex')).map((h) => h.textContent).join('')];
        box.step(); out.four = [box.stage, box.said.includes('23,546'), box.querySelector('.value').textContent,
            box.querySelector('button.do').disabled];
        const others = {};
        for (const ch of ['A', 'é', '👍']) {
            box.char = ch;
            others[ch] = [box.bytes, box.stage, box.kept.length, parseInt(box.kept, 2) === box.number];
        }
        out.others = others;
        const input = box.querySelector('input');
        input.value = 'x寺'; input.dispatchEvent(new Event('input'));
        out.typed = [box.char, input.value];
        return out;
    """)
    check("utf8: 寺 is three bytes and number 23,546", got["start"], ["寺", "E5 AF BA", 23546, 0])
    check("utf8: each byte's marker is told apart", got["marks"], ["1110", "10", "10"])
    check("utf8: what is left is the number", got["kept"], ["0101101111111010", 23546])
    check("utf8: the steps say what they do", [got["one"], got["two"], got["three"]], [True, True, [True, "5BFA"]])
    check("utf8: the last step reads the number, and Step is spent", got["four"], [4, True, "= 23,546", True])
    check("utf8: one, two and four bytes work the same way", got["others"],
          {"A": ["41", 0, 7, True], "é": ["C3 A9", 0, 11, True], "👍": ["F0 9F 91 8D", 0, 21, True]})
    check("utf8: typing takes the last whole character", got["typed"], ["寺", "寺"])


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
                rooms(browser, True)
            else:
                rooms(browser, False)
                print("skip the Rust cells: this server has no /api/run (use tools/dev-server.py, or a server with a runner)")
            traces(browser)
            scenes(browser)
            desk(browser)
            editor(browser)
            copybook(browser)
            placement(browser)
            selfcheck(browser)
            if has_ledger():
                ledger(browser)
            else:
                print("skip the ledger: this server keeps none (use server/, see README.md)")
            pager(browser)
            oku(browser)
            headings(browser)
            core(browser)
            beadwork(browser)
            utf8(browser)
        finally:
            browser.close()
    finally:
        driver.terminate()
    print(f"\n{failures} failure(s)" if failures else "\nall checks passed")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
