#!/usr/bin/env python3
"""Checks every program in the oku rooms (pages/oku/), with python3 and rustc.

A room's code boxes are not part of the copybook, so nothing else runs them.
Each one must say, in a comment on the line before it, what comes of
running it as it stands:

    <!-- prints: ^42\\n$ -->        it runs, and what it prints matches this
    <!-- fails: IndexError -->      it fails, and what the machine says
                                     (or what it printed first) matches this

The comment does not show on the page. This makes sure that every box has
one and that it is true, so that a room never promises a result the machine
does not give. The Rust boxes are compiled as tools/dev-server.py compiles
them. A box whose result depends on the kind of machine should have a
pattern loose enough for any.

    python3 tools/check-rooms.py
"""

import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BOX = re.compile(r"(?:^<!-- (prints|fails): (.*?) -->\n)?^```(python|rust)-cell\n(.*?)^```$", re.S | re.M)


def run(lang, code):
    """(failed, everything it printed and everything the machine said)."""
    with tempfile.TemporaryDirectory(prefix="terakoya-room-") as work:
        if lang == "python":
            done = subprocess.run([sys.executable, "-c", code], capture_output=True, text=True, timeout=60, cwd=work)
            return done.returncode != 0, done.stdout, done.stderr
        Path(work, "main.rs").write_text(code)
        built = subprocess.run(
            ["rustc", "--edition", "2021", "--color", "never", "-A", "unused", "-o", "program", "main.rs"],
            cwd=work, capture_output=True, text=True, timeout=120,
        )
        if built.returncode != 0:
            return True, "", built.stderr
        done = subprocess.run([str(Path(work, "program"))], capture_output=True, text=True, timeout=60, cwd=work)
        return done.returncode != 0, done.stdout, done.stderr


def main():
    wrong = boxes = 0
    for page in sorted((ROOT / "pages/oku").glob("*.md")):
        for n, (kind, pattern, lang, code) in enumerate(BOX.findall(page.read_text()), 1):
            boxes += 1
            where = f"{page.name}, box {n} ({lang})"
            if not kind:
                wrong += 1
                print(f"FAIL {where}: no `<!-- prints: -->` or `<!-- fails: -->` line before it")
                continue
            failed, out, err = run(lang, code)
            if kind == "prints":
                good = not failed and re.search(pattern, out)
            else:
                good = failed and re.search(pattern, out + err)
            if good:
                print(f"ok   {where}")
            else:
                wrong += 1
                state = "failed" if failed else "ran"
                print(f"FAIL {where}: wanted {kind} /{pattern}/, but it {state}:\n{(out + err)[-600:]}")
    print(f"\n{boxes} boxes; {wrong} wrong" if wrong else f"\n{boxes} boxes in the rooms; all do as their rooms say")
    sys.exit(1 if wrong else 0)


if __name__ == "__main__":
    main()
