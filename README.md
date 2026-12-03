# 寺子屋 terakoya

The school at the foot of the path: where someone who does not yet know what a
bit is becomes someone who can knock on a dojo door. The design is in
[Terakoya.md](Terakoya.md).

The terakoya is a website. Lessons are written in markdown and built into
static pages. The interactive devices (the soroban, the code cells) are small
scripts, and everything they need is served from the site itself, so the built
site works with no network.

## Build and read

    cargo run --release --manifest-path builder/Cargo.toml
    python3 tools/dev-server.py

Then open <http://localhost:8000>. The first line builds the site, and the
second serves it.

Building needs Rust and nothing from the network: the Rust libraries are in
`vendor/` (`tools/vendor-crates.sh` regathers them after a change). Pyodide (Python compiled to WebAssembly, which runs the Python cells
in the browser) is committed in `assets/vendor/pyodide/`, 13 MB, exactly as
its project released it. `tools/fetch-vendor.sh --check` proves that, and
the top of that script says how to move to a newer release.

`tools/dev-server.py` also compiles and runs the Rust cells, using the `rustc`
on your machine. It runs whatever program it is sent, with only a time and
memory limit, so it listens on your own machine alone and is for trying pages
out. Real students get the runner in a locked-down pod instead (below). To read the site without
it, any static file server will do (`python3 -m http.server -d dist 8000`);
everything works except the Rust cells.

`python3 tools/smoke.py` drives a real Firefox through the site and checks
that the beads move and that every code cell prints what its page says it
will. It needs `geckodriver` and a running server. It skips the Rust cells
when the server cannot run them.

`python3 tools/check-rust.py` checks the Rust cells with no browser and no
server: it compiles and runs each one with your `rustc` and compares the
result with the same expectations.

`python3 tools/check-placement.py` runs every program shown on the "Find your
place" page and checks that the answer marked right is what really happens.

`python3 tools/check-terms.py` checks the desks of the jj and shell pages
with the `jj` and `bash` on your machine: it sets each one out, does the page's task, and makes sure
every goal ends up met. The pages are written for jj 0.47.1, and it says
which jj it ran. Given `--in IMAGE` it does so inside the pod's own image,
which is the check to trust for the shell pages, and given `--cargo-in
IMAGE` it walks the cargo pages' desks inside the cargo pod's image.
Given `--kube-in IMAGE` it walks the Kubernetes pages' desks inside the
kube pod's image, each on a practice cluster started for it.

`python3 tools/signoff.py` shows which pages their master has read and
signed off, which have been changed since they were signed, and which are
still to read. `python3 tools/signoff.py sign 06-changes/01` signs one off.
The record is `signed-off.toml`; the top of the script says the rest.

## Layout

| Path | What it holds |
|---|---|
| `pages/` | The lessons, one folder per subject, plus `subjects.toml`, which names the paths and subjects |
| `pages/oku/` | The inner rooms: pages off the path, reached through doors |
| `assets/` | Styles, scripts and images, copied into the site as they are |
| `credits.toml` | Author, licence and source for every image |
| `builder/` | The Rust program that turns the above into `dist/` |
| `server/` | The Rust program that serves `dist/` and keeps the ledger |
| `runner/` | The Rust program that compiles and runs students' Rust |
| `keeper/` | The Rust program that gives each student a runner pod of their own |
| `terminal/` | The Rust program that holds a student's shell, for the jj path's terminal window |
| `PLAN.md` | What is agreed but not yet built |
| `signed-off.toml` | Which pages their master has read and signed off |
| `BILL-OF-MATERIALS.md` | Every outside thing the school is made of: version, source, licence |
| `vendor/`, `.cargo/` | The Rust libraries' source, so that nothing is fetched to build |
| `deploy/` | Putting it all on a k3s cluster |
| `Containerfile`, `Containerfile.runner`, `Containerfile.jj`, `Containerfile.cargo`, `Containerfile.kube` | The container images |
| `kube/` | What the kube pod's image is given besides programs: kwokctl's settings, and the script that sets a desk's practice cluster |
| `editor/` | The source of the code editor's bundle, built only when it changes |
| `master/` | The model's standing orders and its certification battery |
| `tools/` | Fetching Pyodide, the development server, the tests |

## Paths

The school has a first path, which everything else stands on, and branches
off it, each leading to one dojo's door. `pages/subjects.toml` names them
(`[[path]]`, the first path first), and each subject says which path it is
on. The top of that file describes the settings.

The front page shows the first path and a card for each branch: what it
teaches, what it assumes and where it leads. Each path has a page of its own,
`path-<id>.html`, listing its subjects and pages, and the copybook is set
out path by path. What a branch assumes is advice and is never enforced. A
path may be announced before it has any pages. It is then shown apart from
the others, under "Still to come", dimmed and with nothing to follow, and it
has no page of its own until it has something to list.

A subject's folder and a page's address do not say which path they are on,
so a subject can be moved to another path without disturbing the ledger or
the sign-offs.

## Writing a page

A page is a markdown file that starts with a short front matter:

    +++
    title = "Beads up and down"
    summary = "A thing that is one of two ways. The bit."
    +++

Pages and subject folders are ordered by their numeric prefix. Besides plain
markdown, a page can use these blocks:

    ::: figure core-plane
    The caption, in markdown.
    :::

    ::: tehon
    The master's model. Also: copy, vary, master.
    :::

Where a page ends with what its reader should take away, that section is
headed `## <span lang="ja">心得</span> kokoroe · to carry with you`
(*kokoroe*: what the heart has grasped, the word for the precepts on a
dojo's wall). The jj pages end on the master's word and have no such
section.

A fenced code block whose language is `python-cell` or `rust-cell` becomes a
box the reader can edit and run. Leave it empty for the reader to fill. A
plain `python` or `text` block stays a read-only listing.

The box is CodeMirror, bundled into `assets/editor/editor.js`. That file is
generated and committed, and so is the terminal window's, beside it. Building
the site does not need Node. How the bundles were made, and how to make them
again, is in [editor/README.md](editor/README.md).

A page with code in it is written once per language ("brush"), as sibling
files: `01-naming.python.md` and `01-naming.rust.md`. Both are built. Opening
either one sets the reader's brush, and the pager follows it from then on.

Where the languages part ways, a page may be written for one brush only
(`04-one-owner.rust.md` has no Python sibling). Readers holding the other
brush are led past it.

`<tera-trace name="call.python"></tera-trace>` is a program walked through a
step at a time, with the stack and heap drawn beside it. Each walk is a file
in `assets/traces/`, in the format described at the top of
`assets/js/trace.js`.

`<tera-desk name="files"></tera-desk>` is the practice desk: a pretend
terminal that lives in the page, with pretend files, the everyday commands,
pipes and redirection, and a list of goals that tick off as the reader meets
them. It is not a real shell and touches nothing outside the page. Each desk
is set up from a file in `assets/desks/`, in the format described at the top
of `assets/js/desk.js`. It runs Python files in the browser; `rustc` and
compiled Rust programs go to `api/run`, like the Rust cells.

`<tera-term name="standing"></tera-term>` is a real terminal, for the jj
pages and the shell pages: a window in the page joined to a shell in a pod of the student's own,
with jj, git, nano and vim in it. Beside it the page draws the repository's
changes as jj has them (a shell page's desk leaves that picture out), and
ticks off goals. Each is set up from a file in
`assets/terms/`, in the format described at the top of `assets/js/term.js`.
It only works where the school has a sign-in door and pods to give
(`deploy/signin`); anywhere else the window says so and stays shut.

A page whose front matter says `side_path = true` is marked as one the
reader may walk past. A subject in `subjects.toml` may say the same, and
then all its pages are side paths: its path's letter does not wait for
them, and "Find your place" asks nothing about them.

`python3 tools/check-rooms.py` runs every code box in the oku rooms (below)
and checks that each does what its room says it will.

**Oku** (奥, the inner part of a house) are rooms off the path, for the
curious: what a stack really looks like in the machine, and the like. A room
is a page in `pages/oku/`, written like any other but in no subject. It has
no place in the pager, the copybook, the ledger or the letter. A page leads
to one with a door:

    ::: oku real-stack
    A line to say what is behind the door.
    :::

The door is drawn as the 奥 seal, in the margin where there is one, and its
words come into being as the reader reaches it. Write the line as the
question the room answers. Leave it out and the door shows the room's
summary. The room leads back to
the door its reader came in by (`assets/js/oku.js` says how), and
`oku/index.html`, which the front page leads to, lists every room. The rules: nothing on the path may depend on a
room; a room nobody has a door to fails the build; rooms may hold doors to
deeper rooms; and a room is not written per brush, so one that touches both
languages speaks of both. A room should give its reader something to do,
not only something to read.

A code box in a room is outside the copybook, so each one says in a comment
on the line before it what comes of running it as it stands
(`<!-- prints: ^42\n$ -->` or `<!-- fails: IndexError -->`). The comment
does not show on the page; `tools/check-rooms.py` and `tools/smoke.py` hold
the room to it.

`<tera-core size="4"></tera-core>` is a patch of core memory to practise
on: rings on wires, where half a pulse turns nothing and two halves turn
the one ring at the crossing. With `read` it shows the sense wire and reads
a ring the way it was really read, by wiping it. Its attributes are at the
top of `assets/js/core.js`.

`<tera-beadwork work="shift-left shift-right" start="00000101"></tera-beadwork>`
shows work done on the beads themselves, a step at a time: shifts and
rotations of one row, or `and`, `or`, `xor` and `not` settled column by
column. Step is its main control and Run plays the steps on a timer. Its
attributes are at the top of `assets/js/beadwork.js`.

`<tera-utf8 char="寺"></tera-utf8>` takes one character's bytes apart a
step at a time: it marks the beads that say what sort of byte each is, sets
them aside, joins what is left and reads it as the character's number. The
reader may type another character. Its attributes are at the top of
`assets/js/utf8.js`.

`<tera-scene name="walls"></tera-scene>` is a picture of boxes within boxes,
changed a step at a time, read from `assets/scenes/<name>.json` in the form
described at the top of `assets/js/scene.js`. A step may be a question,
answered by clicking a box; Step waits until the right one is clicked. The
containers pages use it, and a page's copybook counts a picture walked to
its end.

A page whose front matter says `reference = true` is for looking things
up: it has its place in the pager and the lists, but it is no page of the
copybook, so it needs nothing to practise on and is never filled, counted
or reported. The jj subject ends with one, holding every command.

Devices are written as HTML elements, for example
`<tera-soroban bits="8" show="places value"></tera-soroban>`. Its attributes
are documented at the top of `assets/js/soroban.js`.

## The copybook

The copybook is the student's record: pages filled and pages ahead, with no
marks. `assets/js/copybook.js` works out what there is to do on a page from
the page itself. Every code box, soroban and letters box inside a `::: copy`
or `::: vary` block counts, and so does every practice desk. The rules for
when each is done are at the top of that file. A page with none of these can
never be filled, so give every page at least one.

A code box that asks for a particular program can be given a rule, by
putting a `<tera-want>` element just before its code block:

    <tera-want prints="\b10\b" has="\bwhile\b"
               lacking="It runs, but it does not print the count yet."></tera-want>

The box then counts as done only when a program is run that prints, holds
or fails with what the rule says, and until then it tells the student what
is missing, in words and with no mark. The top of `assets/js/cell.js`
describes the rules. Keep them loose: a rule is there to tell an attempt at
the task from no attempt, and any honest answer should pass. Boxes that are
only there to be read and run, and devices to be explored, need none.

`python3 tools/check-wants.py` proves every rule: an honest answer (kept in
`tools/want-answers.toml`) meets it, and neither the box as it starts nor
an idle program does.

What the student writes in a code box is kept and put back when they return.
`copybook.html` shows the whole book, counted for each brush separately.

The book itself is kept in the browser's own storage. When the site is
served by the terakoya's server (below), the script also reports which pages
are begun and filled, so that the shihan can see them.

## The server, and the shihan pages

`server/` is the terakoya's own server. It hands out the built site, keeps
the copybook ledger, and shows the ledger to the shihan. It does not run
Rust programs itself. If it is told where a runner is, it passes them on.

    cargo build --release --manifest-path server/Cargo.toml
    TERAKOYA_SHIHAN_KEY_FILE=/path/to/key server/target/release/terakoya-server

| Setting | Meaning | Default |
|---|---|---|
| `TERAKOYA_LISTEN` | address to listen on | `127.0.0.1:8000` |
| `TERAKOYA_SITE` | the built site | `dist` |
| `TERAKOYA_DATA` | folder holding `ledger.jsonl` | `data` |
| `TERAKOYA_SHIHAN_KEY_FILE` | file holding the shihan's key | none |
| `TERAKOYA_SHIHAN_KEY` | the key itself, if there is no file | none |
| `TERAKOYA_USER_HEADER` | request header naming the student | none |
| `TERAKOYA_NAME_HEADER` | headers giving the name to show for them | none |
| `TERAKOYA_RUNNER` | `host:port` of the Rust runner | none |

**The shihan pages** are at `/shihan/`: a roster of every copybook with its
length on the first path in each brush and on each branch, and a page per student showing each page as filled,
begun or ahead. The browser asks for a user name and password. Any user name
will do, and the password is the key. With no key set the pages are closed
to everyone. The key must be at least 16 characters. The server speaks plain
HTTP, so put TLS in front of it before the key crosses a network you do not
trust.

Where each student has a pod of their own (below), the roster also says
who is at a desk now and how many are taken.

**The ledger** is `ledger.jsonl`, one line per event, only ever added to:
`named`, `page_begun`, `page_filled`. Keep it on storage that lasts. It
holds page ids, times and names, and nothing a student wrote. The roster
page has a link that saves a copy of it.

**Who a student is.** By default a copybook is known by a random id made in
the student's browser, and carries whatever name they write on the cover of
`copybook.html`. That name is not checked. If something trustworthy guards
the door and names the user in a request header, set `TERAKOYA_USER_HEADER`
to that header's name and the server will use it, ignoring names sent by
browsers. Only do so if nothing but that guard can set the header.
`TERAKOYA_NAME_HEADER` may list further headers, with commas, that give a
name to show for the student; the first one present is used. A sign-in door
that does all this is in `deploy/signin`, and `tools/try-signin.sh` runs it
on your own machine with a stand-in sign-in service.

**What it proves.** Every line is what a browser reported. The server did
not watch the work. Until checks run on the server, a filled page is the
student's word and no more.

`cargo test --manifest-path server/Cargo.toml` tests the server by itself.
`tools/smoke.py` tests it through the browser when pointed at it, and reads
the shihan pages too if `TERAKOYA_SHIHAN_KEY` is set to the server's key.

## The runner

`runner/` compiles and runs the Rust programs students write. It answers
`POST /api/run`, the same request `tools/dev-server.py` answers, with limits
on time, memory, file size and processes around each program.

It runs strangers' code, and it counts on the container around it for the
rest: no network, a read-only file system, a user who owns nothing. Do not
start it on a machine you care about outside such a container. The top of
`runner/src/main.rs` says exactly what it does and does not guard against.

Students' browsers never reach it. The server passes programs on when
`TERAKOYA_RUNNER` is set, and answers 404 for `api/run` when it is not.

`cargo test --manifest-path runner/Cargo.toml` tests it with the `rustc` on
your machine.

On a cluster with a sign-in door, each student gets a runner in a pod of
their own. `keeper/` does that: the server sends it each program with the
student's sign-in name, and it starts, uses and removes the pods.
`cargo test --manifest-path keeper/Cargo.toml` tests its reasoning against a
pretend cluster; [deploy/README.md](deploy/README.md) describes the real
thing.

## On a cluster

`tools/build-image.sh` builds the container images, for arm64 unless told
otherwise: the site with its server, the runner with the Rust compiler, and
(asked for by name) the small one with jj for the terminal.
[deploy/README.md](deploy/README.md) takes them from there to a running
k3s cluster, and says what has not been proven yet.

## The letters of introduction

`letter.html` holds the letters a student carries up to the dojos: one for
the first path, and one for each branch that has words for it. The server
decides which are due. A path's letter is due when every page of that path
that a reader holding one brush walks is filled in the ledger (side paths
are not required). Each path is counted by itself, so a branch's letter does
not wait for the first path. The page then fills in the student's name, the
brush and the date of the last page. A branch with no page written for a
brush, like jj, has one letter, and it names no brush. A copybook with no
name on its cover gets no letter until it has one. With no server there is
no letter.

The first path's words are in `letter_html` in the builder, because they
differ by brush. A branch's are in `pages/subjects.toml` (`letter_to` and
`letter`), and the builder adds the opening and the close.

It rests on the ledger, so it proves what the ledger proves: that a browser
reported those pages filled.

## The master

The orders the school's model serves under, and the battery of probes that
certifies a model for them, are in [master/](master/README.md). Nothing in
this repository calls a model yet.

## Find your place

`placement.html` asks a few questions per subject and stops at the first one
the reader cannot answer, sending them to the page that question stands for.
Nothing is scored. The questions are in `pages/placement.toml`, which
explains its own format; the build checks that every question names a real
page and that every subject has one. It never marks the copybook.

The same questions are offered again at the end of each subject, as
`check-<subject>.html`: "Check yourself". The last page of a subject links
to it. It is never required. A question missed or left names the page it
came from as worth another look, and that is all: there is no mark and no
count, the right answers are not shown, and nothing is kept, in the browser
or anywhere else. A subject with no questions has none.

## Photos

Every image in `assets/img/` must have an entry in `credits.toml` naming its
author, licence and source. The build fails otherwise, and it fails if a page
asks for a figure that has no entry. The credit is printed under the photo and
again on the site's credits page.
