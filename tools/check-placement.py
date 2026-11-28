#!/usr/bin/env python3
"""Checks the answers in pages/placement.toml against the real languages.

Every question that shows a Python or Rust program is run with the `python3`
and `rustc` on this machine, and what happens is compared with the answer the
file calls right. A wrong answer key would send readers to the wrong page, and
nobody would notice. Needs no browser and no server.

    python3 tools/check-placement.py
"""

import pathlib
import re
import subprocess
import sys
import tempfile
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
failures = 0


def run(question, tmp):
    """What the program printed, and whether it ran to its end."""
    code = question["code"]
    if question["brush"] == "python":
        done = subprocess.run([sys.executable, "-I", "-c", code], capture_output=True, text=True, timeout=20)
        return done.stdout, done.stderr, done.returncode == 0, True
    src = tmp / "q.rs"
    src.write_text(code)
    built = subprocess.run(
        ["rustc", "--edition", "2021", "-o", str(tmp / "q"), str(src)], capture_output=True, text=True, timeout=120
    )
    if built.returncode != 0:
        return "", built.stderr, False, False
    done = subprocess.run([str(tmp / "q")], capture_output=True, text=True, timeout=20)
    return done.stdout, done.stderr, done.returncode == 0, True


def agrees(answer, out, err, ok, built):
    """Does what happened match the answer, as its words describe it?"""
    plain = answer.replace("`", "")
    if "does not compile" in answer or "runs none of it" in answer:
        if built:
            return False
        if "moved" in answer:
            return "moved value" in err
        if "mismatched types" in answer:
            return "mismatched types" in err
        return True
    named = re.search(r"`(\w+Error)`", answer)
    if named:
        return not ok and named.group(1) in err
    if not ok:
        return False
    if ", then " in plain:
        return out.split() == plain.split(", then ")
    return out.strip() == plain


def main():
    global failures
    questions = tomllib.loads((ROOT / "pages/placement.toml").read_text())["question"]
    checked = 0
    with tempfile.TemporaryDirectory() as tmp:
        for n, q in enumerate(questions, 1):
            # Questions about the desk show a command line, not a program.
            if "code" not in q or q.get("brush") not in ("python", "rust") or q["page"].startswith("05-desk/"):
                continue
            checked += 1
            out, err, ok, built = run(q, pathlib.Path(tmp))
            good = agrees(q["answer"], out, err, ok, built)
            failures += not good
            print(f"{'ok  ' if good else 'FAIL'} question {n} ({q['page']}, {q['brush']}): {q['answer'][:50]}")
            if not good:
                print(f"       printed: {out!r}\n       said: {err[-300:]!r}")
    print(f"\n{checked} programs run; " + (f"{failures} failure(s)" if failures else "all answers hold"))
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
