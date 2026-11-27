#!/usr/bin/env python3
"""A development server for the terakoya. For your own machine only.

It serves the built site from dist/ and stands in for the part of the real
service that runs Rust cells: POST /api/run compiles the program with the
rustc on this machine and runs it.

It runs whatever program it is sent, as you, with only a time limit and a
memory limit around it. That is fine for trying your own pages on your own
machine, which is why it listens on 127.0.0.1 and nowhere else. It is not the
runner for real students; that one lives in a locked-down pod.

    python3 tools/dev-server.py [port]
"""

import json
import os
import resource
import subprocess
import sys
import tempfile
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIST = ROOT / "dist"

COMPILE_SECONDS = 30
RUN_SECONDS = 5
MAX_SOURCE = 64 * 1024
MAX_OUTPUT = 64 * 1024
MEMORY = 512 * 1024 * 1024


def clip(data: bytes) -> str:
    text = data[:MAX_OUTPUT].decode("utf-8", "replace")
    if len(data) > MAX_OUTPUT:
        text += "\n(the rest was cut off)\n"
    return text


def limits():
    resource.setrlimit(resource.RLIMIT_AS, (MEMORY, MEMORY))
    resource.setrlimit(resource.RLIMIT_CPU, (RUN_SECONDS + 1, RUN_SECONDS + 1))


def run_rust(code: str, stdin: str = "", build_only: bool = False) -> dict:
    with tempfile.TemporaryDirectory(prefix="terakoya-") as work:
        (Path(work) / "main.rs").write_text(code)
        env = {"PATH": os.environ.get("PATH", ""), "HOME": os.environ.get("HOME", "")}
        for key in ("RUSTUP_HOME", "CARGO_HOME"):
            if key in os.environ:
                env[key] = os.environ[key]
        try:
            # `-A unused` keeps the compiler from remarking on names a beginner
            # has made but not used yet. Every other warning still shows.
            built = subprocess.run(
                ["rustc", "--edition", "2021", "--color", "never", "-A", "unused", "-o", "program", "main.rs"],
                cwd=work, env=env, capture_output=True, timeout=COMPILE_SECONDS,
            )
        except subprocess.TimeoutExpired:
            return {"stage": "compile", "ok": False, "timed_out": True, "stdout": "", "stderr": ""}
        if built.returncode != 0:
            return {"stage": "compile", "ok": False, "timed_out": False, "stdout": "", "stderr": clip(built.stderr)}
        if build_only:
            return {"stage": "compile", "ok": True, "timed_out": False, "stdout": "", "stderr": clip(built.stderr)}
        try:
            ran = subprocess.run(
                ["./program"], cwd=work, env={}, input=stdin.encode(), capture_output=True, timeout=RUN_SECONDS,
                preexec_fn=limits,
            )
        except subprocess.TimeoutExpired as stopped:
            return {
                "stage": "run", "ok": False, "timed_out": True,
                "stdout": clip(stopped.stdout or b""), "stderr": clip(stopped.stderr or b""),
            }
        return {
            "stage": "run", "ok": ran.returncode == 0, "timed_out": False,
            # Compiler warnings, if any, come before what the program wrote.
            "stdout": clip(ran.stdout), "stderr": clip(built.stderr + ran.stderr),
        }


class Handler(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(DIST), **kwargs)

    def end_headers(self):
        # Always hand out the newest build while pages are being written.
        self.send_header("Cache-Control", "no-store")
        super().end_headers()

    def reply(self, status: int, body: dict):
        data = json.dumps(body).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_POST(self):
        if self.path != "/api/run":
            return self.reply(404, {"error": "no such endpoint"})
        try:
            length = int(self.headers.get("Content-Length", "0"))
            if length > MAX_SOURCE * 2:
                return self.reply(413, {"error": "program too long"})
            request = json.loads(self.rfile.read(length))
            lang, code = request["lang"], request["code"]
            stdin = request.get("stdin", "")
            if not isinstance(code, str) or len(code) > MAX_SOURCE:
                raise ValueError("bad code")
            if not isinstance(stdin, str) or len(stdin) > MAX_SOURCE:
                raise ValueError("bad stdin")
        except (ValueError, KeyError, TypeError):
            return self.reply(400, {"error": "expected JSON with lang and code"})
        if lang != "rust":
            return self.reply(400, {"error": f"this server does not run {lang!r}"})
        self.reply(200, run_rust(code, stdin, request.get("build_only") is True))

    def log_message(self, fmt, *args):
        if self.command == "POST":
            super().log_message(fmt, *args)


def main():
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 8000
    if not DIST.is_dir():
        sys.exit("dist/ is missing: build the site first (see README.md)")
    server = ThreadingHTTPServer(("127.0.0.1", port), Handler)
    print(f"the terakoya is at http://localhost:{port}  (Ctrl+C to stop)")
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    main()
