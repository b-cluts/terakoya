// The Python brush: CPython, compiled to WebAssembly (Pyodide), running in a
// worker so that a program which never ends cannot freeze the page. The page
// stops a runaway program by ending this worker and starting a fresh one.
//
// In:   { id, code, name, stdin }
//         name   what the program is called in error messages
//         stdin  lines for the program to read, or nothing
// Out:  { type: "ready" }
//       { type: "failed", message }            Pyodide could not be loaded
//       { type: "out", id, stream, text }      stream is "stdout" or "stderr"
//       { type: "done", id, error, starved }   error is a traceback, or null;
//                                              starved: it asked for a line
//                                              of input and there was none

// A loop that prints without end would bury the page. Past this many lines
// the rest is dropped; the program itself is stopped by the page's time limit.
const MAX_LINES = 1000;

let current = null;
let lines = 0;
const emit = (stream) => (text) => {
  if (current === null || lines > MAX_LINES) return;
  lines += 1;
  if (lines > MAX_LINES) {
    text = `(It went on printing. Only the first ${MAX_LINES} lines are shown.)`;
    stream = "stderr";
  }
  self.postMessage({ type: "out", id: current, stream, text: text + "\n" });
};

let pyodide = null;
try {
  const base = new URL("../vendor/pyodide/", import.meta.url).href;
  const { loadPyodide } = await import(base + "pyodide.mjs");
  pyodide = await loadPyodide({ indexURL: base, stdout: emit("stdout"), stderr: emit("stderr") });
  self.postMessage({ type: "ready" });
} catch (err) {
  self.postMessage({ type: "failed", message: String(err && err.message ? err.message : err) });
}

self.onmessage = async ({ data }) => {
  if (!pyodide) return;
  const { id, code } = data;
  const name = data.name || "your page";
  const waiting = [...(data.stdin || [])];
  let starved = false;
  pyodide.setStdin({
    stdin: () => {
      if (waiting.length) return waiting.shift();
      starved = true;
      return null; // nothing more to read
    },
  });
  current = id;
  lines = 0;
  let error = null;
  // Each run starts from nothing, so one cell never depends on another.
  const globals = pyodide.globals.get("dict")();
  try {
    await pyodide.runPythonAsync(code, { globals, filename: name });
  } catch (err) {
    error = tidy(String(err && err.message ? err.message : err), name);
  } finally {
    globals.destroy();
  }
  current = null;
  self.postMessage({ type: "done", id, error, starved });
};

// A Pyodide traceback begins with frames from Pyodide's own machinery. A
// beginner should see only the part that is about their program.
function tidy(traceback, name) {
  const lines = traceback.trimEnd().split("\n");
  const first = lines.findIndex((line) => line.includes(`File "${name}"`));
  if (first === -1) return lines.join("\n");
  const head = lines[0].startsWith("Traceback") ? [lines[0]] : [];
  return [...head, ...lines.slice(first)].join("\n");
}
