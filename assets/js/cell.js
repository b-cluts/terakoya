// Code cells — a small place to write a program and run it.
//
// In a page's markdown, a cell is a fenced code block whose language ends in
// `-cell`:
//
//     ```python-cell
//     age = 12
//     print(age)
//     ```
//
// An empty block makes an empty cell for the student to fill. A plain
// ```python block stays an ordinary, read-only listing.
//
// Python runs in the reader's own browser (see py-worker.js). Rust cannot, so
// a Rust cell sends its program to the terakoya's server at `api/run`, which
// compiles and runs it and sends back what it printed.

const BRUSHES = {
  python: { name: "Python", run: (code, io) => runPython(code, io) },
  rust: { name: "Rust", run: (code, io) => runRust(code, io) },
};

const PYTHON_LIMIT_MS = 10_000;
const RUST_LIMIT_MS = 40_000;

// ------------------------------------------------------------------ Python

let py = null; // { worker, ready, jobs: Map<id, job> }
let nextJob = 0;

function pythonWorker() {
  if (py) return py;
  const worker = new Worker(new URL("./py-worker.js", import.meta.url), { type: "module" });
  const jobs = new Map();
  const ready = new Promise((resolve, reject) => {
    worker.addEventListener("message", ({ data }) => {
      if (data.type === "ready") resolve();
      else if (data.type === "failed") reject(new Error(data.message));
      else if (data.type === "out") jobs.get(data.id)?.write(data.stream, data.text);
      else if (data.type === "done") {
        jobs.get(data.id)?.finish(data.error, data.starved);
        jobs.delete(data.id);
      }
    });
    worker.addEventListener("error", (event) => reject(new Error(event.message || "the worker would not start")));
  });
  py = { worker, ready, jobs };
  return py;
}

// `options.name` is what the program is called in error messages, and
// `options.stdin` is a list of lines for it to read. Resolves with
// { starved }: true if the program asked for a line and there was none left.
export async function runPython(code, io, options = {}) {
  const session = pythonWorker();
  io.status("Getting the Python brush ready. The first time takes a few seconds.");
  try {
    await session.ready;
  } catch (err) {
    py = null;
    io.problem(
      "The Python brush could not be loaded, so this cell cannot run here.\n" +
        "(If you are building the site yourself: run tools/fetch-vendor.sh, then build again.)\n\n" +
        err.message,
    );
    io.absent?.();
    return { starved: false };
  }
  io.status("Running.");
  return new Promise((resolve) => {
    const id = nextJob++;
    const timer = setTimeout(() => {
      // The program is still going. End the worker; the next run starts a new one.
      session.worker.terminate();
      py = null;
      io.problem(
        `Stopped after ${PYTHON_LIMIT_MS / 1000} seconds.\n` +
          "The program had not finished. It may be going round and round without end.",
      );
      resolve({ starved: false });
    }, PYTHON_LIMIT_MS);
    session.jobs.set(id, {
      write: io.write,
      finish(error, starved) {
        clearTimeout(timer);
        // A program that ran out of input is not at fault if more can be asked for.
        if (error && !(starved && options.ask)) io.write("stderr", error + "\n");
        resolve({ starved: Boolean(starved) });
      },
    });
    session.worker.postMessage({ id, code, name: options.name, stdin: options.stdin });
  });
}

// ------------------------------------------------------------------ Rust

// `options.stdin` is text for the program to read. `options.buildOnly`
// compiles without running. Resolves with true if all went well.
export async function runRust(code, io, options = {}) {
  io.status("Sending your program to be compiled.");
  let result;
  try {
    const response = await fetch(new URL("../../api/run", import.meta.url), {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ lang: "rust", code, stdin: options.stdin || "", build_only: Boolean(options.buildOnly) }),
      signal: AbortSignal.timeout(RUST_LIMIT_MS),
    });
    if (!response.ok) throw new Error(`the server answered ${response.status}`);
    result = await response.json();
  } catch (err) {
    io.problem(
      "The Rust brush needs the terakoya's server, and it did not answer.\n" +
        "This copy of the school may be running without one.\n\n" +
        err.message,
    );
    io.absent?.();
    return false;
  }
  if (result.stdout) io.write("stdout", result.stdout);
  if (result.stderr) io.write("stderr", result.stderr);
  if (result.timed_out) {
    io.problem(
      result.stage === "compile"
        ? "Stopped: the compiler took too long."
        : "Stopped: the program had not finished. It may be going round and round without end.",
    );
  }
  return Boolean(result.ok);
}

// ------------------------------------------------------------------ the cell

function build(block) {
  const lang = [...block.classList].map((c) => /^language-(\w+)-cell$/.exec(c)?.[1]).find(Boolean);
  const brush = BRUSHES[lang];
  if (!brush) return;

  const model = block.textContent.replace(/\n$/, "");
  const cell = el("div", "tera-cell");
  cell.dataset.lang = lang;
  // For the copybook: what the box held to begin with, and whether that was
  // nothing but the empty frame a Rust program needs.
  cell.model = model;
  cell.blank = /^(fn main\(\) \{\s*\})?$/.test(model.trim());

  const bar = el("div", "bar");
  const label = el("span", "lang", brush.name);
  const run = el("button", "run", "Run");
  run.type = "button";
  run.title = "Run (Ctrl+Enter)";
  const reset = el("button", "reset", model ? "Put it back" : "Clear");
  reset.type = "button";
  bar.append(label, run, reset);

  const editor = el("textarea", "editor");
  editor.value = model;
  editor.spellcheck = false;
  editor.autocapitalize = "off";
  editor.autocomplete = "off";
  editor.setAttribute("aria-label", `${brush.name} program`);
  const fit = () => {
    editor.rows = Math.max(3, editor.value.split("\n").length + 1);
  };
  fit();

  const status = el("p", "status");
  status.setAttribute("role", "status");
  const out = el("pre", "out");
  out.hidden = true;

  let busy = false;
  const go = async () => {
    if (busy) return;
    busy = true;
    run.disabled = true;
    out.replaceChildren();
    out.hidden = true;
    let printed = false;
    let failed = false;
    let absent = false;
    const add = (className, text) => {
      out.hidden = false;
      // Join onto the last piece if it is the same kind, to keep the DOM small.
      const last = out.lastElementChild;
      if (last && last.className === className) last.textContent += text;
      else out.append(el("span", className, text));
    };
    await brush.run(editor.value, {
      status: (text) => (status.textContent = text),
      write(stream, text) {
        printed = true;
        if (stream === "stderr") failed = true;
        add(stream, text);
      },
      problem(text) {
        failed = true;
        add("problem", text + "\n");
      },
      // The brush itself could not be reached, so nothing was run at all.
      absent() {
        absent = true;
      },
    });
    status.textContent = failed
      ? "The machine has something to tell you. Read it slowly."
      : printed
        ? ""
        : "It ran, and printed nothing.";
    cell.classList.toggle("failed", failed);
    run.disabled = false;
    busy = false;
    cell.dispatchEvent(
      new CustomEvent("cell-run", { bubbles: true, detail: { ran: !absent, failed, code: editor.value } }),
    );
  };

  run.addEventListener("click", go);
  reset.addEventListener("click", () => {
    editor.value = model;
    fit();
    out.replaceChildren();
    out.hidden = true;
    status.textContent = "";
    cell.classList.remove("failed");
    cell.dispatchEvent(new CustomEvent("cell-reset", { bubbles: true }));
    editor.focus();
  });
  editor.addEventListener("input", fit);

  // Tab indents, as programmers expect. So that the keyboard is never trapped
  // in the box, pressing Escape first lets the next Tab move on as usual.
  let escaped = false;
  editor.addEventListener("keydown", (event) => {
    if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) {
      event.preventDefault();
      go();
    } else if (event.key === "Escape") {
      escaped = true;
      return;
    } else if (event.key === "Tab" && !escaped && !event.shiftKey && !event.altKey && !event.ctrlKey) {
      event.preventDefault();
      editor.setRangeText("    ", editor.selectionStart, editor.selectionEnd, "end");
      fit();
    }
    escaped = false;
  });

  cell.append(bar, editor, status, out);
  block.closest("pre").replaceWith(cell);
}

function el(tag, className, text) {
  const node = document.createElement(tag);
  node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

for (const block of document.querySelectorAll('pre > code[class*="-cell"]')) build(block);
