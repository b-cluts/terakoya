// "Find your place" — a few questions that end at the first page a reader
// does not yet know, and send them there.
//
// The page itself is written by the builder from pages/placement.toml: one
// hidden <section class="sheet"> per subject, holding <fieldset
// class="question"> elements that carry
//
//   data-answer="2"                 which choice is right, counting from 0
//   data-href-python, data-href-rust
//                                   the page the question stands for
//   data-title                      that page's title
//   data-lang="rust"                if it is asked of one brush only
//
// Sheets are shown one at a time. The first question missed, or answered "I
// do not know yet", ends it. Nothing is scored and no tally is shown: the
// only result is a page to begin at. The right answers are in the page for
// anyone who looks. That is fine. It is a signpost, not a gate, and every
// page of the school stays open whatever it says.
//
// The result is remembered in localStorage under "placement", as
// { brush, href, title, at } or { brush, all: true, at }, so that the index
// can remind the reader where they were pointed. It never touches the
// copybook: a page walked past is not a page filled.

const KEY = "placement";
const NAMES = { python: "Python", rust: "Rust" };

function recall() {
  try {
    return JSON.parse(localStorage.getItem(KEY));
  } catch {
    return null;
  }
}

function make(tag, text, className) {
  const node = document.createElement(tag);
  if (text) node.textContent = text;
  if (className) node.className = className;
  return node;
}

function test(root) {
  const start = root.querySelector(".place-start");
  const sheets = [...root.querySelectorAll(".sheet")];
  const result = root.querySelector(".place-result");
  let brush = null;

  const asked = (sheet) =>
    [...sheet.querySelectorAll(".question")].filter((q) => !q.dataset.lang || q.dataset.lang === brush);

  const open = (n) => {
    sheets.forEach((sheet, i) => (sheet.hidden = i !== n));
    sheets[n].querySelector("h2").scrollIntoView({ block: "start" });
  };

  const finish = (missed, known) => {
    for (const sheet of sheets) sheet.hidden = true;
    result.replaceChildren();
    const found = { brush, at: new Date().toISOString() };
    if (missed) {
      const href = missed.getAttribute(`data-href-${brush}`);
      Object.assign(found, { href, title: missed.dataset.title });
      result.append(make("h2", "Begin here"));
      const where = make("p", "", "begin");
      const link = make("a", missed.dataset.title);
      link.href = href;
      where.append(link);
      result.append(where);
      result.append(
        make(
          "p",
          known.length
            ? `You had an answer for everything about ${known.join(", ")}. This page is the first whose ` +
                "question you did not have, so it is the first that should teach you something."
            : "This page is the first whose question you did not have, so it is the first that should teach you something.",
        ),
      );
      result.append(
        make(
          "p",
          "A handful of questions cannot know you well. If the page is too easy, go on. If it leans " +
            "on something you have not met, go back a page. Every page is open, and nobody is counting.",
        ),
      );
    } else {
      found.all = true;
      result.append(make("h2", "Walk on"));
      result.append(
        make(
          "p",
          "You had an answer for every question. Little in this school would be new to you, and the " +
            "dojos further up the path are the place for you.",
        ),
      );
      const stay = make("p", "The pages are still here if you want any of them: ");
      const link = make("a", "the whole school");
      link.href = "index.html";
      stay.append(link, ".");
      result.append(stay);
    }
    const again = make("button", "Ask me again", "place-again");
    again.type = "button";
    again.addEventListener("click", () => location.reload());
    const last = make("p");
    last.append(again);
    result.append(last);
    try {
      localStorage.setItem(KEY, JSON.stringify(found));
    } catch {
      // The answer is on the screen; it need not be remembered.
    }
    result.hidden = false;
    result.focus();
    result.scrollIntoView({ block: "start" });
  };

  for (const button of root.querySelectorAll(".pick-brush")) {
    button.addEventListener("click", () => {
      brush = button.dataset.pick;
      document.documentElement.dataset.brush = brush;
      try {
        localStorage.setItem("brush", brush);
      } catch {
        // The choice still holds for this visit.
      }
      start.hidden = true;
      open(0);
    });
  }

  sheets.forEach((sheet, n) => {
    const note = sheet.querySelector(".sheet-note");
    sheet.querySelector(".sheet-done").addEventListener("click", () => {
      const questions = asked(sheet);
      const chosen = questions.map((q) => q.querySelector("input:checked"));
      const blank = chosen.findIndex((c) => !c);
      if (blank >= 0) {
        note.textContent = "Answer each one before going on. “I do not know yet” is an answer.";
        questions[blank].scrollIntoView({ block: "center" });
        return;
      }
      note.textContent = "";
      const missed = questions.find((q, i) => chosen[i].value !== q.dataset.answer);
      const known = sheets.slice(0, n).map((s) => s.dataset.subject);
      if (missed) finish(missed, known);
      else if (n + 1 < sheets.length) open(n + 1);
      else finish(null, known);
    });
  });
}

// On the index: a reminder of where the questions pointed last time.
function remind(line) {
  const found = recall();
  if (!found || !NAMES[found.brush]) return;
  if (found.all) {
    line.textContent = "Last time, you had an answer for all of its questions.";
  } else if (typeof found.href === "string" && /^[\w.\/-]+\.html$/.test(found.href)) {
    line.textContent = `Last time, with the ${NAMES[found.brush]} brush, it pointed you to `;
    const link = make("a", String(found.title));
    link.href = found.href;
    line.append(link, ".");
  } else return;
  line.hidden = false;
}

const page = document.querySelector("article.placement");
if (page) test(page);
const line = document.querySelector(".door .placed");
if (line) remind(line);
