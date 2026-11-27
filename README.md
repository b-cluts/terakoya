# 寺子屋 terakoya

The school at the foot of the path: where someone who does not yet know what a
bit is becomes someone who can knock on a dojo door. The design is in
[Terakoya.md](Terakoya.md).

The terakoya is a website. Lessons are written in markdown and built into
static pages. The interactive devices (the soroban, the code cells) are small
scripts, and everything they need is served from the site itself, so the built
site works with no network.

## Build and read

    tools/fetch-vendor.sh
    cargo run --release --manifest-path builder/Cargo.toml
    python3 tools/dev-server.py

Then open <http://localhost:8000>.

The first line fetches Pyodide (Python compiled to WebAssembly, which runs the
Python cells in the browser). It is pinned to one release and checked against
a checksum, and it only needs running once. The second builds the site. The
third serves it.

`tools/dev-server.py` also compiles and runs the Rust cells, using the `rustc`
on your machine. It runs whatever program it is sent, with only a time and
memory limit, so it listens on your own machine alone and is for trying pages
out. Real students get a locked-down pod instead. To read the site without
it, any static file server will do (`python3 -m http.server -d dist 8000`);
everything works except the Rust cells.

`python3 tools/smoke.py` drives a real Firefox through the site and checks
that the beads move and that every code cell prints what its page says it
will. It needs `geckodriver` and a running server. It skips the Rust cells
when the server cannot run them.

`python3 tools/check-rust.py` checks the Rust cells with no browser and no
server: it compiles and runs each one with your `rustc` and compares the
result with the same expectations.

## Layout

| Path | What it holds |
|---|---|
| `pages/` | The lessons, one folder per subject, plus `subjects.toml` |
| `assets/` | Styles, scripts and images, copied into the site as they are |
| `credits.toml` | Author, licence and source for every image |
| `builder/` | The Rust program that turns the above into `dist/` |
| `tools/` | Fetching Pyodide, the development server, the browser test |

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

A fenced code block whose language is `python-cell` or `rust-cell` becomes a
box the reader can edit and run. Leave it empty for the reader to fill. A
plain `python` or `text` block stays a read-only listing.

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

A page whose front matter says `side_path = true` is marked as one the
reader may walk past.

Devices are written as HTML elements, for example
`<tera-soroban bits="8" show="places value"></tera-soroban>`. Its attributes
are documented at the top of `assets/js/soroban.js`.

## Photos

Every image in `assets/img/` must have an entry in `credits.toml` naming its
author, licence and source. The build fails otherwise, and it fails if a page
asks for a figure that has no entry. The credit is printed under the photo and
again on the site's credits page.
