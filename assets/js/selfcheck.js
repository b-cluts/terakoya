// "Check yourself" — a subject's questions, offered at the subject's end.
//
// The page is written by the builder (check-<subject>.html) from the same
// questions as "Find your place": <fieldset class="question"> elements that
// carry data-answer, data-href-python / data-href-rust, data-title and,
// where a question is for one brush only, data-lang.
//
// What it does: when asked, it looks over the answers and names the pages
// behind any question that was missed or left, as places worth another look.
//
// What it deliberately does not do:
//   - give a mark, a count or a score;
//   - show which answer was right;
//   - remember anything. Nothing is written to localStorage, nothing is sent
//     to the server, the copybook is not touched, and the shihan sees
//     nothing. Leave the page and the answers are gone.

const page = document.querySelector("article.selfcheck");

function make(tag, text) {
  const node = document.createElement(tag);
  if (text) node.textContent = text;
  return node;
}

if (page) {
  // The brush is whichever the reader last read a page in. One who has not
  // chosen yet is shown the first brush's questions, so that none appear twice.
  const root = document.documentElement;
  if (!root.dataset.brush) root.dataset.brush = "python";
  const brush = root.dataset.brush;

  const result = page.querySelector(".check-result");
  const asked = () => [...page.querySelectorAll(".question")].filter((q) => !q.dataset.lang || q.dataset.lang === brush);

  page.querySelector(".check-done").addEventListener("click", () => {
    // The pages behind what was missed, each once, in the order taught.
    const again = new Map();
    for (const question of asked()) {
      const chosen = question.querySelector("input:checked");
      if (chosen && chosen.value === question.dataset.answer) continue;
      again.set(question.getAttribute(`data-href-${brush}`), question.dataset.title);
    }
    result.replaceChildren();
    if (again.size) {
      result.append(make("h2", "Worth another look"));
      const list = make("ul");
      for (const [href, title] of again) {
        const item = make("li");
        const link = make("a", title);
        link.href = href;
        item.append(link);
        list.append(item);
      }
      result.append(list);
      result.append(
        make(
          "p",
          "Something on each of these pages has slipped, or was never quite caught. That is ordinary. " +
            "Go back to one, do its practice again, and it will stay longer the second time.",
        ),
      );
    } else {
      result.append(make("h2", "It has stayed with you"));
      result.append(make("p", "You had an answer for every one of these. Walk on."));
    }
    const onward = page.getAttribute(`data-next-${brush}`);
    const next = make("p");
    if (onward) {
      next.append("The path goes on at ");
      const link = make("a", page.getAttribute(`data-next-title-${brush}`));
      link.href = onward;
      next.append(link, again.size ? ", whenever you are ready. Nothing here holds you back." : ".");
    } else {
      next.append("This was the last subject on the path. ");
      const link = make("a", "Your copybook");
      link.href = "copybook.html";
      next.append(link, " shows how far you have come.");
    }
    result.append(next);
    const clear = make("button", "Clear my answers");
    clear.type = "button";
    clear.addEventListener("click", () => {
      for (const input of page.querySelectorAll("input:checked")) input.checked = false;
      result.hidden = true;
      page.querySelector(".question").scrollIntoView({ block: "start" });
    });
    const last = make("p");
    last.append(clear);
    result.append(last);
    result.hidden = false;
    result.focus();
    result.scrollIntoView({ block: "start" });
  });
}
