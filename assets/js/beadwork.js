// <tera-beadwork> — work done on the beads themselves, shown a step at a time.
//
// It has two forms, and which one a page gets is settled by the first kind of
// work it names.
//
// Sliding (shift-left, shift-right, rotate-left, rotate-right): one row of
// beads. Each step moves every bead one column. On a shift the bead at the
// end falls off and a lowered bead comes in behind; on a rotation the bead
// that leaves one end comes back on at the other. The pattern and the number
// it makes are shown beneath, with the numbers the row has passed through.
//
// Two rows (and, or, xor, not): two rows of beads and an answer row that
// starts empty. Each step settles one column, lights it, and says the rule
// that settled it. `not` takes one row.
//
// In both forms the reader may click any bead to change the rows, Step is
// the main control, and Run plays the steps on a timer until the work is
// done (for sliding: once for each column, or until no bead is left up).
// Nothing moves until the reader asks.
//
// Attributes:
//   work="shift-left shift-right"
//                     the kinds of work offered, the first being chosen to
//                     begin with. When more than one is named the reader
//                     chooses among them with buttons. Kinds of the other
//                     form are left out.
//   bits="8"          number of columns (1 to 16; default 8 sliding, 4 for
//                     two rows)
//   start="00000101"  sliding: the row to begin with
//   first="0101" second="0011"
//                     two rows: the rows to begin with
//
// Event:
//   beadwork-change   after every step and every change of bead or work.
//                     detail: { work, pattern, answer, done }
//
// Properties and methods (the page's checks use these):
//   work              the kind of work chosen
//   pattern           sliding: the row as it stands. Two rows: the first row.
//   second            two rows: the second row
//   answer            two rows: the answer so far, with `.` for each column
//                     not yet settled
//   done              two rows: whether every column is settled
//   said              what the device last said
//   choose(work), step(), run(), stop(), again()

const MAX_BITS = 16;
const SLIDE_MS = 450;
const RUN_SLIDE_MS = 2000;
const RUN_ROWS_MS = 2800;

const KINDS = {
  "shift-left": { form: "slide", label: "shift left", dir: -1, round: false },
  "shift-right": { form: "slide", label: "shift right", dir: 1, round: false },
  "rotate-left": { form: "slide", label: "rotate left", dir: -1, round: true },
  "rotate-right": { form: "slide", label: "rotate right", dir: 1, round: true },
  and: { form: "rows", label: "and", word: "and", rows: 2, of: (a, b) => a & b },
  or: { form: "rows", label: "or", word: "or", rows: 2, of: (a, b) => a | b },
  xor: { form: "rows", label: "exclusive or", word: "xor", rows: 2, of: (a, b) => a ^ b },
  not: { form: "rows", label: "not", word: "not", rows: 1, of: (a) => a ^ 1 },
};

const still = () =>
  typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;

class TeraBeadwork extends HTMLElement {
  #built = false;
  #form = "slide";
  #kinds = [];
  #work = "shift-left";
  #n = 8;

  #a = []; // the row (sliding) or the first row
  #b = []; // the second row
  #out = []; // the answer: null until a column is settled
  #lit = -1; // the column last settled
  #from = []; // the row as the reader last set it, for Start again
  #trail = []; // sliding: the numbers passed through
  #lost = null; // sliding: { bit, side } of the bead that last fell off
  #steps = 0;
  #say = "";

  #moving = null; // timer of a slide still being shown
  #running = null; // timer of Run

  // nodes
  #ops = [];
  #rail = null;
  #layer = null;
  #beads = []; // sliding: n + 2 beads, one for each column and one for each end
  #rods = [];
  #digits = [];
  #cells = { a: [], b: [], out: [] };
  #labels = {};
  #values = {};
  #valueNode = null;
  #trailNode = null;
  #sayNode = null;
  #stepButton = null;
  #runButton = null;
  #againButton = null;

  connectedCallback() {
    if (this.#built) return; // already built; we were only moved
    this.#built = true;

    const named = (this.getAttribute("work") || "shift-left").split(/\s+/).filter((k) => KINDS[k]);
    const first = named[0] || "shift-left";
    this.#form = KINDS[first].form;
    this.#kinds = named.filter((k) => KINDS[k].form === this.#form);
    if (!this.#kinds.length) this.#kinds = [first];
    this.#work = this.#kinds[0];

    const wanted = parseInt(this.getAttribute("bits"), 10) || (this.#form === "slide" ? 8 : 4);
    this.#n = Math.min(MAX_BITS, Math.max(1, wanted));
    this.#a = this.#clean(this.getAttribute(this.#form === "slide" ? "start" : "first"));
    this.#b = this.#clean(this.getAttribute("second"));

    this.textContent = "";
    this.classList.add(this.#form);
    this.style.setProperty("--n", String(this.#n));

    if (this.#kinds.length > 1) {
      const ops = el("div", "ops");
      ops.setAttribute("role", "group");
      ops.setAttribute("aria-label", "kind of work");
      for (const kind of this.#kinds) {
        const button = el("button", "op", KINDS[kind].label);
        button.type = "button";
        button.addEventListener("click", () => this.choose(kind));
        ops.append(button);
        this.#ops.push({ kind, button });
      }
      this.append(ops);
    }

    const scroll = el("div", "scroll");
    if (this.#form === "slide") this.#buildSlide(scroll);
    else this.#buildRows(scroll);
    this.append(scroll);

    if (this.#form === "slide") {
      this.#valueNode = el("p", "value");
      this.#trailNode = el("p", "trail");
      this.append(this.#valueNode, this.#trailNode);
    }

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
    if (this.#moving) this.#settle();
  }

  // ------------------------------------------------------------- building

  #buildSlide(scroll) {
    const n = this.#n;
    const rail = el("div", "rail");
    rail.append(el("span", "tray left"), el("span", "tray right"), el("span", "wood"), el("span", "ring"));
    for (let i = 0; i < n; i++) {
      const slot = String(i + 1);
      const place = el("span", "place", String(2 ** (n - 1 - i)));
      place.style.setProperty("--slot", slot);
      const rod = el("button", "rod");
      rod.type = "button";
      rod.style.setProperty("--slot", slot);
      rod.addEventListener("click", () => this.#flip("a", i));
      const digit = el("span", "digit");
      digit.style.setProperty("--slot", slot);
      digit.setAttribute("aria-hidden", "true");
      rail.append(place, rod, digit);
      this.#rods.push(rod);
      this.#digits.push(digit);
    }
    const layer = el("div", "beads");
    for (let slot = 0; slot < n + 2; slot++) {
      const bead = el("span", "bead");
      bead.style.setProperty("--slot", String(slot));
      layer.append(bead);
      this.#beads.push(bead);
    }
    rail.append(layer);
    scroll.append(rail);
    this.#rail = rail;
    this.#layer = layer;
  }

  #buildRows(scroll) {
    const n = this.#n;
    const grid = el("div", "grid");
    grid.append(el("span", "label"));
    for (let i = 0; i < n; i++) grid.append(el("span", "place", String(2 ** (n - 1 - i))));
    grid.append(el("span", "is"));

    for (const row of ["a", "b", "out"]) {
      const label = el("span", `label row-${row}`);
      this.#labels[row] = label;
      grid.append(label);
      for (let i = 0; i < n; i++) {
        const cell = el("span", `cell row-${row}`);
        const rod = el(row === "out" ? "span" : "button", "rod");
        if (row !== "out") {
          rod.type = "button";
          rod.addEventListener("click", () => this.#flip(row, i));
        }
        const bead = el("span", "bead");
        rod.append(bead);
        const digit = el("span", "digit");
        digit.setAttribute("aria-hidden", "true");
        cell.append(rod, digit);
        grid.append(cell);
        this.#cells[row].push({ cell, rod, bead, digit });
      }
      const value = el("span", `is row-${row}`);
      this.#values[row] = value;
      grid.append(value);
    }
    scroll.append(grid);
  }

  // ------------------------------------------------------------ the reader

  get work() {
    return this.#work;
  }

  get pattern() {
    return this.#a.join("");
  }

  get second() {
    return this.#b.join("");
  }

  get answer() {
    return this.#out.map((bit) => (bit === null ? "." : bit)).join("");
  }

  get done() {
    return this.#form === "rows" && this.#out.every((bit) => bit !== null);
  }

  get said() {
    return this.#say;
  }

  choose(kind) {
    if (!this.#kinds.includes(kind) || kind === this.#work) return;
    this.stop();
    this.#work = kind;
    if (this.#form === "slide") {
      // The row stays as it stands; only what the next step does changes.
      if (this.#moving) this.#settle();
      this.#lost = null;
      this.#say = this.#opening();
      this.#render();
    } else {
      this.#fresh();
    }
    this.#tell();
  }

  step() {
    if (this.#form === "slide") this.#slide();
    else this.#settleColumn();
    this.#tell();
  }

  run() {
    if (this.#running || !this.#built) return;
    if (this.done) this.#fresh();
    let left = this.#n;
    const more = () => {
      if (this.#form === "rows") return !this.done;
      if (left <= 0) return false;
      return KINDS[this.#work].round || this.#a.includes(1);
    };
    if (!more()) {
      if (this.#form === "slide") {
        this.#say = "Every bead is down, so there is nothing to move. Click a bead to raise it.";
        this.#render();
      }
      return;
    }
    const tick = () => {
      this.step();
      left -= 1;
      if (more()) {
        this.#running = setTimeout(tick, this.#form === "slide" ? RUN_SLIDE_MS : RUN_ROWS_MS);
      } else {
        this.#running = null;
        this.#buttons();
      }
    };
    this.#running = setTimeout(tick, 0);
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
    if (this.#form === "slide") this.#a = [...this.#from];
    this.#fresh();
    this.#tell();
  }

  // --------------------------------------------------------------- working

  #clean(text) {
    const n = this.#n;
    return Array.from((text || "").replace(/[^01]/g, "").slice(-n).padStart(n, "0"), Number);
  }

  // Back to the beginning of the work, with the rows as they now stand.
  #fresh() {
    if (this.#moving) this.#settle();
    this.#out = new Array(this.#n).fill(null);
    this.#lit = -1;
    this.#from = [...this.#a];
    this.#trail = [number(this.#a)];
    this.#lost = null;
    this.#steps = 0;
    this.#say = this.#opening();
    this.#render();
  }

  #opening() {
    const kind = KINDS[this.#work];
    if (kind.form === "rows") {
      return "Step settles one column at a time, starting from the left. Click a bead to change a row.";
    }
    const way = kind.dir < 0 ? "left" : "right";
    return `Step moves every bead one column to the ${way}. Click a bead to change the row.`;
  }

  #flip(row, i) {
    this.stop();
    if (row === "a") this.#a[i] ^= 1;
    else this.#b[i] ^= 1;
    this.#fresh();
    this.#tell();
  }

  #slide() {
    if (this.#moving) this.#settle();
    const kind = KINDS[this.#work];
    const n = this.#n;
    const left = kind.dir < 0;
    const before = number(this.#a);
    const leaving = left ? this.#a[0] : this.#a[n - 1];
    const entering = kind.round ? leaving : 0;

    // Show the bead that is about to come in, waiting at its end, then move
    // the whole row of beads one column and put them back on their rods.
    const waiting = this.#beads[left ? n + 1 : 0];
    waiting.classList.remove("none", "lost");
    waiting.classList.toggle("up", entering === 1);
    this.#beads[left ? 0 : n + 1].classList.add("none");

    this.#a = left ? [...this.#a.slice(1), entering] : [entering, ...this.#a.slice(0, n - 1)];
    this.#lost = kind.round ? null : { bit: leaving, side: left ? "left" : "right" };
    this.#steps += 1;
    const after = number(this.#a);
    this.#trail.push(after);
    if (this.#trail.length > 9) this.#trail = this.#trail.slice(-9);

    const way = left ? "left" : "right";
    if (kind.round) {
      const other = left ? "right" : "left";
      this.#say =
        `Every bead moved one column ${way}, and the bead from the ${way}-hand end came back on at the ${other}. ` +
        "Nothing is lost.";
      if (same(this.#a, this.#from) && this.#steps % n === 0) {
        this.#say += ` After ${this.#steps} steps the row is back where it began.`;
      }
    } else if (leaving === 1) {
      this.#say =
        `Every bead moved one column ${way}. The bead that fell off the ${way}-hand end was up, so a 1 is lost: ` +
        (left
          ? `${before} became ${after}, which is not twice ${before}.`
          : `${before} became ${after}, and the odd one is gone.`);
    } else {
      this.#say =
        `Every bead moved one column ${way}, and the number ${left ? "doubled" : "halved"}: ` +
        `${before} became ${after}.`;
    }

    if (still()) {
      this.#render();
      return;
    }
    void this.#layer.offsetWidth;
    this.#layer.classList.add("moving");
    this.#layer.style.transform = `translateX(calc(var(--w) * ${kind.dir}))`;
    this.#moving = setTimeout(() => this.#settle(), SLIDE_MS);
  }

  // The slide has been shown: put every bead back on a rod.
  #settle() {
    clearTimeout(this.#moving);
    this.#moving = null;
    this.#render();
  }

  #settleColumn() {
    if (this.done) return;
    const kind = KINDS[this.#work];
    const i = this.#out.indexOf(null);
    const a = this.#a[i];
    const b = this.#b[i];
    const bit = kind.of(a, b);
    this.#out[i] = bit;
    this.#lit = i;

    const stand = (x) => (x ? "up" : "down");
    const where = `The column worth ${2 ** (this.#n - 1 - i)}: `;
    let rule;
    if (this.#work === "not") {
      rule = `${stand(a)}. Not swaps it, so the answer's bead is ${stand(bit)}.`;
    } else {
      const both = `${stand(a)} and ${stand(b)}. `;
      const goes = bit ? "so the answer's bead goes up." : "so the answer's bead stays down.";
      let why;
      if (this.#work === "and") why = a && b ? "Both are up, " : "They are not both up, ";
      else if (this.#work === "or") why = a || b ? (a && b ? "Both are up, " : "One of them is up, ") : "Neither is up, ";
      else if (a && b) why = "Both are up, which exclusive or shuts out, ";
      else why = a || b ? "Exactly one is up, " : "Neither is up, ";
      rule = both + why + goes;
    }
    this.#say = where + rule;
    if (this.done) {
      const made =
        this.#work === "not"
          ? `not ${this.pattern} makes ${this.answer}`
          : `${this.pattern} ${kind.word} ${this.second} makes ${this.answer}`;
      this.#say += ` Every column is settled: ${made}.`;
    }
    this.#render();
  }

  #tell() {
    this.dispatchEvent(
      new CustomEvent("beadwork-change", {
        bubbles: true,
        detail: { work: this.#work, pattern: this.pattern, answer: this.answer, done: this.done },
      }),
    );
  }

  // --------------------------------------------------------------- showing

  #render() {
    for (const { kind, button } of this.#ops) {
      button.setAttribute("aria-pressed", kind === this.#work ? "true" : "false");
    }
    if (this.#form === "slide") this.#renderSlide();
    else this.#renderRows();
    this.#sayNode.textContent = this.#say;
    this.#buttons();
  }

  #buttons() {
    const running = this.#running !== null;
    this.#runButton.textContent = running ? "Stop" : "Run";
    this.#stepButton.disabled = this.done;
    this.#againButton.disabled =
      this.#form === "slide" ? this.#steps === 0 : this.#out.every((bit) => bit === null);
  }

  #renderSlide() {
    const n = this.#n;
    const kind = KINDS[this.#work];
    // Put the beads back on their rods without their sliding up or down:
    // each bead now shows what its neighbour showed a moment ago.
    this.#layer.classList.add("at-rest");
    this.#layer.classList.remove("moving");
    this.#layer.style.transform = "";
    this.#a.forEach((bit, i) => {
      const bead = this.#beads[i + 1];
      bead.classList.toggle("up", bit === 1);
      bead.classList.remove("none", "lost");
      const rod = this.#rods[i];
      rod.setAttribute("aria-pressed", bit ? "true" : "false");
      rod.setAttribute("aria-label", `bead ${i + 1} of ${n}: ${bit ? "up, 1" : "down, 0"}`);
      this.#digits[i].textContent = String(bit);
    });
    for (const end of [0, n + 1]) {
      const bead = this.#beads[end];
      const side = end === 0 ? "left" : "right";
      const fell = this.#lost && this.#lost.side === side;
      bead.classList.toggle("none", !fell);
      bead.classList.toggle("up", Boolean(fell) && this.#lost.bit === 1);
      bead.classList.remove("lost");
      if (fell) {
        void bead.offsetWidth;
        bead.classList.add("lost"); // fades away where it fell
      }
    }
    void this.#layer.offsetWidth;
    this.#layer.classList.remove("at-rest");

    this.#rail.classList.toggle("round", kind.round);
    this.#valueNode.textContent = `${spaced(this.pattern)} = ${number(this.#a)}`;
    this.#trailNode.textContent = this.#trail.length > 1 ? this.#trail.join(" → ") : "";
  }

  #renderRows() {
    const kind = KINDS[this.#work];
    const one = kind.rows === 1;
    this.classList.toggle("one-row", one);
    this.#labels.a.textContent = one ? kind.label : "";
    this.#labels.b.textContent = one ? "" : kind.label;
    this.#labels.out.textContent = "makes";

    for (const row of ["a", "b"]) {
      const bits = row === "a" ? this.#a : this.#b;
      bits.forEach((bit, i) => {
        const { cell, rod, bead, digit } = this.#cells[row][i];
        bead.classList.toggle("up", bit === 1);
        rod.setAttribute("aria-pressed", bit ? "true" : "false");
        const which = one ? "the row" : row === "a" ? "first row" : "second row";
        rod.setAttribute("aria-label", `${which}, bead ${i + 1} of ${this.#n}: ${bit ? "up, 1" : "down, 0"}`);
        digit.textContent = String(bit);
        cell.classList.toggle("lit", i === this.#lit);
      });
      this.#values[row].textContent = `= ${number(bits)}`;
    }
    this.#out.forEach((bit, i) => {
      const { cell, bead, digit } = this.#cells.out[i];
      const was = bead.classList.contains("none");
      bead.classList.toggle("none", bit === null);
      if (bit === null) bead.classList.remove("up");
      else if (was && bit === 1) {
        void bead.offsetWidth; // so that it is seen to rise
        bead.classList.add("up");
      } else bead.classList.toggle("up", bit === 1);
      digit.textContent = bit === null ? "" : String(bit);
      cell.classList.toggle("lit", i === this.#lit);
    });
    this.#values.out.textContent = this.done ? `= ${number(this.#out)}` : "";
    this.classList.toggle("done", this.done);
  }
}

const number = (bits) => parseInt(bits.join(""), 2);
const same = (a, b) => a.join("") === b.join("");

// A long pattern is easier to read in fours, counted from the right.
function spaced(pattern) {
  return pattern.replace(/\B(?=(\d{4})+(?!\d))/g, " ");
}

function el(tag, className, text) {
  const node = document.createElement(tag);
  node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

function button(text, press) {
  const node = el("button", "do", text);
  node.type = "button";
  node.addEventListener("click", press);
  return node;
}

customElements.define("tera-beadwork", TeraBeadwork);
