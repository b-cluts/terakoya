// <tera-utf8> — one character's bytes taken apart, a step at a time.
//
// It shows the bytes a character is kept as in UTF-8, then in four steps:
// marks the beads at the front of each byte that say what sort of byte it
// is, sets those aside, pushes the beads that are left into one row, and
// reads that row as a number, which is the character's number in the
// Unicode chart.
//
// The beads are written as 0s and 1s, as the letters box writes them, since
// four bytes of drawn beads would not fit across a page.
//
// Step is the main control; Run plays the steps on a timer. The reader may
// type another character into the box to take that one apart instead.
//
// Attributes:
//   char="寺"        the character to begin with (default 寺)
//   label="..."      the prompt beside the box (default "Character:")
//
// Event:
//   utf8-change      after every step and every change of character.
//                    detail: { char, stage, number }
//
// Properties and methods (the page's checks use these):
//   char             read or set the character
//   bytes            its bytes in hex, e.g. "E5 AF BA"
//   number           its number in the chart
//   stage            how far the work has got, 0 to 4
//   kept             the beads left once the markers are set aside
//   said             what the device last said
//   step(), run(), stop(), again()

const LAST = 4;
const RUN_MS = 2800;
const COUNT = ["", "one", "two", "three", "four"];

let nextId = 0;

class TeraUtf8 extends HTMLElement {
  #built = false;
  #char = "寺";
  #bytes = []; // one { value, mark, rest } per byte; mark and rest are strings of beads
  #stage = 0;
  #say = "";
  #running = null;

  #input = null;
  #bytesNode = null;
  #joinedNode = null;
  #valueNode = null;
  #sayNode = null;
  #stepButton = null;
  #runButton = null;
  #againButton = null;

  connectedCallback() {
    if (this.#built) return; // already built; we were only moved
    this.#built = true;
    this.#char = first(this.getAttribute("char")) || "寺";
    this.textContent = "";

    const id = `tera-utf8-${nextId++}`;
    const pick = el("p", "pick");
    const label = el("label", "", this.getAttribute("label") || "Character:");
    label.htmlFor = id;
    this.#input = el("input", "");
    this.#input.id = id;
    this.#input.type = "text";
    this.#input.autocomplete = "off";
    this.#input.spellcheck = false;
    this.#input.addEventListener("input", () => {
      // Whatever is typed, the last whole character is the one taken apart.
      const typed = Array.from(this.#input.value).pop();
      if (typed) this.char = typed;
    });
    this.#input.addEventListener("focus", () => this.#input.select());
    pick.append(label, " ", this.#input);
    this.append(pick);

    const scroll = el("div", "scroll");
    this.#bytesNode = el("div", "bytes");
    this.#joinedNode = el("div", "joined");
    scroll.append(this.#bytesNode, this.#joinedNode);
    this.#valueNode = el("p", "value");
    this.append(scroll, this.#valueNode);

    const bar = el("div", "bar");
    this.#stepButton = button("Step", () => {
      this.stop();
      this.step();
    });
    this.#runButton = button("Run", () => (this.#running ? this.stop() : this.run()));
    this.#againButton = button("Start again", () => this.again());
    bar.append(this.#stepButton, this.#runButton, this.#againButton);
    this.append(bar);

    this.#sayNode = el("p", "say");
    this.#sayNode.setAttribute("role", "status");
    this.append(this.#sayNode);

    this.#fresh();
  }

  disconnectedCallback() {
    this.stop();
  }

  // ------------------------------------------------------------ the reader

  get char() {
    return this.#char;
  }

  set char(text) {
    const ch = first(text);
    if (!ch) return;
    this.stop();
    this.#char = ch;
    this.#fresh();
    this.#tell();
  }

  get bytes() {
    return this.#bytes.map((b) => hex(b.value)).join(" ");
  }

  get number() {
    return this.#char.codePointAt(0);
  }

  get stage() {
    return this.#stage;
  }

  get kept() {
    return this.#bytes.map((b) => b.rest).join("");
  }

  get said() {
    return this.#say;
  }

  step() {
    if (this.#stage >= LAST) return;
    this.#stage += 1;
    this.#render();
    this.#tell();
  }

  run() {
    if (this.#running || !this.#built) return;
    if (this.#stage >= LAST) this.#stage = 0;
    const tick = () => {
      this.step();
      if (this.#stage < LAST) {
        this.#running = setTimeout(tick, RUN_MS);
      } else {
        this.#running = null;
        this.#buttons();
      }
    };
    this.#render();
    this.#running = setTimeout(tick, this.#stage === 0 ? RUN_MS / 2 : 0);
    this.#buttons();
  }

  stop() {
    if (!this.#running) return;
    clearTimeout(this.#running);
    this.#running = null;
    this.#buttons();
  }

  again() {
    this.stop();
    this.#stage = 0;
    this.#render();
    this.#tell();
  }

  // --------------------------------------------------------------- working

  // A new character: work out its bytes and draw them, with nothing marked.
  #fresh() {
    const values = Array.from(new TextEncoder().encode(this.#char));
    this.#bytes = values.map((value, i) => {
      const beads = value.toString(2).padStart(8, "0");
      // The first byte's marker is its leading 1s and the 0 that ends them
      // (a lone 0 for a character of the old chart); the rest begin 10.
      const mark = i > 0 ? 2 : values.length === 1 ? 1 : values.length + 1;
      return { value, mark: beads.slice(0, mark), rest: beads.slice(mark) };
    });
    this.#stage = 0;
    if (this.#input.value !== this.#char) this.#input.value = this.#char;

    const count = this.#bytes.length;
    this.#bytesNode.replaceChildren(
      ...this.#bytes.map((b, i) => {
        const node = el("div", "byte");
        const beads = el("div", "beads");
        for (const d of b.mark) beads.append(el("span", "bit mark", d));
        for (const d of b.rest) beads.append(el("span", "bit num", d));
        let what = "carries on";
        if (i === 0) what = count === 1 ? "whole by itself" : `first of ${COUNT[count]}`;
        node.append(el("span", "hex", hex(b.value)), beads, el("span", "what", what));
        return node;
      }),
    );

    // The beads that are left, in fours counted from the right, each four
    // with its hex digit beneath.
    const kept = this.kept;
    const groups = [];
    for (let end = kept.length; end > 0; end -= 4) groups.unshift(kept.slice(Math.max(0, end - 4), end));
    let nth = 0;
    this.#joinedNode.replaceChildren(
      ...groups.map((group) => {
        const node = el("div", "four");
        const beads = el("div", "beads");
        for (const d of group) {
          const bit = el("span", "bit num", d);
          bit.style.setProperty("--nth", String(nth++));
          beads.append(bit);
        }
        node.append(beads, el("span", "hex", parseInt(group, 2).toString(16).toUpperCase()));
        return node;
      }),
    );
    this.#render();
  }

  #words() {
    const ch = this.#char;
    const count = this.#bytes.length;
    const n = this.number.toLocaleString("en-GB");
    const kept = this.kept.length;
    switch (this.#stage) {
      case 0:
        return count === 1
          ? `${name(ch)} is kept as one byte: ${this.bytes}. Here are its beads, written as 0s and 1s.`
          : `${name(ch)} is kept as ${COUNT[count]} bytes: ${this.bytes}. Here are their beads, written as 0s and 1s.`;
      case 1:
        if (count === 1) {
          return "The byte begins 0: it is a whole character by itself, one from the old chart.";
        }
        return (
          `The first byte begins ${this.#bytes[0].mark}: it is the first of ${COUNT[count]}. ` +
          (count === 2 ? "The other begins 10: it carries on" : "The others begin 10: each carries on") +
          " from the byte before."
        );
      case 2:
        if (count === 1) return `Set the marker aside. What is left is ${kept} beads that hold the number.`;
        return (
          "Set the markers aside. What is left is " +
          this.#bytes.map((b) => b.rest.length).join(", then ") +
          `: ${kept} beads that hold the number.`
        );
      case 3: {
        const digits = parseInt(this.kept, 2).toString(16).toUpperCase().padStart(Math.ceil(kept / 4), "0");
        return (
          (count === 1 ? "Take them as a row" : "Push them together into one row") +
          `. In fours from the right, that is ${digits} in hex.`
        );
      }
      default:
        return (
          `Read as a number, that row is ${n}, and ${n} is the number of ${name(ch)} in the chart. ` +
          (count === 1
            ? "The marker and the number together are the old chart's byte, unchanged."
            : `The ${COUNT[count]} bytes were that number all along, with the markers added.`)
        );
    }
  }

  #tell() {
    this.dispatchEvent(
      new CustomEvent("utf8-change", {
        bubbles: true,
        detail: { char: this.#char, stage: this.#stage, number: this.number },
      }),
    );
  }

  #render() {
    for (let s = 0; s <= LAST; s++) this.classList.toggle(`stage-${s}`, this.#stage === s);
    this.classList.toggle("marked", this.#stage >= 1);
    this.classList.toggle("aside", this.#stage >= 2);
    this.classList.toggle("joined-up", this.#stage >= 3);
    this.classList.toggle("read", this.#stage >= 4);
    const n = this.number.toLocaleString("en-GB");
    this.#valueNode.textContent = `= ${n}`;
    this.#say = this.#words();
    this.#sayNode.textContent = this.#say;
    this.#buttons();
  }

  #buttons() {
    this.#runButton.textContent = this.#running !== null ? "Stop" : "Run";
    this.#stepButton.disabled = this.#stage >= LAST;
    this.#againButton.disabled = this.#stage === 0;
  }
}

// The first whole character of a text (not half of one).
const first = (text) => Array.from(text || "")[0] || "";
const hex = (value) => value.toString(16).toUpperCase().padStart(2, "0");
const name = (ch) => (ch === " " ? "A space" : ch);

function el(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

function button(text, press) {
  const node = el("button", "do", text);
  node.type = "button";
  node.addEventListener("click", press);
  return node;
}

customElements.define("tera-utf8", TeraUtf8);
