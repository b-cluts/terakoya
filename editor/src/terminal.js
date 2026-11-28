// The terakoya's terminal window: xterm.js, bundled into one file
// (assets/editor/terminal.js) with its stylesheet inside.
//
// This file is the SOURCE of that bundle. Changing it changes nothing on the
// site until the bundle is built again: see editor/README.md.
//
// It only draws a terminal and reports keystrokes. Where the keystrokes go
// and where the output comes from is the page's business
// (assets/js/term.js).

import { Terminal } from "@xterm/xterm";
import { FitAddon } from "@xterm/addon-fit";
import css from "@xterm/xterm/css/xterm.css";

let styled = false;

// makeTerminal({ parent, onData, onResize, label }) puts a terminal in
// `parent` and returns:
//   write(bytes)   draw what the shell sent (a Uint8Array)
//   fit()          resize to the box it is in
//   focus(), clear()
//   cols, rows     its size now, in characters
// onData(text) is called with what the student types; onResize(cols, rows)
// when its size changes.
export function makeTerminal({ parent, onData, onResize, label }) {
  if (!styled) {
    const sheet = document.createElement("style");
    sheet.textContent = css;
    document.head.append(sheet);
    styled = true;
  }
  // Colours come from the site's stylesheet, so the terminal matches the
  // code boxes. xterm wants real colours, not CSS variables, so they are
  // read once here.
  const look = getComputedStyle(parent);
  const colour = (name, otherwise) => look.getPropertyValue(name).trim() || otherwise;
  const term = new Terminal({
    cols: 80,
    rows: 20,
    convertEol: false,
    cursorBlink: true,
    fontFamily: colour("--mono", "monospace"),
    fontSize: 13,
    scrollback: 2000,
    theme: {
      background: colour("--term-bg", "#1d1f21"),
      foreground: colour("--term-fg", "#e6e1d6"),
      cursor: colour("--term-fg", "#e6e1d6"),
      selectionBackground: colour("--term-select", "#5a5f66"),
      // "Bright black" is what programs use for dimmed text, jj among them.
      // The usual shade is too faint to read on this background.
      brightBlack: colour("--term-dim", "#958b7a"),
    },
  });
  const fit = new FitAddon();
  term.loadAddon(fit);
  term.open(parent);
  if (label) term.textarea?.setAttribute("aria-label", label);
  term.onData((text) => onData?.(text));
  term.onResize(({ cols, rows }) => onResize?.(cols, rows));
  return {
    write: (bytes) => term.write(bytes),
    fit: () => {
      try {
        fit.fit();
      } catch {
        // not laid out yet
      }
    },
    focus: () => term.focus(),
    clear: () => term.reset(),
    get cols() {
      return term.cols;
    },
    get rows() {
      return term.rows;
    },
    // What is on the screen, as text: for tests, and for nothing else.
    text: () => {
      const lines = [];
      const buffer = term.buffer.active;
      for (let i = 0; i < buffer.length; i++) lines.push(buffer.getLine(i)?.translateToString(true) ?? "");
      return lines.join("\n").replace(/\n+$/, "");
    },
  };
}
