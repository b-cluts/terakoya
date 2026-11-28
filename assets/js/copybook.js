// The copybook — the student's own record of pages practised.
//
// A page is FILLED, never graded. It is filled when each piece of practice in
// its "your copy" and "your variation" steps has been done:
//
//   an empty code box     a program was written in it and ran without trouble
//   a code box with a program in it
//                         the program was run (whatever came of it: some are
//                         there to show an error)
//   a soroban with a goal the goal was reached
//   a soroban without one, or a letters box
//                         it was used
//   a practice desk       every goal on its list was met (desks count
//                         wherever they sit on the page)
//
// What the student wrote in a code box is kept too, and put back when they
// return, so the copybook holds their own strokes and not only a tally.
//
// Where it is kept: this browser's localStorage, under "copybook". That is
// all there is until the school has a server. Nothing here is witnessed by
// anyone but the student's own browser, so it must not be read as proof of
// anything. When the ledger exists, listen for the `page-filled` event on
// `document` (detail: { page, brush, at }) and report it from there.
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

// ------------------------------------------------------------ a lesson page

const STEPS = { "step-copy": "your copy", "step-vary": "your variation" };

function describe(node) {
  if (node.matches(".tera-cell")) return node.blank ? "write a program that runs" : "run the program";
  if (node.matches("tera-soroban")) return node.hasAttribute("goal") ? "set the beads" : "move the beads";
  if (node.matches("tera-letters")) return "type in the letters box";
  return "meet every goal at the desk";
}

function leaf(article) {
  const id = article.dataset.page;
  const nodes = [...article.querySelectorAll(
    ".step-copy .tera-cell, .step-vary .tera-cell, .step-copy tera-soroban, .step-vary tera-soroban, " +
      ".step-copy tera-letters, .step-vary tera-letters, tera-desk",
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
    if (now) {
      const brush = id.match(/\.(\w+)$/)?.[1] ?? null;
      document.dispatchEvent(new CustomEvent("page-filled", { detail: { page: id, brush, at: page.filled } }));
    }
  };

  for (const task of tasks) {
    const { node, key } = task;
    if (node.matches(".tera-cell")) {
      const editor = node.querySelector("textarea");
      if (typeof page.writing[key] === "string" && page.writing[key] !== node.model) {
        editor.value = page.writing[key];
        editor.dispatchEvent(new Event("input"));
      }
      const remember = () => {
        if (editor.value === node.model) delete page.writing[key];
        else page.writing[key] = editor.value;
        keep();
      };
      editor.addEventListener("change", remember);
      node.addEventListener("cell-reset", remember);
      node.addEventListener("cell-run", ({ detail }) => {
        remember();
        if (!detail.ran) return;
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

  // The copybook page: one line of counts for each brush.
  for (const line of document.querySelectorAll("[data-length]")) {
    const brush = line.dataset.length;
    const mine = links.filter((a) => !a.dataset.lang || a.dataset.lang === brush);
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
      (filled === main.length ? ". The copybook is full." : ".");
  }

  const fresh = document.querySelector("button.fresh-copybook");
  fresh?.addEventListener("click", () => {
    if (!confirm("Throw away every page of this copybook, in both brushes, and begin a fresh one?")) return;
    try {
      localStorage.removeItem(KEY);
    } catch {
      // Nothing was being kept anyway.
    }
    location.reload();
  });
}

const article = document.querySelector("article[data-page]");
if (article) leaf(article);
marks();
