# 寺子屋 terakoya

The school at the foot of the path: where someone who does not yet know what a
bit is becomes someone who can knock on a dojo door. The design is in
[Terakoya.md](Terakoya.md).

The terakoya is a website. Lessons are written in markdown and built into
static pages; the interactive devices (the soroban, and later the code cells)
are small scripts with no outside dependencies, so the built site works with no
network.

## Build and read

    cargo run --release --manifest-path builder/Cargo.toml
    python3 -m http.server -d dist 8000

Then open <http://localhost:8000>.

## Layout

| Path | What it holds |
|---|---|
| `pages/` | The lessons, one folder per subject, plus `subjects.toml` |
| `assets/` | Styles, scripts and images, copied into the site as they are |
| `credits.toml` | Author, licence and source for every image |
| `builder/` | The Rust program that turns the above into `dist/` |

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

Devices are written as HTML elements, for example
`<tera-soroban bits="8" show="places value"></tera-soroban>`. Its attributes
are documented at the top of `assets/js/soroban.js`.

## Photos

Every image in `assets/img/` must have an entry in `credits.toml` naming its
author, licence and source. The build fails otherwise, and it fails if a page
asks for a figure that has no entry. The credit is printed under the photo and
again on the site's credits page.
