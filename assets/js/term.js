// <tera-term> — a real terminal in the page, joined to a shell in a pod of
// the student's own, with jj in it. The jj pages use it, and the shell
// pages, which have no use for the picture of the repository.
//
// Unlike <tera-desk>, nothing here is pretend. What is typed goes to a real
// shell; editors work; jj is the real jj. The school's server passes it all
// along (server/, keeper/, terminal/), and only does so for a student who
// has signed in. On a copy of the school with no such server, the window
// says so and stays shut.
//
// Attribute:
//   name="first-change"   which desk to set, read from assets/terms/<name>.json
//
//   {
//     "setup": "jj git init . && echo hello > page.txt",
//     "goals": [ { "say": "Describe the change", "check": "jj log ... | grep -q ..." } ],
//     "walk":  [ "jj describe -m 'the last line'" ]
//   }
//
// "setup" is a shell script run in an empty folder before the student's
// shell starts there. A goal's "check" is a shell script run in the same
// folder; the goal is met when it succeeds. Once met it stays met. Checks
// are run after the terminal has gone quiet, so keep them quick, and give
// jj `--ignore-working-copy` unless the check must see edits the student has
// not yet shown to jj: without it the check itself makes jj take a snapshot,
// which then appears in the student's operation log.
//
// The shell writes every line it is given to ~/.bash_history as it goes, so
// a check can also ask what has been run:
//   grep -Eq '^ *jj +log' ~/.bash_history
//
// "walk" is not used by the page. It is the commands of someone doing the
// page's task, for tools/check-terms.py, which sets the desk out with the
// real jj, walks the walk, and makes sure every goal ends up met. Give
// every desk one, with plain commands in place of anything done in an
// editor. "keys" may hold the very keystrokes of doing it the page's way,
// where that way cannot be written as commands (a chooser that fills the
// screen); tools/signin-check.py types them at the real terminal. "also"
// may hold further walks (a list of lists): other ways a
// student might go through the page, each of which must end the same.
//
// Beside the terminal the element draws the repository's changes as jj has
// them, redrawn whenever the terminal goes quiet. A desk that says
// `"picture": false` has no such picture: it is a terminal and its goals.
// `"pod": "cargo"` asks for the pod that holds the Rust toolchain in place
// of the one that holds jj (the last pages of the sabi branch), and
// `"pod": "kube"` for the one that holds kubectl and a practice cluster
// (the cluster half of the helm branch).
// `"page"` names the page a desk is on, where that is not the jj page of
// the desk's own name ("shell/real-prompt"); only the tests read it.
//
// Event:
//   desk-change       detail: { met: true } once every goal has been met
//                     (the same event the practice desk raises)

import { makeTerminal } from "../editor/terminal.js";

// Three kinds of pod hold a terminal: the jj pod, and the cargo and kube
// pods, which a desk asks for with `"pod"`. Each answers at its own address.
// What the keeper answers when the school runs without this kind of pod
// (keeper/src/main.rs has the same words).
const NO_SUCH_DESK = "no desk of this kind in this school";

const APIS = {
  jj: new URL("../../api/term/", import.meta.url),
  cargo: new URL("../../api/cargo/", import.meta.url),
  kube: new URL("../../api/kube/", import.meta.url),
};

// One line per change, fields parted by tabs: see parse() below.
const STATE =
  `jj log --ignore-working-copy --no-graph -r 'all()' -T '` +
  `commit_id.short(12) ++ "\\t" ++ parents.map(|p| p.commit_id().short(12)).join(",") ++ "\\t" ++ ` +
  `change_id.short(8) ++ "\\t" ++ change_id.shortest() ++ "\\t" ++ ` +
  `if(current_working_copy,"@","") ++ if(immutable,"i","") ++ if(empty,"e","") ++ if(conflict,"c","") ++ if(divergent,"d","") ++ ` +
  `"\\t" ++ bookmarks.join(",") ++ "\\t" ++ json(description.first_line()) ++ ` +
  `"\\t" ++ remote_bookmarks.join(",") ++ "\\t" ++ json(author.name()) ++ "\\n"' 2>/dev/null`;

// The name the pod gives the student to jj (terminal/src/main.rs). A change
// by anyone else is labelled with its author's name.
const STUDENT = "A Student";

const escapeHtml = (text) =>
  String(text).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);

async function askAt(api, what, body, query = "") {
  const response = await fetch(new URL(what + query, api), {
    method: body === undefined ? "GET" : "POST",
    headers: body === undefined ? {} : { "Content-Type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  let answer = null;
  try {
    answer = await response.json();
  } catch {
    // not ours: a plain file server's 404 page, or a sign-in page
  }
  return { status: response.status, answer };
}

function parse(text) {
  return text
    .split("\n")
    .filter(Boolean)
    .map((line) => {
      const [id, parents, change, prefix, flags, bookmarks, said, remotes = "", by = '""'] = line.split("\t");
      let description = "";
      let author = "";
      try {
        description = JSON.parse(said);
        author = JSON.parse(by);
      } catch {
        // a line that is not ours
      }
      return {
        id,
        parents: parents ? parents.split(",") : [],
        change,
        prefix,
        here: flags.includes("@"),
        fixed: flags.includes("i"),
        empty: flags.includes("e"),
        conflict: flags.includes("c"),
        divergent: flags.includes("d"),
        // When a bookmark is in dispute ("main??"), jj lists the places it
        // might stand among the local ones. Those are shown as remotes.
        bookmarks: bookmarks ? bookmarks.split(",").filter((b) => !b.includes("@")) : [],
        // Where a bookmark stands on a remote. "@git" is jj's own
        // book-keeping and says nothing a student needs.
        remotes: remotes ? remotes.split(",").filter((r) => !r.endsWith("@git")) : [],
        author,
        description,
      };
    });
}

// Gives each change a row (jj's own order: children above parents) and a
// lane, so that lines can be drawn from each change down to its parents.
function layout(changes) {
  const lanes = []; // lanes[i]: the id of the change expected next in lane i
  const at = new Map();
  changes.forEach((change, row) => {
    let lane = lanes.indexOf(change.id);
    if (lane < 0) {
      lane = lanes.indexOf(null);
      if (lane < 0) lane = lanes.length;
    }
    // Every lane waiting for this change ends here.
    lanes.forEach((id, i) => {
      if (id === change.id) lanes[i] = null;
    });
    at.set(change.id, { row, lane });
    change.parents.forEach((parent, n) => {
      if (lanes.includes(parent)) return;
      if (n === 0) lanes[lane] = parent;
      else {
        const free = lanes.indexOf(null);
        lanes[free < 0 ? lanes.length : free] = parent;
      }
    });
    while (lanes.length && lanes[lanes.length - 1] === null) lanes.pop();
  });
  return at;
}

function draw(changes) {
  const at = layout(changes);
  const lanes = Math.max(1, ...[...at.values()].map((p) => p.lane + 1));
  const ROW = 48;
  const LANE = 18;
  const x = (lane) => 12 + lane * LANE;
  // Level with the first line of each row's words, where the id is.
  const y = (row) => 15 + row * ROW;
  let lines = "";
  for (const change of changes) {
    const from = at.get(change.id);
    for (const parent of change.parents) {
      const to = at.get(parent);
      if (!to) continue;
      // Down the child's lane, then across to the parent's just above it.
      lines +=
        from.lane === to.lane
          ? `<path d="M${x(from.lane)} ${y(from.row)} V${y(to.row)}"/>`
          : `<path d="M${x(from.lane)} ${y(from.row)} V${y(to.row) - ROW / 2} L${x(to.lane)} ${y(to.row)}"/>`;
    }
  }
  let dots = "";
  let rows = "";
  for (const change of changes) {
    const { row, lane } = at.get(change.id);
    const kind = change.here ? "here" : change.fixed ? "fixed" : "plain";
    dots +=
      kind === "fixed"
        ? `<rect class="${kind}" x="${x(lane) - 4.5}" y="${y(row) - 4.5}" width="9" height="9" transform="rotate(45 ${x(lane)} ${y(row)})"/>`
        : `<circle class="${kind}" cx="${x(lane)}" cy="${y(row)}" r="${change.here ? 6 : 5}"/>`;
    const rest = change.change.slice(change.prefix.length);
    const said = change.description
      ? escapeHtml(change.description)
      : `<span class="unsaid">${change.fixed ? "the root: where every history begins" : "(no description set)"}</span>`;
    const tags = [
      change.here ? `<span class="tag here">@ you are here</span>` : "",
      change.empty && !change.fixed ? `<span class="tag">empty</span>` : "",
      change.conflict ? `<span class="tag conflict">conflict</span>` : "",
      change.author && change.author !== STUDENT
        ? `<span class="tag other">by ${escapeHtml(change.author)}</span>`
        : "",
      ...change.bookmarks.map((b) => `<span class="tag bookmark">${escapeHtml(b)}</span>`),
      ...change.remotes.map((r) => `<span class="tag remote">${escapeHtml(r)}</span>`),
    ].join("");
    rows += `<li style="height:${ROW}px;padding-left:${x(lanes - 1) + 16}px"${change.here ? ' class="here"' : ""}>
      <span class="id"><b>${escapeHtml(change.prefix)}</b>${escapeHtml(rest)}</span> ${tags}<br>
      <span class="said">${said}</span></li>`;
  }
  return `<div class="graph" style="height:${changes.length * ROW}px">
    <svg width="${x(lanes - 1) + 12}" height="${changes.length * ROW}" aria-hidden="true">${lines}${dots}</svg>
    <ol>${rows}</ol></div>`;
}

class TeraTerm extends HTMLElement {
  #spec = null;
  // Every request goes to the pod of the kind this desk asks for.
  #ask = (what, body, query) => askAt(APIS[this.#spec?.pod] || APIS.jj, what, body, query);
  #term = null;
  #session = null;
  #from = 0;
  #met = [];
  #typed = "";
  #sending = false;
  #quiet = null;
  #parts = null;
  #changes = [];

  async connectedCallback() {
    const name = this.getAttribute("name");
    this.classList.add("tera-term");
    try {
      const response = await fetch(new URL(`../terms/${name}.json`, import.meta.url));
      if (!response.ok) throw new Error(`no desk called ${name}`);
      this.#spec = await response.json();
    } catch (err) {
      this.textContent = `This terminal could not be set up: ${err.message}`;
      return;
    }
    const goals = this.#spec.goals || [];
    this.#met = goals.map(() => false);
    this.innerHTML = `
      <div class="bar"><span class="title">a terminal of your own</span>
        <button type="button" class="open">Open the terminal</button></div>
      <p class="word" role="status">Nothing is running yet. The terminal is a real one, started for you when you ask.</p>
      <div class="work" hidden>
        <div class="screen"></div>
        ${this.#spec.picture === false ? "" : `<div class="side"><p class="side-title">the changes, as jj has them</p><div class="changes"></div></div>`}
      </div>
      ${goals.length ? `<ul class="goals">${goals.map((g) => `<li>${escapeHtml(g.say)}</li>`).join("")}</ul>` : ""}`;
    this.#parts = {
      open: this.querySelector(".open"),
      word: this.querySelector(".word"),
      work: this.querySelector(".work"),
      screen: this.querySelector(".screen"),
      changes: this.querySelector(".changes"),
      goals: [...this.querySelectorAll(".goals li")],
    };
    this.#parts.open.addEventListener("click", () => this.open());
    new ResizeObserver(() => this.#term?.fit()).observe(this.#parts.screen);
  }

  #say(text) {
    this.#parts.word.textContent = text;
    this.#parts.word.hidden = !text;
  }

  // Starts (or starts afresh) the shell in the student's pod.
  async open() {
    const { open, work, screen } = this.#parts;
    open.disabled = true;
    this.#session = null;
    this.#say("Setting out your desk. The first time takes a few seconds.");
    if (!this.#term) {
      work.hidden = false;
      this.#term = makeTerminal({
        parent: screen,
        label: "terminal",
        onData: (text) => this.#type(text),
        onResize: (cols, rows) => this.#session && this.#ask("resize", { session: this.#session, cols, rows }),
      });
      this.#term.fit();
    }
    let found;
    try {
      found = await this.#ask("open", { setup: this.#spec.setup || "", cols: this.#term.cols, rows: this.#term.rows });
    } catch {
      found = { status: 0 };
    }
    open.disabled = false;
    if (found.status !== 200 || !found.answer?.session) {
      work.hidden = !this.#session && !this.#from;
      this.#say(
        found.status === 503
          ? "Every desk in the school is taken just now. Try again in a little while."
          : found.status === 500
            ? "Your desk could not be set out. Try once more; if it fails again, tell the shihan."
            : found.status === 404 && found.answer?.error === NO_SUCH_DESK
              ? "This school does not set out this desk. The page can still be read."
              : "This terminal needs the school's own server, and a student who has signed in. " +
              "This copy of the school is running without one, so the terminal stays shut. " +
              "The page can still be read.",
      );
      return;
    }
    this.#say("");
    open.textContent = "Begin afresh";
    this.#term.clear();
    this.#session = found.answer.session;
    this.#from = 0;
    this.#typed = "";
    this.#listen(this.#session);
    this.#look();
    this.#term.focus();
  }

  // Waits for output, draws it, and waits again, for as long as this
  // session is the one on screen.
  async #listen(session) {
    let misses = 0;
    while (this.#session === session) {
      let found;
      try {
        found = await this.#ask("output", undefined, `?session=${session}&from=${this.#from}`);
      } catch {
        found = { status: 0 };
      }
      if (this.#session !== session) return;
      if (found.status === 200 && found.answer) {
        misses = 0;
        const { data, to, ended } = found.answer;
        if (data) {
          this.#term.write(Uint8Array.from(atob(data), (c) => c.charCodeAt(0)));
          this.#settle();
        }
        this.#from = to;
        if (ended) return this.#over("The shell has ended. Begin afresh to start another.");
      } else if (found.status === 410) {
        return this.#over("Your desk was put away while you were gone. Begin afresh to set it out again.");
      } else if (++misses > 5) {
        return this.#over("The school stopped answering. Begin afresh when it is back.");
      } else {
        await new Promise((wait) => setTimeout(wait, 1000 * misses));
      }
    }
  }

  #over(text) {
    this.#session = null;
    this.#say(text);
  }

  // Keystrokes are sent in order, and those typed while one sending is in
  // the air go together in the next.
  async #type(text) {
    this.#typed += text;
    if (this.#sending || !this.#session) return;
    this.#sending = true;
    while (this.#typed && this.#session) {
      const data = this.#typed;
      this.#typed = "";
      try {
        await this.#ask("input", { session: this.#session, data });
      } catch {
        break;
      }
    }
    this.#sending = false;
  }

  // When the terminal has been quiet for a moment, look at the repository.
  #settle() {
    clearTimeout(this.#quiet);
    this.#quiet = setTimeout(() => this.#look(), 350);
  }

  async #look() {
    if (!this.#session) return;
    const goals = this.#spec.goals || [];
    const picture = this.#spec.picture !== false;
    const script = [
      picture ? STATE : "",
      'echo "@@goals"',
      ...goals.map((g) => `( ${g.check}\n) >/dev/null 2>&1; echo $?`),
    ].join("\n");
    let found;
    try {
      found = await this.#ask("check", { script });
    } catch {
      return;
    }
    if (found.status !== 200 || !found.answer) return;
    const [state, results = ""] = found.answer.stdout.split("@@goals\n");
    if (picture) {
      this.#changes = parse(state);
      this.#parts.changes.innerHTML = this.#changes.length
        ? draw(this.#changes)
        : `<p class="none">There is no repository here yet.</p>`;
    }
    results
      .split("\n")
      .filter(Boolean)
      .forEach((code, i) => {
        if (code === "0" && i < this.#met.length) this.#met[i] = true;
      });
    this.#met.forEach((met, i) => this.#parts.goals[i]?.classList.toggle("met", met));
    const all = goals.length > 0 && this.#met.every(Boolean);
    this.classList.toggle("met", all);
    if (all) this.dispatchEvent(new CustomEvent("desk-change", { bubbles: true, detail: { met: true } }));
  }

  // For the browser test.
  get screenText() {
    return this.#term ? this.#term.text() : "";
  }
  get changes() {
    return this.#changes;
  }
  get met() {
    return [...this.#met];
  }
  get running() {
    return this.#session !== null;
  }
  send(text) {
    return this.#type(text);
  }
}

customElements.define("tera-term", TeraTerm);
