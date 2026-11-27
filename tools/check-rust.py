#!/usr/bin/env python3
"""Checks every Rust cell in the pages without a browser or a server.

    python3 tools/check-rust.py

Each `rust-cell` block is compiled with the `rustc` on this machine, the same
way tools/dev-server.py does it, and run. What it prints, or what the compiler
says, is compared with the expectations in tools/smoke.py. This is the check
to use until there is a runner for the browser to talk to.
"""

import pathlib
import re
import subprocess
import sys
import tempfile

sys.argv = sys.argv[:1]
import smoke  # noqa: E402  (the expectations live beside the browser test)

ROOT = pathlib.Path(__file__).resolve().parent.parent
CELL = re.compile(r"^```rust-cell\n(.*?)^```$", re.S | re.M)


def strip_order(name):
    return re.sub(r"^\d+-", "", name)


def run(code, work):
    (work / "main.rs").write_text(code)
    built = subprocess.run(
        ["rustc", "--edition", "2021", "--color", "never", "-A", "unused", "-o", "program", "main.rs"],
        cwd=work, capture_output=True, text=True, timeout=60,
    )
    if built.returncode != 0:
        return "!" + built.stderr
    try:
        ran = subprocess.run(["./program"], cwd=work, capture_output=True, text=True, timeout=5)
    except subprocess.TimeoutExpired:
        return "!Stopped"
    return ("!" if ran.returncode else "") + ran.stdout + ran.stderr


def main():
    seen = set()
    for path in sorted(ROOT.glob("pages/*/*.rust.md")):
        key = f"{strip_order(path.parent.name)}/{strip_order(path.name[: -len('.rust.md')])}"
        seen.add(key)
        cells = CELL.findall(path.read_text())
        wants = smoke.RUST.get(key)
        if wants is None:
            smoke.check(f"rust {key}: has expectations in smoke.py", None, lambda _: False)
            continue
        smoke.check(f"rust {key}: has {len(wants)} cells", len(cells), len(wants))
        for index, (code, want) in enumerate(zip(cells, wants)):
            with tempfile.TemporaryDirectory() as work:
                got = run(code, pathlib.Path(work))
            if want is None:
                # A box left for the reader. Its frame must at least compile.
                want = lambda out: not out.startswith("!")
            smoke.check(f"rust {key}: cell {index + 1}", got, want)
    for key in smoke.RUST.keys() - seen:
        smoke.check(f"rust {key}: page exists", None, lambda _: False)
    print(f"\n{smoke.failures} failure(s)" if smoke.failures else "\nall checks passed")
    sys.exit(1 if smoke.failures else 0)


if __name__ == "__main__":
    main()
