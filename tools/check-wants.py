#!/usr/bin/env python3
"""Checks the rules on the code boxes: the <tera-want> elements in the pages.

A rule says what a box's program must print, hold or fail with before the
copybook counts the box as done (see the top of assets/js/cell.js). A rule
that is wrong does harm either way: too strict and a right answer is turned
away, too loose and it checks nothing. So for every rule this makes sure of
three things, by running the programs with python3 and rustc:

  - an honest answer meets it (the answers are in tools/want-answers.toml);
  - the box as it starts does not;
  - an idle program, which runs and prints something or other, does not.

    python3 tools/check-wants.py
"""

import html
import re
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WANT = re.compile(r'^<tera-want\s+(.*?)></tera-want>\n\n```(python|rust)-cell\n(.*?)^```$', re.S | re.M)
IDLE = {"python": 'print("something or other")\n', "rust": 'fn main() {\n    println!("something or other");\n}\n'}


def run(lang, code):
    """What the box would see: (failed, what was printed, what the machine said)."""
    with tempfile.TemporaryDirectory(prefix="terakoya-want-") as work:
        if lang == "python":
            done = subprocess.run([sys.executable, "-c", code], capture_output=True, text=True, timeout=20)
            return done.returncode != 0, done.stdout, done.stderr
        Path(work, "main.rs").write_text(code)
        built = subprocess.run(
            ["rustc", "--edition", "2021", "--color", "never", "-A", "unused", "-o", "program", "main.rs"],
            cwd=work, capture_output=True, text=True, timeout=60,
        )
        if built.returncode != 0:
            return True, "", built.stderr
        ran = subprocess.run(["./program"], cwd=work, capture_output=True, text=True, timeout=10)
        # As in the page: anything on the error stream counts as a complaint.
        return bool(built.stderr + ran.stderr) or ran.returncode != 0, ran.stdout, built.stderr + ran.stderr


def met(rule, lang, code):
    failed, out, err = run(lang, code)
    every = lambda name: [re.compile(source) for source in rule.get(name, "").split("|||") if source]
    if every("fails"):
        return failed and all(r.search(err) for r in every("fails"))
    return (
        not failed
        and all(r.search(out) for r in every("prints"))
        and not any(r.search(out) for r in every("lacks"))
        and all(r.search(code) for r in every("has"))
    )


def main():
    answers = {}
    for a in tomllib.loads((ROOT / "tools/want-answers.toml").read_text())["answer"]:
        answers[(a["page"], a["box"])] = a["code"].lstrip("\n")
    failures = 0
    seen = set()
    for page in sorted((ROOT / "pages").glob("*/*.md")):
        name = str(page.relative_to(ROOT / "pages"))
        for box, found in enumerate(WANT.finditer(page.read_text())):
            rule = {k: html.unescape(v) for k, v in re.findall(r'(\w+)="([^"]*)"', found.group(1))}
            lang, model = found.group(2), found.group(3)
            seen.add((name, box))
            problems = []
            if not rule.get("lacking"):
                problems.append("it has no `lacking`: nothing to tell the student")
            answer = answers.get((name, box))
            if answer is None:
                problems.append("there is no answer for it in tools/want-answers.toml")
            elif not met(rule, lang, answer):
                problems.append("an honest answer does not meet it")
            if met(rule, lang, model):
                problems.append("the box meets it as it starts")
            if met(rule, lang, IDLE[lang]):
                problems.append("an idle program meets it")
            failures += len(problems)
            for problem in problems:
                print(f"FAIL {name}, box {box}: {problem}")
            if not problems:
                print(f"ok   {name}, box {box}")
    for extra in sorted(set(answers) - seen):
        failures += 1
        print(f"FAIL {extra[0]}, box {extra[1]}: an answer for a box that has no rule")
    print(f"\n{failures} failure(s)" if failures else f"\nall {len(seen)} rules hold")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
