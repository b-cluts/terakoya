// The terakoya's code editor: CodeMirror 6, cut down to what a beginner's
// code box needs, and bundled into one file (assets/editor/editor.js).
//
// This file is the SOURCE of that bundle. Changing it changes nothing on the
// site until the bundle is built again: see editor/README.md.
//
// What is in: syntax colours for Python and Rust, line numbers, bracket
// matching, indentation that follows the language, undo.
// What is deliberately out: autocompletion, and brackets that close
// themselves. A student here is learning to type every stroke.

import { EditorSelection, EditorState } from "@codemirror/state";
import { EditorView, drawSelection, highlightSpecialChars, keymap, lineNumbers } from "@codemirror/view";
import { defaultKeymap, history, historyKeymap, indentLess, indentMore } from "@codemirror/commands";
import {
  HighlightStyle,
  bracketMatching,
  indentOnInput,
  indentUnit,
  syntaxHighlighting,
} from "@codemirror/language";
import { python } from "@codemirror/lang-python";
import { rust } from "@codemirror/lang-rust";
import { tags as t } from "@lezer/highlight";

const LANGUAGES = { python, rust };
const INDENT = 4;

// Colours come from the site's stylesheet, as CSS variables, so the editor
// follows the page into dark mode with no script.
const colours = HighlightStyle.define([
  { tag: [t.keyword, t.controlKeyword, t.definitionKeyword, t.moduleKeyword, t.operatorKeyword], color: "var(--code-keyword)" },
  { tag: [t.string, t.special(t.string), t.character], color: "var(--code-string)" },
  { tag: [t.number, t.bool, t.null], color: "var(--code-number)" },
  { tag: [t.comment, t.lineComment, t.blockComment], color: "var(--code-comment)", fontStyle: "italic" },
  { tag: [t.function(t.variableName), t.function(t.definition(t.variableName)), t.macroName], color: "var(--code-call)" },
  { tag: [t.typeName, t.className, t.namespace], color: "var(--code-type)" },
]);

const look = EditorView.theme({
  "&": { color: "var(--ink)", backgroundColor: "transparent", fontSize: "0.85rem" },
  "&.cm-focused": { outline: "2px solid var(--seal)", outlineOffset: "-2px" },
  ".cm-scroller": { fontFamily: "var(--mono)", lineHeight: "1.5" },
  ".cm-content": { caretColor: "var(--ink)", padding: "0.6rem 0" },
  ".cm-cursor": { borderLeftColor: "var(--ink)" },
  ".cm-gutters": { backgroundColor: "transparent", color: "var(--ink-soft)", border: "none", opacity: "0.7" },
  ".cm-lineNumbers .cm-gutterElement": { padding: "0 0.6rem 0 0.8rem" },
  "&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground": {
    backgroundColor: "var(--code-selection)",
  },
  "&.cm-focused .cm-matchingBracket": { backgroundColor: "var(--code-selection)", outline: "none" },
  "&.cm-focused .cm-nonmatchingBracket": { backgroundColor: "transparent", color: "var(--seal)" },
});

// Tab indents. With nothing selected it puts in spaces up to the next stop.
function tab(view) {
  const { state } = view;
  if (state.selection.ranges.some((r) => !r.empty)) return indentMore(view);
  view.dispatch(
    state.changeByRange((range) => {
      const column = range.head - state.doc.lineAt(range.head).from;
      const spaces = " ".repeat(INDENT - (column % INDENT));
      return {
        changes: { from: range.head, insert: spaces },
        range: EditorSelection.cursor(range.head + spaces.length),
      };
    }),
    { userEvent: "input", scrollIntoView: true },
  );
  return true;
}

// makeEditor({ parent, lang, doc, label, onChange, onRun }) puts an editor
// inside `parent` and returns { value (get and set), focus(), view }.
//
//   lang      "python" or "rust"; anything else gets no colours
//   doc       the text to begin with
//   label     what a screen reader calls the box
//   onChange  called with no arguments after the text changes, by typing or
//             by setting `value`
//   onRun     called on Ctrl+Enter (Cmd+Enter on a Mac)
//
// The keyboard is never trapped: Tab indents, but Escape and then Tab moves
// on to the next thing on the page. That is CodeMirror's own behaviour.
export function makeEditor({ parent, lang, doc = "", label = "Program", onChange, onRun }) {
  const language = LANGUAGES[lang];
  const view = new EditorView({
    parent,
    state: EditorState.create({
      doc,
      extensions: [
        lineNumbers(),
        highlightSpecialChars(),
        history(),
        drawSelection(),
        indentUnit.of(" ".repeat(INDENT)),
        EditorState.tabSize.of(INDENT),
        indentOnInput(),
        bracketMatching(),
        syntaxHighlighting(colours),
        look,
        language ? language() : [],
        keymap.of([
          { key: "Mod-Enter", run: () => (onRun?.(), true) },
          { key: "Tab", run: tab, shift: indentLess },
          ...defaultKeymap,
          ...historyKeymap,
        ]),
        EditorView.contentAttributes.of({ "aria-label": label, spellcheck: "false", autocapitalize: "off" }),
        EditorView.updateListener.of((update) => {
          if (update.docChanged) onChange?.();
        }),
      ],
    }),
  });
  return {
    view,
    get value() {
      return view.state.doc.toString();
    },
    set value(text) {
      view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: text } });
    },
    focus() {
      view.focus();
    },
  };
}
