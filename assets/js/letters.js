// <tera-letters> — type some text, see the bytes it is stored as.
//
// Each character is shown with its byte or bytes as a number, in hex, and as
// beads (bits). Characters outside the ASCII table take more than one byte;
// the bytes shown are the UTF-8 encoding, which is what TextEncoder produces.
//
// Attributes:
//   text="Hi"        the text to begin with
//   label="..."      the prompt above the box (default "Type something:")
//   max="16"         the longest text allowed, in characters (default 16)

let nextId = 0;

class TeraLetters extends HTMLElement {
  #input = null;
  #out = null;

  connectedCallback() {
    if (this.#input) return;
    const id = `tera-letters-${nextId++}`;
    this.textContent = "";

    const label = document.createElement("label");
    label.htmlFor = id;
    label.textContent = this.getAttribute("label") || "Type something:";

    this.#input = document.createElement("input");
    this.#input.id = id;
    this.#input.type = "text";
    this.#input.autocomplete = "off";
    this.#input.spellcheck = false;
    this.#input.maxLength = parseInt(this.getAttribute("max"), 10) || 16;
    this.#input.value = this.getAttribute("text") || "";
    this.#input.addEventListener("input", () => this.#render());

    this.#out = document.createElement("div");
    this.#out.className = "scroll";
    this.#out.setAttribute("aria-live", "polite");

    this.append(label, this.#input, this.#out);
    this.#render();
  }

  #render() {
    const encoder = new TextEncoder();
    // Iterating a string steps by whole characters, not by UTF-16 halves.
    const chars = Array.from(this.#input.value);
    if (chars.length === 0) {
      const p = document.createElement("p");
      p.className = "empty";
      p.textContent = "Nothing typed, so no bytes.";
      this.#out.replaceChildren(p);
      return;
    }

    const table = document.createElement("table");
    const head = table.createTHead().insertRow();
    for (const title of ["Character", "Number", "Hex", "Beads"]) {
      const th = document.createElement("th");
      th.textContent = title;
      head.append(th);
    }
    const body = table.createTBody();
    let total = 0;
    for (const ch of chars) {
      const bytes = Array.from(encoder.encode(ch));
      total += bytes.length;
      const row = body.insertRow();
      cell(row, "glyph", ch === " " ? "space" : ch);
      cell(row, "mono", bytes.map(String).join(" "));
      cell(row, "mono", bytes.map((b) => b.toString(16).toUpperCase().padStart(2, "0")).join(" "));
      cell(row, "mono", bytes.map((b) => b.toString(2).padStart(8, "0")).join(" "));
    }

    const sum = document.createElement("p");
    sum.className = "empty";
    const c = chars.length === 1 ? "1 character" : `${chars.length} characters`;
    const b = total === 1 ? "1 byte" : `${total} bytes`;
    sum.textContent = `${c}, ${b}.`;
    this.#out.replaceChildren(table, sum);
  }
}

function cell(row, className, text) {
  const td = row.insertCell();
  td.className = className;
  td.textContent = text;
}

customElements.define("tera-letters", TeraLetters);
