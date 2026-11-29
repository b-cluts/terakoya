// <tera-trace> — a program walked through one step at a time, with the stack
// and the heap drawn beside it.
//
// Attribute:
//   name="call.python"   which walk to show. It is read from
//                        assets/traces/<name>.json.
//
// The file holds the program and, for every step, the whole state of things:
//
//   {
//     "code":  ["def double(n):", "    return n * 2", ...],
//     "steps": [
//       {
//         "line":  5,                      the line about to run (from 1), or 0
//         "say":   "What is happening.",   `code` in backticks is set as code
//         "stack": [                       bottom shelf first
//           { "fn": "the program", "names": [["answer", "8"]] },
//           { "fn": "double",      "names": [["n", "4"], ["a", "→ ①", "moved"]] }
//         ],
//         "heap":  [{ "mark": "①", "value": "[70, 85]", "gone": true }],
//         "out":   ["8"]                   everything printed so far
//       }
//     ]
//   }
//
// A name's optional third entry, "moved", draws it struck through. A heap box
// marked "gone" is drawn as given back. "heap" may be left out of a walk that
// never uses it, and then the heap is not drawn at all.
//
// A walk through the machine's own instructions (the oku rooms have some) may
// also give each step "regs", the registers that matter, as [name, value]
// pairs; they are drawn under "in the processor". A register that has just
// changed is marked. Such a walk may leave "out" out of every step, and then
// "printed so far" is not drawn. Its shelves are memory as it really lies: a
// name is whatever the walk calls a box, and a third entry of "new" marks a
// box just written.

const escapeHtml = (text) =>
  text.replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
const prose = (text) => escapeHtml(text).replace(/`([^`]+)`/g, "<code>$1</code>");

class TeraTrace extends HTMLElement {
  #trace = null;
  #at = 0;
  #parts = {};

  async connectedCallback() {
    if (this.#trace) return;
    const name = this.getAttribute("name") || "";
    this.classList.add("tera-trace");
    try {
      const url = new URL(`../traces/${name}.json`, import.meta.url);
      const response = await fetch(url);
      if (!response.ok) throw new Error(`${response.status}`);
      this.#trace = await response.json();
    } catch (err) {
      this.textContent = `This walk-through (${name}) could not be loaded.`;
      return;
    }
    this.#build();
    this.#show(0);
  }

  get step() {
    return this.#at;
  }

  get length() {
    return this.#trace ? this.#trace.steps.length : 0;
  }

  #build() {
    const usesHeap = this.#trace.steps.some((step) => step.heap);
    const usesRegs = this.#trace.steps.some((step) => step.regs);
    const prints = this.#trace.steps.some((step) => step.out);
    this.classList.toggle("machine", usesRegs);
    this.innerHTML = `
      <div class="scene">
        <ol class="code" aria-label="The program"></ol>
        <div class="memory">
          <div class="stack"><p class="region">the stack</p><div class="frames"></div></div>
          ${usesHeap ? '<div class="heap"><p class="region">the heap</p><div class="boxes"></div></div>' : ""}
          ${usesRegs ? '<div class="regs"><p class="region">in the processor</p><div class="frame"></div></div>' : ""}
        </div>
      </div>
      <p class="say" aria-live="polite"></p>
      ${prints ? '<p class="printed"><span class="region">printed so far</span><span class="lines"></span></p>' : ""}
      <div class="bar">
        <button type="button" class="back">Back</button>
        <button type="button" class="forward">Step</button>
        <button type="button" class="restart">Start again</button>
        <span class="count"></span>
      </div>`;
    const find = (selector) => this.querySelector(selector);
    this.#parts = {
      code: find(".code"),
      frames: find(".frames"),
      boxes: find(".boxes"),
      regs: find(".regs .frame"),
      say: find(".say"),
      printed: find(".printed .lines"),
      back: find(".back"),
      forward: find(".forward"),
      restart: find(".restart"),
      count: find(".count"),
    };
    this.#parts.code.innerHTML = this.#trace.code
      .map((line) => `<li><code>${escapeHtml(line) || " "}</code></li>`)
      .join("");
    this.#parts.back.addEventListener("click", () => this.#show(this.#at - 1));
    this.#parts.forward.addEventListener("click", () => this.#show(this.#at + 1));
    this.#parts.restart.addEventListener("click", () => this.#show(0));
  }

  #show(index) {
    const steps = this.#trace.steps;
    const from = this.#at;
    this.#at = Math.min(steps.length - 1, Math.max(0, index));
    const before = steps[from];
    const step = steps[this.#at];
    const forward = this.#at > from;
    const p = this.#parts;

    [...p.code.children].forEach((item, i) => item.classList.toggle("now", i + 1 === step.line));

    // The newest shelf is drawn on top, as a stack is.
    const grew = forward && step.stack.length > before.stack.length;
    p.frames.innerHTML = step.stack
      .map((frame, i) => {
        const names = frame.names.length
          ? frame.names
              .map(
                ([name, value, flag]) =>
                  `<div class="name ${flag || ""}"><code>${escapeHtml(name)}</code><span>${escapeHtml(value)}</span></div>`,
              )
              .join("")
          : '<div class="empty">nothing yet</div>';
        const fresh = grew && i === step.stack.length - 1 ? " fresh" : "";
        return `<div class="frame${fresh}"><p class="fn">${escapeHtml(frame.fn)}</p>${names}</div>`;
      })
      .reverse()
      .join("");

    if (p.boxes) {
      const heap = step.heap || [];
      p.boxes.innerHTML = heap.length
        ? heap
            .map(
              (box) =>
                `<div class="box${box.gone ? " gone" : ""}"><span class="mark">${escapeHtml(box.mark)}</span>` +
                `<code>${escapeHtml(box.value)}</code>${box.gone ? '<span class="note">given back</span>' : ""}</div>`,
            )
            .join("")
        : '<div class="empty">nothing here</div>';
    }

    if (p.regs) {
      const was = new Map(this.#at > 0 ? steps[this.#at - 1].regs || [] : []);
      p.regs.innerHTML = (step.regs || [])
        .map(([name, value]) => {
          const changed = this.#at > 0 && was.get(name) !== value ? " new" : "";
          return `<div class="name${changed}"><code>${escapeHtml(name)}</code><span>${escapeHtml(value)}</span></div>`;
        })
        .join("");
    }

    p.say.innerHTML = prose(step.say);
    if (p.printed) {
      const out = step.out || [];
      p.printed.innerHTML = out.length ? out.map((line) => `<code>${escapeHtml(line)}</code>`).join("") : "<em>nothing</em>";
    }
    p.back.disabled = this.#at === 0;
    p.forward.disabled = this.#at === steps.length - 1;
    p.count.textContent = `step ${this.#at + 1} of ${steps.length}`;
  }
}

customElements.define("tera-trace", TeraTrace);
