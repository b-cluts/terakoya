// <tera-soroban> — the terakoya's bead frame.
//
// Each column holds one bead. A bead is down (0) or up (1). The leftmost
// column is the most significant bit.
//
// Attributes:
//   bits="8"          number of columns (1 to 16, default 1)
//   show="places value"
//                     extra readouts. `places` labels each column with its
//                     place value; `value` shows the number the pattern makes.
//                     The bit pattern itself is always shown.
//   start="0101"      the pattern to begin with (default all down)
//   goal="1010"       a pattern to reach; the frame says so when it is met
//
// Events:
//   soroban-change    detail: { pattern: "0101", value: 5, met: false }
//
// Property:
//   pattern           read or set the pattern as a string of 0s and 1s

const MAX_BITS = 16;

class TeraSoroban extends HTMLElement {
  #bits = [];
  #rods = [];
  #digits = [];
  #value = null;
  #note = null;
  #goal = null;

  connectedCallback() {
    if (this.#rods.length) return; // already built; we were only moved

    const n = Math.min(MAX_BITS, Math.max(1, parseInt(this.getAttribute("bits"), 10) || 1));
    const show = new Set((this.getAttribute("show") || "").split(/\s+/).filter(Boolean));
    const clean = (s) => (s || "").replace(/[^01]/g, "").slice(-n).padStart(n, "0");

    this.#bits = Array.from(clean(this.getAttribute("start")), Number);
    this.#goal = this.hasAttribute("goal") ? clean(this.getAttribute("goal")) : null;

    this.textContent = "";
    const frame = el("div", "frame");
    frame.setAttribute("role", "group");
    frame.setAttribute("aria-label", n === 1 ? "soroban with one bead" : `soroban with ${n} beads`);

    for (let i = 0; i < n; i++) {
      const column = el("div", "column");
      if (show.has("places")) {
        column.append(el("span", "place", String(2 ** (n - 1 - i))));
      }
      const rod = el("button", "rod");
      rod.type = "button";
      rod.append(el("span", "bead"));
      rod.addEventListener("click", () => this.#flip(i));
      const digit = el("span", "digit");
      digit.setAttribute("aria-hidden", "true");
      column.append(rod, digit);
      frame.append(column);
      this.#rods.push(rod);
      this.#digits.push(digit);
    }
    this.append(frame);

    if (show.has("value")) {
      this.#value = el("p", "value");
      this.append(this.#value);
    }
    this.#note = el("p", "note");
    this.#note.setAttribute("role", "status");
    this.append(this.#note);

    this.#render();
  }

  get pattern() {
    return this.#bits.join("");
  }

  set pattern(p) {
    const n = this.#bits.length;
    const next = String(p).replace(/[^01]/g, "").slice(-n).padStart(n, "0");
    this.#bits = Array.from(next, Number);
    this.#render();
  }

  get value() {
    return parseInt(this.pattern, 2);
  }

  #flip(i) {
    this.#bits[i] ^= 1;
    this.#render();
    this.dispatchEvent(
      new CustomEvent("soroban-change", {
        bubbles: true,
        detail: { pattern: this.pattern, value: this.value, met: this.#met() },
      }),
    );
  }

  #met() {
    return this.#goal !== null && this.pattern === this.#goal;
  }

  #render() {
    const n = this.#bits.length;
    this.#bits.forEach((bit, i) => {
      const rod = this.#rods[i];
      rod.setAttribute("aria-pressed", bit ? "true" : "false");
      const which = n === 1 ? "bead" : `bead ${i + 1} of ${n}`;
      rod.setAttribute("aria-label", `${which}: ${bit ? "up, 1" : "down, 0"}`);
      this.#digits[i].textContent = String(bit);
    });
    if (this.#value) this.#value.textContent = `= ${this.value}`;
    const met = this.#met();
    this.classList.toggle("met", met);
    this.#note.textContent = met ? "That is it." : "";
  }
}

function el(tag, className, text) {
  const node = document.createElement(tag);
  node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

customElements.define("tera-soroban", TeraSoroban);
