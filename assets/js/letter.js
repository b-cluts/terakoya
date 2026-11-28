// The letter of introduction (letter.html).
//
// The letter's words are in the page, inside <template id="letter">, written
// by the builder. This script asks the school's server whether a letter is
// due and for whom, and fills in the name, the brush and the date. The
// server decides from its ledger: a letter is due for a brush when every
// page on that brush's path is filled (side paths are not required).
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

  const due = (found?.letters || []).filter((letter) => letter.due);
  if (!due.length) {
    const nearest = (found?.letters || []).sort((a, b) => b.filled / b.of - a.filled / a.of)[0];
    return say(
      "Your letter is not written yet. It is written when your copybook is full" +
        (nearest ? `: so far, ${nearest.filled} of ${nearest.of} pages with the ${nearest.brush_name} brush.` : "."),
      ["copybook.html", "Open your copybook"],
    );
  }
  if (!found.name) {
    return say("Your copybook is full, and your letter is ready but for one thing: it has no name to carry.", [
      "copybook.html",
      "Write your name on the cover",
    ]);
  }

  state.remove();
  const template = page.querySelector("#letter");
  const print = page.querySelector(".letter-print");
  for (const letter of due) {
    const sheet = template.content.cloneNode(true);
    sheet.querySelector(".l-name").textContent = found.name;
    sheet.querySelector(".l-brush").textContent = letter.brush_name;
    sheet.querySelector(".l-date").textContent = longDate(letter.on);
    if (letter.side.length) sheet.querySelector(".l-side").hidden = false;
    else sheet.querySelector(".l-side").remove();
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
