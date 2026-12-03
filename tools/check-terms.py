#!/usr/bin/env python3
"""Checks the desks of the jj pages and the shell pages against the real tools.

Each file in assets/terms/ sets out a desk (`setup`), lists goals with a
`check` each, and gives a `walk`: the commands of someone doing the page's
task. It may give other ways through as well, under `also`. For every desk this sets it out in an empty folder, makes sure the
goals are not all met before anything is done, walks the walk one command
at a time, and makes sure every goal is met by the end, as the page would
see it (a goal once met stays met).

Run plainly, it needs `jj` and `git` on this machine. The pages are written
for one version of jj; this says which one it ran. The shell pages' desks
want the commands the pod has (GNU awk, jq, shellcheck); on a machine
without them those desks are passed over, with a note.

Given `--in IMAGE` it does everything inside the pod's own image instead
(with podman, or CONTAINER=docker), so the commands are the very ones a
student will type to. That is the check to trust for the shell pages.

    python3 tools/check-terms.py            every desk
    python3 tools/check-terms.py -v moving  one desk, showing what was said
    python3 tools/check-terms.py --in localhost/terakoya-jj:0.1.0-amd64

The desks of the cargo pages (`"pod": "cargo"` in the desk's file) are
walked only inside the cargo pod's image, named with `--cargo-in`. Given
that alone, only those desks are walked:

    python3 tools/check-terms.py --cargo-in localhost/terakoya-cargo:0.1.0-amd64

The desks of the cluster pages (`"pod": "kube"`) are likewise walked only
inside the kube pod's image, named with `--kube-in`. Their setups start
the practice cluster, so they take a few seconds each:

    python3 tools/check-terms.py --kube-in localhost/terakoya-kube:0.1.0-amd64
"""

import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WANTED = "0.47.1"  # the jj the pod image holds: see Containerfile.jj


POD_ENV = {
    "HOME": "/work/home", "TMPDIR": "/work/tmp", "PATH": "/usr/local/bin:/usr/bin:/bin",
    "TERM": "dumb", "LANG": "C.UTF-8", "EDITOR": "true",
    "JJ_USER": "A Student", "JJ_EMAIL": "student@terakoya.example", "JJ_CONFIG": "/dev/null",
    "CARGO_NET_OFFLINE": "true",
}
SHELL_WANTS = ("gawk", "jq", "shellcheck")


class Pod:
    """A container of the pod's image, kept for the length of the check."""

    def __init__(self, image):
        self.tool = os.environ.get("CONTAINER", "podman")
        made = subprocess.run(
            [self.tool, "run", "-d", "--rm", "--network=none", "--tmpfs", "/work:rw,exec,mode=1777",
             "--entrypoint", "/bin/sleep", image, "infinity"],
            capture_output=True, text=True)
        if made.returncode != 0:
            sys.exit(f"could not start {image}:\n{made.stderr}")
        self.id = made.stdout.strip()

    def run(self, argv, cwd="/work/desk", stdin=None):
        env = [f"--env={k}={v}" for k, v in POD_ENV.items()]
        return subprocess.run([self.tool, "exec", "-i", "-w", cwd, *env, self.id, *argv],
                              capture_output=True, text=True, timeout=60, input=stdin or "")

    def stop(self):
        subprocess.run([self.tool, "kill", self.id], capture_output=True)


def main():
    args = [a for a in sys.argv[1:] if a != "-v"]
    loud = "-v" in sys.argv
    pod = None
    # The pods a desk may ask for by name, each walked only in its own image.
    own = {}
    for kind in ("cargo", "kube"):
        if f"--{kind}-in" in args:
            at = args.index(f"--{kind}-in")
            own[kind] = Pod(args[at + 1])
            del args[at:at + 2]
    if "--in" in args:
        at = args.index("--in")
        pod = Pod(args[at + 1])
        del args[at:at + 2]
        version = pod.run(["jj", "--version"], cwd="/").stdout.strip()
        print(f"checking inside the image, with {version}")
    else:
        version = subprocess.run(["jj", "--version"], capture_output=True, text=True).stdout.strip()
        print(f"checking with {version}")
    if WANTED not in version:
        print(f"  note: the pages are written for jj {WANTED}")
    # Given only --cargo-in or --kube-in, only those desks are walked.
    everything = pod is not None or not own
    missing = [] if pod else [tool for tool in SHELL_WANTS if not shutil.which(tool)]
    failures = 0
    for file in sorted((ROOT / "assets/terms").glob("*.json")):
        if args and file.stem not in args:
            continue
        spec = json.loads(file.read_text())
        # A desk in the cargo or kube pod is walked only in that pod's
        # image: the pages quote what the tools there say.
        wants = spec.get("pod")
        if wants and wants not in own:
            print(f"skip {file.stem}: a {wants} desk (check it with --{wants}-in IMAGE)")
            continue
        if not wants and not everything:
            continue
        if missing and spec.get("page", "").startswith("shell/"):
            print(f"skip {file.stem}: this machine has no {', '.join(missing)} (check it with --in IMAGE)")
            continue
        the_pod = own[wants] if wants else pod
        # The walk, and any other ways through the page that `also` gives.
        walks = ([spec["walk"]] if "walk" in spec else [None]) + spec.get("also", [])
        for n, walk in enumerate(walks):
          name = file.stem if n == 0 else f"{file.stem} (another way, {n})"
          with tempfile.TemporaryDirectory(prefix="terakoya-term-") as work:
              if the_pod:
                  # The same three folders, inside the container.
                  the_pod.run(["/bin/sh", "-c", "rm -rf /work/desk /work/home /work/tmp && mkdir /work/desk /work/home /work/tmp"], cwd="/")

                  def sh(script):
                      return the_pod.run(["/bin/sh", "-c", script])

                  def step_run(step):
                      the_pod.run(["/bin/sh", "-c", "cat >> /work/home/.bash_history"], stdin=step + "\n")
                      return the_pod.run(["bash", "-c", step])
              else:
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

                  def step_run(step):
                      # The shell in the pod writes each line to its history.
                      with open(home / ".bash_history", "a") as history:
                          history.write(step + "\n")
                      return subprocess.run(["bash", "-c", step], cwd=desk, env=env, capture_output=True, text=True, timeout=30)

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
                  out = step_run(step)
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
    for started in (pod, *own.values()):
        if started:
            started.stop()
    print(f"\n{failures} failure(s)" if failures else "\nall desks hold")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
