// The letters of introduction (letter.html).
//
// There is a letter for the first path and one for each branch that has
// words for it. The words are in the page, each letter inside its own
// <template id="letter-<path>">, written by the builder. This script asks
// the school's server which letters are due and for whom, and fills in the
// name, the brush and the date. The server decides from its ledger: a
// letter is due for a path when every page of it that a reader holding one
// brush walks is filled (side paths are not required). A path with no page
// written for a brush has one letter, and it names no brush.
//
// With no server there is no ledger and no letter, and the page says so.

const page = document.querySelector("article.letter-page");
if (page) write(page);

async function write(page) {
  const state = page.querySelector(".letter-state");
  const say = (text, link) => {
    state.textContent = text;
    if (link) {
      const a = document.createElement("a");
      a.href = link[0];
      a.textContent = link[1];
      state.append(" ", a, ".");
    }
  };

  let id = null;
  try {
    id = localStorage.getItem("copybook-id");
  } catch {
    // Treated below as having no copybook.
  }
  let found = null;
  try {
    const response = await fetch(new URL("../../api/copybook/letter", import.meta.url), {
      headers: id ? { "X-Copybook-Id": id } : {},
    });
    if (response.ok) found = await response.json();
    else if (response.status !== 400) throw new Error(String(response.status));
  } catch {
    return say("Letters are written from the school's own record, and this copy of the school keeps none.");
  }

  const template = (letter) => page.querySelector(`template#letter-${CSS.escape(String(letter.path))}`);
  const due = (found?.letters || []).filter((letter) => letter.due && template(letter));
  if (!due.length) {
    // Say how far along the nearest one is: of those begun, the fullest.
    const nearest = (found?.letters || [])
      .filter((letter) => letter.of && template(letter))
      .sort((a, b) => b.filled / b.of - a.filled / a.of)[0];
    const where = nearest
      ? `: so far, ${nearest.filled} of ${nearest.of} pages of ${nearest.path_title}` +
        (nearest.brush ? ` with the ${nearest.brush_name} brush.` : ".")
      : ".";
    return say("No letter is written for you yet. One is written when every page of a path is filled" + where, [
      "copybook.html",
      "Open your copybook",
    ]);
  }
  if (!found.name) {
    return say("Your letter is ready but for one thing: it has no name to carry.", [
      "copybook.html",
      "Write your name on the cover",
    ]);
  }

  state.remove();
  const print = page.querySelector(".letter-print");
  for (const letter of due) {
    const sheet = template(letter).content.cloneNode(true);
    sheet.querySelector(".l-name").textContent = found.name;
    // A letter for a path with no brush of its own names none.
    if (letter.brush) sheet.querySelector(".l-brush").textContent = letter.brush_name;
    else sheet.querySelector(".l-with")?.remove();
    sheet.querySelector(".l-date").textContent = longDate(letter.on);
    const side = sheet.querySelector(".l-side");
    if (side && letter.side?.length) side.hidden = false;
    else side?.remove();
    for (const part of sheet.querySelectorAll("[data-lang]")) {
      if (part.dataset.lang !== letter.brush) part.remove();
    }
    print.before(sheet);
  }
  print.hidden = false;
  print.querySelector("button").addEventListener("click", () => window.print());
  page.querySelector(".letter-small").hidden = false;
}

// "2026-11-28" as "28 November 2026".
function longDate(day) {
  const [y, m, d] = String(day).split("-").map(Number);
  const months = ["January", "February", "March", "April", "May", "June", "July", "August", "September",
    "October", "November", "December"];
  return months[m - 1] ? `${d} ${months[m - 1]} ${y}` : String(day);
}
