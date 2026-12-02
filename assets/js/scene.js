// <tera-scene> — a drawn picture of boxes within boxes, changed a step at a
// time, with a line saying what each step shows. The helm path uses it for
// things that cannot be handled at a terminal: what a container is, how an
// image is made of layers, how a cluster comes to run one.
//
// Attribute:
//   name="walls"   which picture to show, read from assets/scenes/<name>.json
//
// The file holds the boxes, once, and for every step the whole state of
// the picture:
//
//   {
//     "boxes": [                              drawn in this order
//       { "id": "machine", "label": "one machine", "kind": "machine",
//         "row": true,                        its children side by side
//         "boxes": [ { "id": "web", "label": "web server", "kind": "proc" } ] }
//     ],
//     "steps": [
//       {
//         "say":  "What this step shows.",    `code` in backticks is set as code
//         "is":   { "machine": "", "web": "marked" },
//         "text": { "web": "process 1" },     a second line under a label
//         "pick": "web",                      this step is a question
//         "hint": "That is the whole machine."
//       }
//     ]
//   }
//
// "is" names every box that is drawn at that step; a box it does not name
// is not there. Each is given words from this list, or none:
//
//   marked   the box the step is about
//   new      a box that has just appeared
//   dim      there, and not what the step is about
//   wall     drawn with a wall round it
//   sealed   drawn as something that can no longer be changed
//   gone     struck out: it was here and has been taken away
//   ghost    keeps its room and is not seen
//
// A box's "kind" only chooses how it is drawn: machine, proc, files, layer,
// line (a line of a recipe), part (a part of a name), store, plain.
//
// A step with "pick" asks the reader to choose a box. Step waits until the
// right one is clicked; a wrong one is answered with the step's "hint".
// Run stops there too. The by-hand part of a picture is its questions.
//
// Step is the main control. Run plays the steps on a timer.
//
// Event:
//   desk-change    detail: { met: true } once the last step has been
//                  reached (the event the practice desks raise, so that the
//                  copybook counts a picture walked to its end)
//
// Properties and methods (the page's checks use these):
//   at, length     the step shown, from 0, and how many there are
//   said           what the picture last said
//   asking         the id to be picked at this step, or null
//   met            whether the end has been reached
//   step(), back(), again(), run(), stop(), choose(id)

const RUN_MS = 2800;

const escapeHtml = (text) =>
  String(text).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
const prose = (text) => escapeHtml(text).replace(/`([^`]+)`/g, "<code>$1</code>");
const WORDS = ["marked", "new", "dim", "wall", "sealed", "gone", "ghost"];

class TeraScene extends HTMLElement {
  #scene = null;
  #at = 0;
  #answered = new Set(); // the questions already answered rightly
  #met = false;
  #running = null;
  #said = "";
  #nodes = new Map();
  #parts = {};

  async connectedCallback() {
    if (this.#scene) return;
    const name = this.getAttribute("name") || "";
    try {
      const response = await fetch(new URL(`../scenes/${name}.json`, import.meta.url));
      if (!response.ok) throw new Error(`${response.status}`);
      this.#scene = await response.json();
    } catch (err) {
      this.textContent = `This picture (${name}) could not be loaded.`;
      return;
    }
    this.#build();
    this.#show(0);
  }

  get at() {
    return this.#at;
  }
  get length() {
    return this.#scene ? this.#scene.steps.length : 0;
  }
  get said() {
    return this.#said;
  }
  get met() {
    return this.#met;
  }
  get asking() {
    const step = this.#scene?.steps[this.#at];
    return step?.pick && !this.#answered.has(this.#at) ? step.pick : null;
  }

  step() {
    if (!this.asking) this.#show(this.#at + 1);
  }
  back() {
    this.stop();
    this.#show(this.#at - 1);
  }
  again() {
    this.stop();
    this.#answered.clear();
    this.#show(0);
  }
  run() {
    if (this.#running !== null) return;
    const tick = () => {
      if (this.asking || this.#at >= this.length - 1) return this.stop();
      this.#show(this.#at + 1);
      this.#running = this.asking || this.#at >= this.length - 1 ? null : setTimeout(tick, RUN_MS);
      this.#buttons();
    };
    this.#running = setTimeout(tick, 0);
    this.#buttons();
  }
  stop() {
    if (this.#running !== null) clearTimeout(this.#running);
    this.#running = null;
    this.#buttons();
  }
  choose(id) {
    const wanted = this.asking;
    if (!wanted) return;
    const step = this.#scene.steps[this.#at];
    if (id === wanted) {
      this.#answered.add(this.#at);
      this.#show(this.#at);
    } else {
      this.#say(step.hint || "Not that one. Look again.", true);
    }
  }

  #build() {
    const draw = (box) => {
      const node = document.createElement("div");
      node.className = `box kind-${box.kind || "plain"}`;
      node.dataset.id = box.id;
      const label = document.createElement("p");
      label.className = "label";
      label.innerHTML = `<span class="name">${prose(box.label || "")}</span><span class="note"></span>`;
      node.append(label);
      if (box.boxes?.length) {
        const inside = document.createElement("div");
        inside.className = box.row ? "inside row" : "inside";
        inside.append(...box.boxes.map(draw));
        node.append(inside);
      }
      node.addEventListener("click", (event) => {
        if (!this.asking) return;
        event.stopPropagation();
        this.choose(box.id);
      });
      this.#nodes.set(box.id, node);
      return node;
    };
    this.textContent = "";
    const picture = document.createElement("div");
    picture.className = this.#scene.row ? "picture row" : "picture";
    picture.append(...this.#scene.boxes.map(draw));
    const say = document.createElement("p");
    say.className = "say";
    say.setAttribute("aria-live", "polite");
    const bar = document.createElement("div");
    bar.className = "bar";
    const button = (cls, text, press) => {
      const node = document.createElement("button");
      node.type = "button";
      node.className = cls;
      node.textContent = text;
      node.addEventListener("click", press);
      bar.append(node);
      return node;
    };
    this.#parts = {
      say,
      back: button("back", "Back", () => this.back()),
      forward: button("forward", "Step", () => {
        this.stop();
        this.step();
      }),
      run: button("run", "Run", () => (this.#running !== null ? this.stop() : this.run())),
      restart: button("restart", "Start again", () => this.again()),
    };
    const count = document.createElement("span");
    count.className = "count";
    bar.append(count);
    this.#parts.count = count;
    this.append(picture, say, bar);
  }

  #say(text, wrong = false) {
    this.#said = text;
    this.#parts.say.innerHTML = prose(text);
    this.#parts.say.classList.toggle("wrong", wrong);
  }

  #show(index) {
    const steps = this.#scene.steps;
    this.#at = Math.min(steps.length - 1, Math.max(0, index));
    const step = steps[this.#at];
    const asking = this.asking;
    for (const [id, node] of this.#nodes) {
      const here = Object.hasOwn(step.is || {}, id);
      node.hidden = !here;
      const words = here ? String(step.is[id]).split(/\s+/) : [];
      for (const word of WORDS) node.classList.toggle(word, words.includes(word));
      node.querySelector(":scope > .label > .note").innerHTML = prose(step.text?.[id] || "");
      node.classList.toggle("pickable", Boolean(asking));
      // The answer to a question is not shown until it has been given.
      if (asking && id === asking) node.classList.remove(...WORDS.filter((word) => word !== "wall"));
    }
    this.classList.toggle("asking", Boolean(asking));
    this.#say(asking ? step.ask || step.say : step.say);
    this.#buttons();
    if (this.#at === steps.length - 1 && !asking && !this.#met) {
      this.#met = true;
      this.dispatchEvent(new CustomEvent("desk-change", { bubbles: true, detail: { met: true } }));
    }
  }

  #buttons() {
    const p = this.#parts;
    if (!p.forward) return;
    const last = this.#at >= this.length - 1;
    p.back.disabled = this.#at === 0;
    p.forward.disabled = last || Boolean(this.asking);
    p.run.disabled = last || Boolean(this.asking);
    p.run.textContent = this.#running !== null ? "Stop" : "Run";
    p.count.textContent = this.asking ? "choose a box" : `step ${this.#at + 1} of ${this.length}`;
  }
}

customElements.define("tera-scene", TeraScene);
