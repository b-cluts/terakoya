// <tera-desk> — the practice desk: a small pretend terminal in the page.
//
// It is NOT a real shell. It keeps a pretend set of files in the page's own
// memory and understands a few dozen everyday commands, with pipes and
// redirection. Nothing typed here can reach the reader's real files. It
// exists so that a first meeting with a terminal can happen anywhere, with
// nothing to break; real desks come later, in a pod.
//
// Attribute:
//   name="files"     which desk to set up, read from assets/desks/<name>.json
//
//   {
//     "cwd":   "/home/student",
//     "files": { "/home/student/notes.txt": "some text\n",
//                "/home/student/copybook/": null },       a path ending in / is a folder
//     "goals": [ { "say": "Go into the copybook folder", "cwd": "/home/student/copybook" } ]
//   }
//
// A goal is met when ALL of the tests it names hold. Once met it stays met.
//   "cwd": path                 the reader is in that folder
//   "exists": path              a file or folder is there (end with / for a folder)
//   "missing": path             nothing is there
//   "contains": [path, text]    the file holds that text
//   "ran": "regex"              a command line matching this has been entered
//   "output": "regex"           the last command's output matches this
//
// Event:
//   desk-change       detail: { met: true } once every goal has been met
//
// Commands: see COMMANDS below, or type `help` at the desk.

import { runPython, runRust } from "./cell.js";
import { makeEditor } from "../editor/editor.js";

const HOME = "/home/student";

// ------------------------------------------------------------ pretend files

const dir = () => ({ kind: "dir", children: new Map() });
const file = (text = "", program = null) => ({ kind: "file", text, program });

function split(path) {
  return path.split("/").filter((part) => part !== "");
}

class Files {
  constructor(spec) {
    this.root = dir();
    this.mkdirs(HOME);
    for (const [path, text] of Object.entries(spec || {})) {
      if (path.endsWith("/")) this.mkdirs(path);
      else {
        this.mkdirs(path.slice(0, path.lastIndexOf("/")) || "/");
        this.parent(path).children.set(split(path).pop(), file(text));
      }
    }
  }

  mkdirs(path) {
    let node = this.root;
    for (const part of split(path)) {
      if (!node.children.has(part)) node.children.set(part, dir());
      node = node.children.get(part);
    }
  }

  // Turns what the reader typed into a full path from the root.
  resolve(cwd, typed) {
    let path = typed;
    if (path === "~" || path.startsWith("~/")) path = HOME + path.slice(1);
    const parts = path.startsWith("/") ? [] : split(cwd);
    for (const part of split(path)) {
      if (part === ".") continue;
      if (part === "..") parts.pop();
      else parts.push(part);
    }
    return "/" + parts.join("/");
  }

  get(path) {
    let node = this.root;
    for (const part of split(path)) {
      if (!node || node.kind !== "dir") return null;
      node = node.children.get(part);
    }
    return node || null;
  }

  parent(path) {
    const parts = split(path);
    parts.pop();
    const node = this.get("/" + parts.join("/"));
    return node && node.kind === "dir" ? node : null;
  }
}

const base = (path) => split(path).pop() || "/";
const tilde = (path) => (path === HOME ? "~" : path.startsWith(HOME + "/") ? "~" + path.slice(HOME.length) : path);

// ------------------------------------------------------------- command line

// Splits a line into words and the marks | > >> <. Quotes keep spaces in.
function tokens(line) {
  const out = [];
  let word = null;
  let quote = null;
  const push = () => {
    if (word !== null) out.push({ word });
    word = null;
  };
  for (let i = 0; i < line.length; i++) {
    const c = line[i];
    if (quote) {
      if (c === quote) quote = null;
      else word += c;
    } else if (c === '"' || c === "'") {
      quote = c;
      word = word ?? "";
    } else if (c === " " || c === "\t") {
      push();
    } else if (c === "|" || c === "<") {
      push();
      out.push({ mark: c });
    } else if (c === ">") {
      push();
      if (line[i + 1] === ">") {
        out.push({ mark: ">>" });
        i++;
      } else out.push({ mark: ">" });
    } else {
      word = (word ?? "") + c;
    }
  }
  if (quote) throw new Error(`a ${quote} was opened and never closed`);
  push();
  return out;
}

// Into stages joined by pipes, each with its words and any < or > files.
function parse(line) {
  const stages = [{ words: [] }];
  const list = tokens(line);
  for (let i = 0; i < list.length; i++) {
    const stage = stages[stages.length - 1];
    const token = list[i];
    if (token.word !== undefined) stage.words.push(token.word);
    else if (token.mark === "|") {
      if (!stage.words.length) throw new Error("there is nothing before the |");
      stages.push({ words: [] });
    } else {
      const target = list[++i];
      if (!target || target.word === undefined) throw new Error(`a file name should follow ${token.mark}`);
      if (token.mark === "<") stage.from = target.word;
      else {
        stage.to = target.word;
        stage.append = token.mark === ">>";
      }
    }
  }
  if (!stages[stages.length - 1].words.length) {
    throw new Error(stages.length > 1 ? "there is nothing after the |" : "no command was given");
  }
  return stages;
}

// --------------------------------------------------------------- commands
//
// A command is given (args, input, desk) and returns { out, err } as text,
// or a promise of them. `input` is what was piped or redirected in, or null.

const lines = (text) => (text === "" ? [] : text.replace(/\n$/, "").split("\n"));
const unlines = (list) => (list.length ? list.join("\n") + "\n" : "");

// Splits arguments into -flags and the rest.
function flags(args, known) {
  const set = new Set();
  const rest = [];
  let count = null;
  for (let i = 0; i < args.length; i++) {
    const arg = args[i];
    if (/^-\d+$/.test(arg)) count = Number(arg.slice(1));
    else if (arg === "-n" && known.includes("N")) count = Number(args[++i]);
    else if (/^-[a-zA-Z]+$/.test(arg) && [...arg.slice(1)].every((f) => known.includes(f))) {
      for (const f of arg.slice(1)) set.add(f);
    } else rest.push(arg);
  }
  return { set, rest, count };
}

// The text a filter command works on: the named files, or what was piped in.
function gather(name, paths, input, desk) {
  if (!paths.length) {
    if (input === null) return { err: `${name}: give it a file name, or pipe something into it\n` };
    return { text: input };
  }
  let text = "";
  for (const path of paths) {
    const node = desk.files.get(desk.files.resolve(desk.cwd, path));
    if (!node) return { err: `${name}: ${path}: No such file or directory\n` };
    if (node.kind === "dir") return { err: `${name}: ${path}: Is a directory\n` };
    if (node.program) return { err: `${name}: ${path}: this is a program for the machine, not text for reading\n` };
    text += node.text;
  }
  return { text };
}

const COMMANDS = {
  help: () => ({
    out:
      "This is a practice desk. The commands it knows:\n\n" +
      "  looking     pwd  ls  cat  head  tail  wc  grep  sort\n" +
      "  moving      cd\n" +
      "  making      mkdir  touch  echo  cp  mv  edit\n" +
      "  removing    rm  rmdir\n" +
      "  programs    python3  rustc  ./name\n" +
      "  the desk    clear  history  whoami  date  help\n\n" +
      "  cmd > file    put the output in a file      cmd >> file   add it to the end\n" +
      "  cmd < file    read from a file              cmd | cmd     hand the output on\n",
  }),

  whoami: () => ({ out: "student\n" }),
  date: () => ({ out: new Date().toString() + "\n" }),
  pwd: (args, input, desk) => ({ out: desk.cwd + "\n" }),
  echo: (args) => ({ out: args.join(" ") + "\n" }),
  history: (args, input, desk) => ({ out: unlines(desk.history.map((line, i) => `${String(i + 1).padStart(4)}  ${line}`)) }),

  cd(args, input, desk) {
    const path = desk.files.resolve(desk.cwd, args[0] ?? "~");
    const node = desk.files.get(path);
    if (!node) return { err: `cd: ${args[0]}: No such file or directory\n` };
    if (node.kind !== "dir") return { err: `cd: ${args[0]}: Not a directory\n` };
    desk.cwd = path;
    return {};
  },

  ls(args, input, desk) {
    const { set, rest } = flags(args, ["a", "l"]);
    const targets = rest.length ? rest : ["."];
    let out = "";
    for (const target of targets) {
      const node = desk.files.get(desk.files.resolve(desk.cwd, target));
      if (!node) return { out, err: `ls: cannot access '${target}': No such file or directory\n` };
      if (node.kind === "file") {
        out += target + "\n";
        continue;
      }
      const names = [...node.children.keys()].filter((name) => set.has("a") || !name.startsWith(".")).sort();
      if (targets.length > 1) out += `${target}:\n`;
      out += unlines(names.map((name) => (node.children.get(name).kind === "dir" ? name + "/" : name)));
    }
    return { out };
  },

  mkdir(args, input, desk) {
    if (!args.length) return { err: "mkdir: give the new folder a name\n" };
    for (const arg of args) {
      const path = desk.files.resolve(desk.cwd, arg);
      const parent = desk.files.parent(path);
      if (!parent) return { err: `mkdir: cannot create directory '${arg}': No such file or directory\n` };
      if (parent.children.has(base(path))) return { err: `mkdir: cannot create directory '${arg}': File exists\n` };
      parent.children.set(base(path), dir());
    }
    return {};
  },

  rmdir(args, input, desk) {
    if (!args.length) return { err: "rmdir: name the folder to remove\n" };
    for (const arg of args) {
      const path = desk.files.resolve(desk.cwd, arg);
      const node = desk.files.get(path);
      if (!node) return { err: `rmdir: failed to remove '${arg}': No such file or directory\n` };
      if (node.kind !== "dir") return { err: `rmdir: failed to remove '${arg}': Not a directory\n` };
      if (node.children.size) return { err: `rmdir: failed to remove '${arg}': Directory not empty\n` };
      if (desk.cwd === path || desk.cwd.startsWith(path + "/")) return { err: `rmdir: '${arg}': you are standing in it\n` };
      desk.files.parent(path).children.delete(base(path));
    }
    return {};
  },

  touch(args, input, desk) {
    if (!args.length) return { err: "touch: give the file a name\n" };
    for (const arg of args) {
      const path = desk.files.resolve(desk.cwd, arg);
      const parent = desk.files.parent(path);
      if (!parent) return { err: `touch: cannot touch '${arg}': No such file or directory\n` };
      if (!parent.children.has(base(path))) parent.children.set(base(path), file());
    }
    return {};
  },

  rm(args, input, desk) {
    const { set, rest } = flags(args, ["r", "f"]);
    if (!rest.length) return { err: "rm: name the file to remove\n" };
    for (const arg of rest) {
      const path = desk.files.resolve(desk.cwd, arg);
      const node = desk.files.get(path);
      if (!node) return { err: `rm: cannot remove '${arg}': No such file or directory\n` };
      if (node.kind === "dir" && !set.has("r")) return { err: `rm: cannot remove '${arg}': Is a directory\n` };
      if (path === "/" || path === HOME) return { err: `rm: '${arg}': the practice desk will not remove that\n` };
      if (desk.cwd === path || desk.cwd.startsWith(path + "/")) return { err: `rm: '${arg}': you are standing in it\n` };
      desk.files.parent(path).children.delete(base(path));
    }
    return {};
  },

  cp: (args, input, desk) => transfer("cp", args, desk, false),
  mv: (args, input, desk) => transfer("mv", args, desk, true),

  cat(args, input, desk) {
    const got = gather("cat", args, input, desk);
    return got.err ? got : { out: got.text };
  },

  head(args, input, desk) {
    const { rest, count } = flags(args, ["N"]);
    const got = gather("head", rest, input, desk);
    return got.err ? got : { out: unlines(lines(got.text).slice(0, count ?? 10)) };
  },

  tail(args, input, desk) {
    const { rest, count } = flags(args, ["N"]);
    const got = gather("tail", rest, input, desk);
    return got.err ? got : { out: unlines(lines(got.text).slice(-(count ?? 10))) };
  },

  wc(args, input, desk) {
    const { set, rest } = flags(args, ["l", "w", "c"]);
    const got = gather("wc", rest, input, desk);
    if (got.err) return got;
    const counts = {
      l: lines(got.text).length,
      w: got.text.split(/\s+/).filter(Boolean).length,
      c: new TextEncoder().encode(got.text).length,
    };
    const wanted = set.size ? ["l", "w", "c"].filter((f) => set.has(f)) : ["l", "w", "c"];
    const label = rest.length === 1 ? " " + rest[0] : "";
    return { out: wanted.map((f) => counts[f]).join(" ") + label + "\n" };
  },

  sort(args, input, desk) {
    const { set, rest } = flags(args, ["r", "n"]);
    const got = gather("sort", rest, input, desk);
    if (got.err) return got;
    const sorted = lines(got.text).sort(
      set.has("n") ? (a, b) => (parseFloat(a) || 0) - (parseFloat(b) || 0) : (a, b) => (a < b ? -1 : a > b ? 1 : 0),
    );
    if (set.has("r")) sorted.reverse();
    return { out: unlines(sorted) };
  },

  grep(args, input, desk) {
    const { set, rest } = flags(args, ["i", "v", "c"]);
    if (!rest.length) return { err: "grep: say what to look for: grep word file\n" };
    const [wanted, ...paths] = rest;
    const got = gather("grep", paths, input, desk);
    if (got.err) return got;
    const fold = (text) => (set.has("i") ? text.toLowerCase() : text);
    const found = lines(got.text).filter((line) => fold(line).includes(fold(wanted)) !== set.has("v"));
    return { out: set.has("c") ? found.length + "\n" : unlines(found) };
  },

  async python3(args, input, desk, stage) {
    if (!args.length) return { err: "python3: the practice desk can only run a file: python3 name.py\n" };
    const got = gather("python3", [args[0]], null, desk);
    if (got.err) return got;
    return desk.runPython(args[0], got.text, input, stage);
  },

  async rustc(args, input, desk) {
    if (!args.length) return { err: "rustc: name the file to compile: rustc name.rs\n" };
    const got = gather("rustc", [args[0]], null, desk);
    if (got.err) return got;
    if (!args[0].endsWith(".rs")) return { err: `rustc: ${args[0]}: a Rust file's name ends in .rs\n` };
    let err = "";
    const ok = await runRust(
      got.text,
      { status() {}, write: (stream, text) => (err += text), problem: (text) => (err += text + "\n") },
      { buildOnly: true },
    );
    if (!ok) return { err };
    const path = desk.files.resolve(desk.cwd, args[0]).replace(/\.rs$/, "");
    desk.files.parent(path).children.set(base(path), file("", got.text));
    return { err };
  },
};

function transfer(name, args, desk, move) {
  const { set, rest } = flags(args, ["r"]);
  if (rest.length !== 2) return { err: `${name}: give two names: ${name} from to\n` };
  const [from, to] = rest.map((arg) => desk.files.resolve(desk.cwd, arg));
  const node = desk.files.get(from);
  if (!node) return { err: `${name}: cannot stat '${rest[0]}': No such file or directory\n` };
  if (node.kind === "dir" && !move && !set.has("r")) return { err: `cp: -r not specified; omitting directory '${rest[0]}'\n` };
  const target = desk.files.get(to);
  const into = target && target.kind === "dir" ? to + "/" + base(from) : to;
  if (into === from) return { err: `${name}: '${rest[0]}' and '${rest[1]}' are the same file\n` };
  if (node.kind === "dir" && (into + "/").startsWith(from + "/")) return { err: `${name}: cannot put a folder inside itself\n` };
  const parent = desk.files.parent(into);
  if (!parent) return { err: `${name}: cannot create '${rest[1]}': No such file or directory\n` };
  const copy = (n) =>
    n.kind === "file" ? file(n.text, n.program) : { kind: "dir", children: new Map([...n.children].map(([k, v]) => [k, copy(v)])) };
  parent.children.set(base(into), move ? node : copy(node));
  if (move) {
    desk.files.parent(from).children.delete(base(from));
    if (desk.cwd === from || desk.cwd.startsWith(from + "/")) desk.cwd = into + desk.cwd.slice(from.length);
  }
  return {};
}

// ------------------------------------------------------------- the element

const escapeHtml = (text) =>
  text.replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);

class TeraDesk extends HTMLElement {
  #spec = null;
  #parts = {};
  #met = [];
  #draft = null; // the editor of the open `edit` box
  #lines = [];
  #busy = false;
  #asking = null;
  #recall = 0;
  #last = "";

  async connectedCallback() {
    if (this.#spec) return;
    const name = this.getAttribute("name") || "";
    this.classList.add("tera-desk");
    try {
      const response = await fetch(new URL(`../desks/${name}.json`, import.meta.url));
      if (!response.ok) throw new Error(`${response.status}`);
      this.#spec = await response.json();
    } catch (err) {
      this.textContent = `This practice desk (${name}) could not be set up.`;
      return;
    }
    this.#build();
    this.#reset();
  }

  #build() {
    const goals = this.#spec.goals || [];
    this.innerHTML = `
      <div class="bar"><span class="title">practice desk</span>
        <button type="button" class="restart">Start again</button></div>
      <div class="screen" tabindex="-1">
        <div class="scroll" role="log" aria-live="polite"></div>
        <label class="line"><span class="prompt"></span><input type="text" autocomplete="off" autocapitalize="off"
          autocorrect="off" spellcheck="false" aria-label="Type a command and press Enter"></label>
      </div>
      <form class="editor" hidden>
        <p class="editing"></p>
        <div class="text"></div>
        <div class="buttons"><button type="submit" class="save">Save</button>
          <button type="button" class="cancel">Leave without saving</button></div>
      </form>
      ${goals.length ? `<ul class="goals">${goals.map((g) => `<li>${escapeHtml(g.say)}</li>`).join("")}</ul>` : ""}`;
    const find = (selector) => this.querySelector(selector);
    this.#parts = {
      screen: find(".screen"),
      scroll: find(".scroll"),
      prompt: find(".prompt"),
      input: find("input"),
      editor: find(".editor"),
      editing: find(".editing"),
      text: find(".text"),
      goals: [...this.querySelectorAll(".goals li")],
    };
    const p = this.#parts;
    find(".restart").addEventListener("click", () => {
      this.#reset();
      p.input.focus();
    });
    p.screen.addEventListener("click", () => {
      if (!String(getSelection())) p.input.focus();
    });
    p.input.addEventListener("keydown", (event) => this.#key(event));
    p.editor.addEventListener("submit", (event) => {
      event.preventDefault();
      this.#closeEditor(true);
    });
    find(".cancel").addEventListener("click", () => this.#closeEditor(false));
  }

  #reset() {
    this.files = new Files(this.#spec.files);
    this.cwd = this.#spec.cwd || HOME;
    this.history = [];
    this.#lines = [];
    this.#met = (this.#spec.goals || []).map(() => false);
    this.#busy = false;
    this.#asking = null;
    this.#last = "";
    this.#parts.scroll.replaceChildren();
    this.#parts.editor.hidden = true;
    this.#parts.input.value = "";
    this.#parts.input.disabled = false;
    this.#prompt();
    this.#goals();
  }

  #prompt() {
    this.#parts.prompt.textContent = this.#asking ? "" : `student@terakoya:${tilde(this.cwd)}$ `;
  }

  #print(text, className = "") {
    if (!text) return;
    const span = document.createElement("span");
    span.className = className;
    span.textContent = text;
    this.#parts.scroll.append(span);
    this.#parts.screen.scrollTop = this.#parts.screen.scrollHeight;
  }

  // Runs one command line, as if typed. Resolves when it has finished.
  async enter(line) {
    this.#print(this.#parts.prompt.textContent + line + "\n", "typed");
    if (line.trim()) {
      this.history.push(line);
      this.#lines.push(line);
      this.#busy = true;
      this.#last = await this.#run(line);
      this.#busy = false;
    }
    this.#recall = this.history.length;
    this.#prompt();
    this.#goals();
  }

  async #run(line) {
    let stages;
    try {
      stages = parse(line);
    } catch (err) {
      this.#print(`the desk could not read that: ${err.message}\n`, "err");
      return "";
    }
    let piped = null;
    let shown = "";
    for (let i = 0; i < stages.length; i++) {
      const stage = stages[i];
      const last = i === stages.length - 1;
      let words;
      try {
        words = this.#expand(stage.words);
      } catch (err) {
        this.#print(err.message + "\n", "err");
        return shown;
      }
      const [name, ...args] = words;
      let input = piped;
      if (stage.from !== undefined) {
        const got = gather(name, [stage.from], null, this);
        if (got.err) {
          this.#print(got.err, "err");
          return shown;
        }
        input = got.text;
      }
      const where = { first: i === 0, last: last && stage.to === undefined };
      // As a real shell does, > empties its file before the command starts.
      let target = null;
      if (stage.to !== undefined) {
        const path = this.files.resolve(this.cwd, stage.to);
        const parent = this.files.parent(path);
        const there = this.files.get(path);
        if (!parent || (there && there.kind === "dir")) {
          this.#print(`cannot write to '${stage.to}'\n`, "err");
          return shown;
        }
        target = stage.append && there ? there : file();
        parent.children.set(base(path), target);
      }
      let result;
      if (name === "clear") {
        this.#parts.scroll.replaceChildren();
        result = {};
      } else if (name === "edit") {
        result = this.#openEditor(args);
      } else if (name.includes("/")) {
        result = await this.#program(name, input);
      } else if (COMMANDS[name]) {
        result = await COMMANDS[name](args, input, this, where);
      } else {
        result = { err: `${name}: command not found\n` };
      }
      if (result.err) this.#print(result.err, "err");
      const out = result.out || "";
      if (target) {
        target.text += out;
        target.program = null;
        piped = "";
      } else if (last) {
        if (!result.printed) this.#print(out);
        shown += out;
      } else {
        piped = out;
      }
    }
    return shown;
  }

  // A * in a word stands for any run of letters in a file name here.
  #expand(words) {
    return words.flatMap((word, i) => {
      if (i === 0 || !word.includes("*") || word.includes("/")) return [word];
      const pattern = new RegExp("^" + word.split("*").map((s) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join(".*") + "$");
      const here = this.files.get(this.cwd);
      const names = [...here.children.keys()].filter((name) => !name.startsWith(".") && pattern.test(name)).sort();
      if (!names.length) throw new Error(`nothing here is called ${word}`);
      return names;
    });
  }

  async #program(name, input) {
    const node = this.files.get(this.files.resolve(this.cwd, name));
    if (!node) return { err: `${name}: No such file or directory\n` };
    if (node.kind === "dir") return { err: `${name}: Is a directory\n` };
    if (!node.program) return { err: `${name}: Permission denied (this file is text, not a program the machine can run)\n` };
    let out = "";
    let err = "";
    await runRust(
      node.program,
      {
        status() {},
        write: (stream, text) => (stream === "stdout" ? (out += text) : (err += text)),
        problem: (text) => (err += text + "\n"),
      },
      { stdin: input || "" },
    );
    return { out, err };
  }

  // Runs a Python file. If nothing was piped in and the program asks for a
  // line, the reader is asked for it, and the program is run again from the
  // top with what has been typed so far. What it already printed is not
  // shown twice. (A real terminal simply waits; a page cannot.)
  async runPython(name, code, input, where) {
    const interactive = input === null && where.first && where.last;
    const given = input === null ? [] : lines(input);
    let shown = 0;
    for (;;) {
      let out = "";
      let err = "";
      const { starved } = await runPython(
        code,
        { status() {}, write: (stream, text) => (stream === "stdout" ? (out += text) : (err += text)), problem: (text) => (err += text + "\n") },
        { name, stdin: given, ask: interactive },
      );
      if (!interactive) return { out, err };
      this.#print(out.slice(shown));
      shown = out.length;
      if (!starved || err) {
        return { out, err, printed: true };
      }
      given.push(await this.#ask());
    }
  }

  #ask() {
    return new Promise((resolve) => {
      this.#asking = resolve;
      this.#prompt();
      this.#parts.input.focus();
    });
  }

  #openEditor(args) {
    if (args.length !== 1) return { err: "edit: name one file: edit name.txt\n" };
    const path = this.files.resolve(this.cwd, args[0]);
    const node = this.files.get(path);
    if (node && node.kind === "dir") return { err: `edit: ${args[0]}: Is a directory\n` };
    if (node && node.program) return { err: `edit: ${args[0]}: this is a program for the machine, not text\n` };
    if (!this.files.parent(path)) return { err: `edit: ${args[0]}: No such file or directory\n` };
    const p = this.#parts;
    p.editing.textContent = `editing ${tilde(path)}`;
    // A new editor each time, since the colours depend on the file's ending.
    this.#draft?.view.destroy();
    this.#draft = makeEditor({
      parent: p.text,
      lang: { py: "python", rs: "rust" }[path.split(".").pop()],
      doc: node ? node.text : "",
      label: "The file's contents",
    });
    p.editor.dataset.path = path;
    p.editor.hidden = false;
    p.input.disabled = true;
    setTimeout(() => this.#draft.focus());
    return {};
  }

  #closeEditor(save) {
    const p = this.#parts;
    if (save) {
      const path = p.editor.dataset.path;
      let text = this.#draft.value;
      if (text && !text.endsWith("\n")) text += "\n";
      this.files.parent(path).children.set(base(path), file(text));
      this.#print(`saved ${tilde(path)}\n`, "note");
    } else this.#print("left without saving\n", "note");
    p.editor.hidden = true;
    p.input.disabled = false;
    p.input.focus();
    this.#goals();
  }

  #key(event) {
    const input = this.#parts.input;
    if (event.key === "Enter") {
      event.preventDefault();
      const line = input.value;
      input.value = "";
      if (this.#asking) {
        const answer = this.#asking;
        this.#asking = null;
        this.#print(line + "\n", "typed");
        answer(line);
      } else if (!this.#busy) this.enter(line);
    } else if (event.key === "ArrowUp" || event.key === "ArrowDown") {
      if (this.#asking || !this.history.length) return;
      event.preventDefault();
      this.#recall = Math.min(this.history.length, Math.max(0, this.#recall + (event.key === "ArrowUp" ? -1 : 1)));
      input.value = this.history[this.#recall] ?? "";
    } else if (event.key === "Tab" && input.value && !this.#asking) {
      // Finish a file name. With nothing to finish, Tab moves on as usual.
      const start = input.value.lastIndexOf(" ") + 1;
      const partial = input.value.slice(start);
      const cut = partial.lastIndexOf("/") + 1;
      const folder = this.files.get(this.files.resolve(this.cwd, partial.slice(0, cut) || "."));
      if (!folder || folder.kind !== "dir") return;
      const matches = [...folder.children.keys()].filter((name) => name.startsWith(partial.slice(cut))).sort();
      if (!matches.length) return;
      event.preventDefault();
      if (matches.length === 1) {
        const node = folder.children.get(matches[0]);
        input.value = input.value.slice(0, start) + partial.slice(0, cut) + matches[0] + (node.kind === "dir" ? "/" : " ");
      } else {
        let common = matches[0];
        for (const name of matches) while (!name.startsWith(common)) common = common.slice(0, -1);
        input.value = input.value.slice(0, start) + partial.slice(0, cut) + common;
        this.#print(matches.join("  ") + "\n", "note");
      }
    }
  }

  #goals() {
    const goals = this.#spec.goals || [];
    goals.forEach((goal, i) => {
      if (!this.#met[i]) this.#met[i] = this.#holds(goal);
      this.#parts.goals[i].classList.toggle("met", this.#met[i]);
    });
    const all = goals.length > 0 && this.#met.every(Boolean);
    this.classList.toggle("met", all);
    this.dispatchEvent(new CustomEvent("desk-change", { bubbles: true, detail: { met: all } }));
  }

  #holds(goal) {
    const node = (path) => this.files.get(path.replace(/\/$/, "") || "/");
    if (goal.cwd !== undefined && this.cwd !== goal.cwd) return false;
    if (goal.exists !== undefined) {
      const found = node(goal.exists);
      if (!found || (goal.exists.endsWith("/") && found.kind !== "dir")) return false;
    }
    if (goal.missing !== undefined && node(goal.missing)) return false;
    if (goal.contains !== undefined) {
      const found = node(goal.contains[0]);
      if (!found || found.kind !== "file" || !found.text.includes(goal.contains[1])) return false;
    }
    if (goal.ran !== undefined && !this.#lines.some((line) => new RegExp(goal.ran).test(line))) return false;
    if (goal.output !== undefined && !new RegExp(goal.output).test(this.#last)) return false;
    return true;
  }

  // For the browser test: the text in the open `edit` box.
  set draft(text) {
    this.#draft.value = text;
  }

  // For the browser test: what is on the screen, and which goals are met.
  get screen() {
    return this.#parts.scroll.textContent;
  }

  get met() {
    return [...this.#met];
  }
}

customElements.define("tera-desk", TeraDesk);
