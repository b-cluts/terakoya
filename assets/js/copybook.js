// The copybook — the student's own record of pages practised.
//
// A page is FILLED, never graded. It is filled when each piece of practice in
// its "your copy" and "your variation" steps has been done:
//
//   an empty code box     a program was written in it and ran without trouble
//   a code box with a program in it
//                         the program was run (whatever came of it: some are
//                         there to show an error)
//   a code box with a rule (see cell.js)
//                         a program was run that meets the rule, which is
//                         what the page asked for
//   a soroban with a goal the goal was reached
//   a soroban without one, or a letters box
//                         it was used
//   a practice desk       every goal on its list was met (desks count
//                         wherever they sit on the page)
//
// What the student wrote in a code box is kept too, and put back when they
// return, so the copybook holds their own strokes and not only a tally.
//
// Where it is kept: this browser's localStorage, under "copybook". Nothing
// here is witnessed by anyone but the student's own browser, so it must not
// be read as proof of anything. A `page-filled` event is raised on `document`
// (detail: { page, brush, at }) when a page is filled.
//
//   { "v": 1,
//     "pages": { "names/naming.python": {
//         "done":    { "t0": true },          tasks done, by position on the page
//         "writing": { "t0": "age = 12\n" },  what the student left in a box
//         "filled":  "2026-11-28T10:00:00Z"   set once, and kept
//     } } }
//
// A page's id is its address without `.html`. Pages written per brush have
// the brush in their id, so progress is kept for each language separately.
//
// THE LEDGER. If the site is served by the terakoya's own server, the script
// also tells it which pages are begun and filled (never what was written), so
// that the shihan can see how each student is getting on. The copybook is
// known to the server by a long random id made up here, kept under
// "copybook-id", and by whatever name the student writes on the cover of
// copybook.html. On a plain file server none of this happens and nothing is
// sent anywhere.
//
// On every page this script also marks links that carry `data-page` as
// filled or begun, and fills in the counts on the copybook page itself.

const KEY = "copybook";

function load() {
  try {
    const book = JSON.parse(localStorage.getItem(KEY));
    if (book && book.v === 1 && book.pages) return book;
  } catch {
    // No storage, or something else's writing in it: begin a clean book.
  }
  return { v: 1, pages: {} };
}

function save(book) {
  try {
    localStorage.setItem(KEY, JSON.stringify(book));
    return true;
  } catch {
    return false;
  }
}

// ---------------------------------------------------------------- the ledger

const API = new URL("../../api/copybook/", import.meta.url);

function stored(key) {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}

function store(key, value) {
  try {
    localStorage.setItem(key, value);
  } catch {
    // Then it is forgotten, and asked or sent again next time.
  }
}

function copybookId() {
  let id = stored("copybook-id");
  if (!id) {
    // getRandomValues, not randomUUID: the school may be served over plain
    // http on a local network, where randomUUID does not exist.
    id = Array.from(crypto.getRandomValues(new Uint8Array(16)), (b) => b.toString(16).padStart(2, "0")).join("");
    store("copybook-id", id);
  }
  return id;
}

// Is there a ledger to report to? Asked once per visit. Resolves with
// { fixed, name } or null.
let asked = null;
function ledger() {
  asked ||= fetch(new URL("whoami", API), { headers: { "X-Copybook-Id": copybookId() } })
    .then((response) => (response.ok ? response.json() : null))
    .then((found) => (found && found.ledger ? found : null))
    .catch(() => null);
  return asked;
}

// Sends whatever the ledger has not been told yet. Safe to call at any time:
// the server keeps one line for each thing, however often it hears it.
async function report(name) {
  if (!(await ledger())) return false;
  const sent = new Set(JSON.parse(stored("copybook-sent") || "[]"));
  const events = [];
  for (const [page, state] of Object.entries(load().pages)) {
    if (state.filled) events.push({ kind: "page_filled", page, at: state.filled });
    else if (Object.keys(state.done || {}).length) events.push({ kind: "page_begun", page });
  }
  const fresh = events.filter((e) => !sent.has(`${e.kind} ${e.page}`));
  if (!fresh.length && name === undefined) return true;
  try {
    const response = await fetch(new URL("events", API), {
      method: "POST",
      headers: { "Content-Type": "application/json", "X-Copybook-Id": copybookId() },
      body: JSON.stringify({ name, events: fresh }),
      // So that a report begun as the reader leaves the page still arrives.
      keepalive: true,
    });
    if (!response.ok || !(await response.json()).ok) return false;
  } catch {
    return false; // It will be sent with the next report.
  }
  for (const e of fresh) sent.add(`${e.kind} ${e.page}`);
  store("copybook-sent", JSON.stringify([...sent]));
  return true;
}

// The cover of the copybook: whose it is.
async function cover(section) {
  const found = await ledger();
  if (!found) return;
  section.hidden = false;
  document.querySelector(".ledger-note").hidden = false;
  // Is a letter of introduction due? The ledger decides, not this browser.
  fetch(new URL("letter", API), { headers: { "X-Copybook-Id": copybookId() } })
    .then((response) => (response.ok ? response.json() : null))
    .then((found) => {
      if (found?.letters?.some((letter) => letter.due)) document.querySelector(".letter-due").hidden = false;
    })
    .catch(() => {});
  if (found.fixed) {
    section.querySelector(".cover-name").textContent = found.name || "you";
    section.querySelector(".cover-fixed").hidden = false;
    return;
  }
  const form = section.querySelector(".cover-form");
  const note = form.querySelector(".cover-note");
  form.hidden = false;
  form.elements.name.value = found.name || "";
  form.addEventListener("submit", async (event) => {
    event.preventDefault();
    const name = form.elements.name.value.trim();
    if (!name) return;
    note.textContent = (await report(name)) ? "Written." : "The school could not be reached. Try again later.";
  });
}

// ------------------------------------------------------------ a lesson page

const STEPS = { "step-copy": "your copy", "step-vary": "your variation" };

function describe(node) {
  if (node.matches(".tera-cell")) {
    if (node.want) return node.want.fails.length ? "make the machine complain" : "write the program the box asks for";
    return node.blank ? "write a program that runs" : "run the program";
  }
  if (node.matches("tera-soroban")) return node.hasAttribute("goal") ? "set the beads" : "move the beads";
  if (node.matches("tera-letters")) return "type in the letters box";
  if (node.matches("tera-scene")) return "walk the picture to its end, answering what it asks";
  return node.matches("tera-term") ? "meet every goal at the terminal" : "meet every goal at the desk";
}

function leaf(article) {
  const id = article.dataset.page;
  const nodes = [...article.querySelectorAll(
    ".step-copy .tera-cell, .step-vary .tera-cell, .step-copy tera-soroban, .step-vary tera-soroban, " +
      ".step-copy tera-letters, .step-vary tera-letters, tera-desk, tera-term, tera-scene",
  )];
  if (!nodes.length) return;

  const book = load();
  const page = (book.pages[id] ||= { done: {}, writing: {} });
  page.done ||= {};
  page.writing ||= {};

  const panel = document.createElement("section");
  panel.className = "leaf";
  panel.innerHTML = `<p class="step-label">your copybook</p><p class="leaf-state" role="status"></p>
    <ol></ol><p class="leaf-note"><a href="../copybook.html">Open your copybook</a></p>`;
  const state = panel.querySelector(".leaf-state");
  const list = panel.querySelector("ol");

  const tasks = nodes.map((node, n) => {
    const key = `t${n}`;
    node.id ||= `practice-${n + 1}`;
    const step = node.closest(".step");
    const where = step ? STEPS[[...step.classList].find((c) => STEPS[c])] : "the desk";
    const item = document.createElement("li");
    const link = document.createElement("a");
    link.href = `#${node.id}`;
    link.textContent = `${where}: ${describe(node)}`;
    item.append(link);
    list.append(item);
    return { key, node, item };
  });

  const show = () => {
    const done = tasks.filter((t) => page.done[t.key]).length;
    for (const t of tasks) {
      t.item.classList.toggle("done", Boolean(page.done[t.key]));
      t.node.classList.toggle("practised", Boolean(page.done[t.key]));
    }
    panel.classList.toggle("filled", Boolean(page.filled));
    state.textContent = page.filled
      ? "This page is filled."
      : `${done} of ${tasks.length} done on this page.`;
  };

  const keep = () => {
    // Read the book again first, so that another tab's pages are not lost.
    const fresh = load();
    fresh.pages[id] = page;
    if (!save(fresh)) panel.querySelector(".leaf-note").textContent =
      "This browser will not keep a copybook, so this page will be forgotten when you leave it.";
  };

  const mark = (task) => {
    if (page.done[task.key]) return;
    page.done[task.key] = true;
    const now = !page.filled && tasks.every((t) => page.done[t.key]);
    if (now) page.filled = new Date().toISOString();
    keep();
    show();
    report();
    if (now) {
      const brush = id.match(/\.(\w+)$/)?.[1] ?? null;
      document.dispatchEvent(new CustomEvent("page-filled", { detail: { page: id, brush, at: page.filled } }));
    }
  };

  for (const task of tasks) {
    const { node, key } = task;
    if (node.matches(".tera-cell")) {
      if (typeof page.writing[key] === "string" && page.writing[key] !== node.model) {
        node.code = page.writing[key];
      }
      const remember = () => {
        const had = page.writing[key];
        if (node.code === node.model) delete page.writing[key];
        else page.writing[key] = node.code;
        if (page.writing[key] !== had) keep();
      };
      // When the student leaves the box, and when they leave the page.
      node.addEventListener("focusout", remember);
      addEventListener("pagehide", remember);
      node.addEventListener("cell-reset", remember);
      node.addEventListener("cell-run", ({ detail }) => {
        remember();
        if (!detail.ran) return;
        // A box with a rule of its own is done when the rule is met.
        if (detail.met !== null && detail.met !== undefined) {
          if (detail.met) mark(task);
          return;
        }
        const written = detail.code.trim() !== node.model.trim();
        if (node.blank ? written && !detail.failed : true) mark(task);
      });
    } else if (node.matches("tera-soroban")) {
      node.addEventListener("soroban-change", ({ detail }) => {
        if (detail.met || !node.hasAttribute("goal")) mark(task);
      });
    } else if (node.matches("tera-letters")) {
      node.addEventListener("input", () => mark(task));
    } else {
      node.addEventListener("desk-change", ({ detail }) => {
        if (detail.met) mark(task);
      });
    }
  }

  article.after(panel);
  show();
}

// ------------------------------------------------- links, and the book itself

function marks() {
  const book = load();
  const stateOf = (id) => {
    const page = book.pages[id];
    if (page?.filled) return "filled";
    return page && Object.keys(page.done || {}).length ? "begun" : "ahead";
  };
  const links = [...document.querySelectorAll("a[data-page]")];
  for (const link of links) {
    const s = stateOf(link.dataset.page);
    link.classList.add(`page-${s}`);
    if (s !== "ahead") link.title = s === "filled" ? "filled" : "begun";
  }

  // The copybook page: one line of counts for each brush, for the first
  // path. Where the book is not set out by path, every page counts.
  const first = document.querySelector(".book-way[data-first]");
  const trunk = first ? links.filter((a) => first.contains(a)) : links;
  for (const line of document.querySelectorAll("[data-length]")) {
    const brush = line.dataset.length;
    const mine = trunk.filter((a) => !a.dataset.lang || a.dataset.lang === brush);
    const main = mine.filter((a) => !a.hasAttribute("data-side"));
    const count = (set) => set.filter((a) => stateOf(a.dataset.page) === "filled").length;
    const touched = mine.some((a) => a.dataset.lang && stateOf(a.dataset.page) !== "ahead");
    const current = document.documentElement.dataset.brush === brush;
    line.hidden = !(touched || current);
    const filled = count(main);
    const side = count(mine) - filled;
    line.querySelector(".count").textContent =
      `${filled} of ${main.length} pages filled` +
      (side ? `, and ${side} side path${side === 1 ? "" : "s"}` : "") +
      (filled === main.length ? ". The first path is walked." : ".");
  }

  // And each branch counted by itself, for the brush the reader holds.
  for (const way of document.querySelectorAll(".book-way:not([data-first])")) {
    const line = way.querySelector(".way-count .count");
    if (!line) continue;
    const brush = document.documentElement.dataset.brush;
    const mine = links.filter(
      (a) => way.contains(a) && !a.hasAttribute("data-side") && (!a.dataset.lang || a.dataset.lang === brush),
    );
    const filled = mine.filter((a) => stateOf(a.dataset.page) === "filled").length;
    line.textContent = `${filled} of ${mine.length} pages filled` + (filled === mine.length ? ". This path is walked." : ".");
  }

  const fresh = document.querySelector("button.fresh-copybook");
  fresh?.addEventListener("click", () => {
    if (!confirm("Throw away every page of this copybook, in both brushes, and begin a fresh one?")) return;
    try {
      // A fresh book is a new book to the ledger too. The old one stays there.
      for (const key of [KEY, "copybook-id", "copybook-sent"]) localStorage.removeItem(key);
    } catch {
      // Nothing was being kept anyway.
    }
    location.reload();
  });
}

const article = document.querySelector("article[data-page]");
if (article) leaf(article);
marks();
report();
const front = document.querySelector(".book .cover");
if (front) cover(front);
