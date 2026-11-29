// <tera-core> — a small patch of core memory to practise on.
//
// A grid of magnetic rings, each threaded on one wire running across and one
// running down. A pulse sent along a single wire is half of what a ring
// needs to turn over, so it turns none. Pulse one wire across and one wire
// down together, and the one ring where they cross gets both halves and
// turns. That is how one ring among hundreds is chosen.
//
// Attributes:
//   size="4"         rings along each side (2 to 6, default 4)
//   start="0110..."  what the rings hold to begin with, a row at a time
//                    (default all 0)
//   goal="1001..."   a pattern to make; the patch says so when it is made
//   read             show the sense wire, and offer reading in place of
//                    writing: Read turns the chosen ring towards 0 and
//                    reports whether the sense wire felt it turn, which
//                    wipes a 1; Put it back writes the 1 again
//
// Event:
//   core-change      detail: { pattern: "0110...", met: false }
//
// Property:
//   pattern          read or set what the rings hold, as a string of 0s and 1s
//
// The reader chooses wires with the round ends at the left and the top; the
// ends are buttons, and work from the keyboard.

const STEP = 56;
const EDGE = 46;
const SVG = "http://www.w3.org/2000/svg";

const el = (name, attrs = {}, text = "") => {
  const node = document.createElementNS(SVG, name);
  for (const [key, value] of Object.entries(attrs)) node.setAttribute(key, value);
  if (text) node.textContent = text;
  return node;
};

class TeraCore extends HTMLElement {
  #n = 4;
  #bits = [];
  #row = null;
  #col = null;
  #wiped = null; // the ring a Read has just wiped, waiting to be put back
  #parts = {};

  connectedCallback() {
    if (this.#parts.svg) return;
    this.#n = Math.min(6, Math.max(2, Number(this.getAttribute("size")) || 4));
    const start = this.getAttribute("start") || "";
    this.#bits = Array.from({ length: this.#n * this.#n }, (_, i) => start[i] === "1");
    this.classList.add("tera-core");
    this.#build();
    this.#draw();
    this.#say(
      this.hasAttribute("read")
        ? "Choose a wire across and a wire down, then press Read."
        : "Choose a wire across and a wire down, then send a pulse.",
    );
  }

  get pattern() {
    return this.#bits.map((bit) => (bit ? "1" : "0")).join("");
  }

  set pattern(value) {
    this.#bits = this.#bits.map((_, i) => value[i] === "1");
    this.#wiped = null;
    this.#draw();
  }

  get said() {
    return this.#parts.say.textContent;
  }

  /** Chooses a wire, as a click on its end does. */
  choose(kind, index) {
    if (kind === "row") this.#row = this.#row === index ? null : index;
    else this.#col = this.#col === index ? null : index;
    this.#draw();
  }

  /** Presses one of the buttons: "one", "zero", "read" or "back". */
  press(what) {
    this.#parts.buttons[what]?.click();
  }

  #at(row, col) {
    return row * this.#n + col;
  }

  #name(row, col) {
    return `${String.fromCharCode(65 + col)}${row + 1}`;
  }

  #build() {
    const n = this.#n;
    const side = EDGE + n * STEP + 14;
    const reading = this.hasAttribute("read");
    const svg = el("svg", { viewBox: `0 0 ${side} ${side}`, role: "group", "aria-label": "A patch of core memory" });
    const centre = (i) => EDGE + STEP / 2 + i * STEP;

    const wires = { row: [], col: [] };
    for (let i = 0; i < n; i++) {
      wires.row.push(svg.appendChild(el("line", { class: "wire across", x1: 20, y1: centre(i), x2: side - 6, y2: centre(i) })));
      wires.col.push(svg.appendChild(el("line", { class: "wire down", x1: centre(i), y1: 20, x2: centre(i), y2: side - 6 })));
    }

    // The sense wire goes through every ring, on the diagonal, turning back
    // at the edges.
    let sense = null;
    if (reading) {
      const points = [];
      for (let d = 0; d < 2 * n - 1; d++) {
        const cells = [];
        for (let row = 0; row < n; row++) {
          const col = d - row;
          if (col >= 0 && col < n) cells.push([centre(col), centre(row)]);
        }
        if (d % 2) cells.reverse();
        points.push(...cells);
      }
      sense = svg.appendChild(el("polyline", { class: "sense", points: points.map((p) => p.join(",")).join(" ") }));
    }

    const rings = [];
    for (let row = 0; row < n; row++) {
      for (let col = 0; col < n; col++) {
        const ring = svg.appendChild(el("g", { class: "ring", transform: `translate(${centre(col)} ${centre(row)})` }));
        ring.appendChild(el("circle", { r: 15 }));
        ring.appendChild(el("text", { "text-anchor": "middle", dy: "0.36em" }));
        ring.appendChild(el("title"));
        rings.push(ring);
      }
    }

    const ends = { row: [], col: [] };
    const end = (kind, i) => {
      const [x, y] = kind === "row" ? [20, centre(i)] : [centre(i), 20];
      const label = kind === "row" ? String(i + 1) : String.fromCharCode(65 + i);
      const node = svg.appendChild(el("g", { class: "end", transform: `translate(${x} ${y})`, role: "button", tabindex: "0" }));
      node.appendChild(el("circle", { r: 13 }));
      node.appendChild(el("text", { "text-anchor": "middle", dy: "0.36em" }, label));
      node.setAttribute("aria-label", kind === "row" ? `Wire ${label}, across` : `Wire ${label}, down`);
      const pick = () => this.choose(kind, i);
      node.addEventListener("click", pick);
      node.addEventListener("keydown", (event) => {
        if (event.key !== "Enter" && event.key !== " ") return;
        event.preventDefault();
        pick();
      });
      ends[kind].push(node);
    };
    for (let i = 0; i < n; i++) {
      end("col", i);
      end("row", i);
    }

    const bar = document.createElement("div");
    bar.className = "bar";
    const buttons = {};
    const button = (key, text, act) => {
      const node = document.createElement("button");
      node.type = "button";
      node.textContent = text;
      node.addEventListener("click", act);
      bar.appendChild(node);
      buttons[key] = node;
    };
    if (reading) {
      button("read", "Read", () => this.#read());
      button("back", "Put it back", () => this.#putBack());
    } else {
      button("one", "Pulse: turn to 1", () => this.#pulse(true));
      button("zero", "Pulse: turn to 0", () => this.#pulse(false));
    }

    const say = document.createElement("p");
    say.className = "say";
    say.setAttribute("aria-live", "polite");
    const note = document.createElement("p");
    note.className = "note";

    this.textContent = "";
    this.append(svg, bar, say, note);
    this.#parts = { svg, wires, rings, ends, buttons, say, note, sense };
  }

  #draw() {
    const n = this.#n;
    const p = this.#parts;
    for (let i = 0; i < n; i++) {
      p.wires.row[i].classList.toggle("chosen", this.#row === i);
      p.wires.col[i].classList.toggle("chosen", this.#col === i);
      p.ends.row[i].classList.toggle("chosen", this.#row === i);
      p.ends.col[i].classList.toggle("chosen", this.#col === i);
      p.ends.row[i].setAttribute("aria-pressed", String(this.#row === i));
      p.ends.col[i].setAttribute("aria-pressed", String(this.#col === i));
    }
    for (let row = 0; row < n; row++) {
      for (let col = 0; col < n; col++) {
        const ring = p.rings[this.#at(row, col)];
        const bit = this.#bits[this.#at(row, col)];
        ring.classList.toggle("one", bit);
        ring.classList.toggle("crossed", this.#row === row && this.#col === col);
        ring.querySelector("text").textContent = bit ? "1" : "0";
        ring.querySelector("title").textContent = `Ring ${this.#name(row, col)} holds ${bit ? 1 : 0}`;
      }
    }
    if (p.buttons.back) p.buttons.back.disabled = this.#wiped === null;

    const goal = this.getAttribute("goal");
    const met = Boolean(goal) && goal === this.pattern;
    p.note.textContent = met ? "That is the pattern." : "";
    this.classList.toggle("met", met);
    this.dispatchEvent(new CustomEvent("core-change", { bubbles: true, detail: { pattern: this.pattern, met } }));
  }

  #say(text) {
    this.#parts.say.textContent = text;
  }

  /** Lights the chosen wires for a moment, and stirs the rings that felt half. */
  #flash(turned, kicked) {
    const p = this.#parts;
    const lit = [];
    if (this.#row !== null) lit.push(p.wires.row[this.#row]);
    if (this.#col !== null) lit.push(p.wires.col[this.#col]);
    for (let row = 0; row < this.#n; row++) {
      for (let col = 0; col < this.#n; col++) {
        const onRow = this.#row === row;
        const onCol = this.#col === col;
        if (onRow !== onCol) lit.push(p.rings[this.#at(row, col)]);
      }
    }
    if (turned !== null) p.rings[turned].classList.add("turned");
    if (kicked && p.sense) p.sense.classList.add("kicked");
    for (const node of lit) node.classList.add("live");
    setTimeout(() => {
      for (const node of lit) node.classList.remove("live");
      if (turned !== null) p.rings[turned].classList.remove("turned");
      if (p.sense) p.sense.classList.remove("kicked");
    }, 900);
  }

  /** True if a wire each way is chosen. Otherwise says why nothing turned. */
  #crossing() {
    const others = this.#n;
    if (this.#row === null && this.#col === null) {
      this.#say("No wire is chosen, so there is nowhere to send a pulse. Press the round end of a wire.");
      return false;
    }
    if (this.#row === null || this.#col === null) {
      const which = this.#row !== null ? `wire ${this.#row + 1}` : `wire ${String.fromCharCode(65 + this.#col)}`;
      this.#flash(null, false);
      this.#say(
        `Half a pulse went along ${which}. All ${others} rings on it felt that, and half is not enough to turn any of them. ` +
          `Choose a wire going the other way as well.`,
      );
      return false;
    }
    return true;
  }

  #pulse(toOne) {
    this.#wiped = null;
    if (!this.#crossing()) return this.#draw();
    const at = this.#at(this.#row, this.#col);
    const name = this.#name(this.#row, this.#col);
    const others = 2 * (this.#n - 1);
    if (this.#bits[at] === toOne) {
      this.#flash(null, false);
      this.#say(`Ring ${name} got both halves, but it already lay that way round, so it did not move. It still holds ${toOne ? 1 : 0}.`);
    } else {
      this.#bits[at] = toOne;
      this.#flash(at, false);
      this.#say(
        `Ring ${name} got both halves and turned over. It holds ${toOne ? 1 : 0} now. ` +
          `The ${others} other rings on those two wires felt one half each and stayed as they were.`,
      );
    }
    this.#draw();
  }

  #read() {
    this.#wiped = null;
    if (!this.#crossing()) return this.#draw();
    const at = this.#at(this.#row, this.#col);
    const name = this.#name(this.#row, this.#col);
    if (this.#bits[at]) {
      this.#bits[at] = false;
      this.#wiped = at;
      this.#flash(at, true);
      this.#say(
        `Ring ${name} was pulsed towards 0, and it turned over. As it turned, the sense wire felt a kick. So it held a 1. ` +
          `Now look at it: it holds 0. Reading it wiped it. Press "Put it back".`,
      );
    } else {
      this.#flash(null, false);
      this.#say(
        `Ring ${name} was pulsed towards 0. It already lay that way, so it did not turn, and the sense wire felt nothing. ` +
          `So it held a 0. There is nothing to put back.`,
      );
    }
    this.#draw();
  }

  #putBack() {
    if (this.#wiped === null) return;
    const at = this.#wiped;
    const n = this.#n;
    this.#row = Math.floor(at / n);
    this.#col = at % n;
    this.#bits[at] = true;
    this.#wiped = null;
    this.#flash(at, false);
    this.#say(
      `Ring ${this.#name(this.#row, this.#col)} was pulsed back to 1. It holds what it held before you looked. ` +
        `A real machine did this every single time it read a ring, without being asked.`,
    );
    this.#draw();
  }
}

customElements.define("tera-core", TeraCore);
