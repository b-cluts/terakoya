#!/usr/bin/env python3
"""Checks the desks of the jj pages against the real jj.

Each file in assets/terms/ sets out a desk (`setup`), lists goals with a
`check` each, and gives a `walk`: the commands of someone doing the page's
task. It may give other ways through as well, under `also`. For every desk this sets it out in an empty folder, makes sure the
goals are not all met before anything is done, walks the walk one command
at a time, and makes sure every goal is met by the end, as the page would
see it (a goal once met stays met).

It needs `jj` and `git` on this machine. The pages are written for one
version of jj; this says which one it ran.

    python3 tools/check-terms.py            every desk
    python3 tools/check-terms.py -v moving  one desk, showing what jj said
"""

import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WANTED = "0.47.1"  # the jj the pod image holds: see Containerfile.jj


def main():
    args = [a for a in sys.argv[1:] if a != "-v"]
    loud = "-v" in sys.argv
    version = subprocess.run(["jj", "--version"], capture_output=True, text=True).stdout.strip()
    print(f"checking with {version}")
    if WANTED not in version:
        print(f"  note: the pages are written for jj {WANTED}")
    failures = 0
    for file in sorted((ROOT / "assets/terms").glob("*.json")):
        if args and file.stem not in args:
            continue
        spec = json.loads(file.read_text())
        # The walk, and any other ways through the page that `also` gives.
        walks = ([spec["walk"]] if "walk" in spec else [None]) + spec.get("also", [])
        for n, walk in enumerate(walks):
          name = file.stem if n == 0 else f"{file.stem} (another way, {n})"
          with tempfile.TemporaryDirectory(prefix="terakoya-term-") as work:
              desk, home = Path(work) / "desk", Path(work) / "home"
              for folder in (desk, home, Path(work) / "tmp"):
                  folder.mkdir()
              # What the pod gives a program: see terminal/src/main.rs.
              env = {
                  "HOME": str(home), "TMPDIR": str(Path(work) / "tmp"), "PATH": os.environ["PATH"],
                  "TERM": "dumb", "LANG": "C.UTF-8", "EDITOR": "true",
                  "JJ_USER": "A Student", "JJ_EMAIL": "student@terakoya.example", "JJ_CONFIG": os.devnull,
              }

              def sh(script):
                  return subprocess.run(["/bin/sh", "-c", script], cwd=desk, env=env, capture_output=True, text=True, timeout=30)

              def problem(text):
                  nonlocal failures
                  failures += 1
                  print(f"FAIL {name}: {text}")

              done = sh(spec.get("setup", ""))
              if done.returncode != 0:
                  problem(f"the setup failed\n{done.stdout}{done.stderr}")
                  continue
              goals = spec.get("goals", [])
              met = [sh(g["check"]).returncode == 0 for g in goals]
              if goals and all(met):
                  problem("every goal is met before anything is done")
              elif any(met) and loud:
                  print(f"  note: met from the start: {[g['say'] for g, m in zip(goals, met) if m]}")
              for step in walk or []:
                  # The shell in the pod writes each line to its history.
                  with open(home / ".bash_history", "a") as history:
                      history.write(step + "\n")
                  out = subprocess.run(["bash", "-c", step], cwd=desk, env=env, capture_output=True, text=True, timeout=30)
                  if loud:
                      print(f"\n$ {step}\n{out.stdout}{out.stderr}", end="")
                  met = [m or sh(g["check"]).returncode == 0 for g, m in zip(goals, met)]
                  if loud:
                      print(f"  goals: {''.join('●' if m else '○' for m in met)}")
              if walk is None:
                  problem("no walk is given, so nothing was checked")
              elif not all(met):
                  problem(f"not met at the end of the walk: {[g['say'] for g, m in zip(goals, met) if not m]}")
              else:
                  print(f"ok   {name}: {len(goals)} goal(s), {len(walk)} step(s)")
    print(f"\n{failures} failure(s)" if failures else "\nall desks hold")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
