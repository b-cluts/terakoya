# The code editor, and the terminal window

The boxes a student writes programs in are [CodeMirror 6](https://codemirror.net/),
an editor made of many small packages published on npm. The terminal window
of the jj pages is [xterm.js](https://xtermjs.org/), which comes the same
way. A browser cannot load either from those packages as they stand, and
the terakoya must work with no network. So the parts we use are joined into
one file each, ahead of time:

    assets/editor/editor.js      the code editor
    assets/editor/terminal.js    the terminal window

Those files are **generated**, and they are **committed** to the
repository, each with its checksum beside it (`editor.js.sha256`,
`terminal.js.sha256`). Building the site, serving it and reading it need
nothing from this folder: no Node, no npm, no network. You only come here to
change one of them.

Everything below says "the editor" and "the bundle"; it holds for both. One
build makes both files.

## What is where

| Path | What it is |
|---|---|
| `editor/src/editor.js` | The source: which CodeMirror parts are used, the keys, the colours. Written by hand. |
| `editor/src/terminal.js` | The source of the terminal window: xterm.js, its colours, and its stylesheet folded in. Written by hand. |
| `editor/package.json` | The npm packages needed, each at one exact version. |
| `editor/package-lock.json` | The exact version and checksum of every package those pull in. |
| `tools/build-editor.sh` | Builds the bundle, with Node inside a container. |
| `assets/editor/editor.js` | The bundle. Generated. Do not edit it by hand. |
| `assets/editor/editor.js.sha256` | Its checksum, written by the build. |
| `assets/editor/terminal.js`, `terminal.js.sha256` | The terminal window's bundle and checksum. Generated likewise. |

`editor/node_modules/` and `editor/out/` appear when you build. They are
ignored by version control and can be deleted at any time.

## How the bundle was made

On 2026-11-28, with:

- the official Node image `node:22-alpine` (Node 22.23.5), pinned in
  `tools/build-editor.sh` by its digest;
- the packages in `package.json`: `@codemirror/state` 6.7.6,
  `@codemirror/view` 6.44.2, `@codemirror/commands` 6.11.2,
  `@codemirror/language` 6.13.1, `@codemirror/lang-python` 6.2.1,
  `@codemirror/lang-rust` 6.0.2, `@lezer/highlight` 1.2.5; and for the
  terminal window `@xterm/xterm` 5.5.0 and `@xterm/addon-fit` 0.10.0;
- the bundler `esbuild` 0.28.2, run as `npm run build` (the full command is
  in `package.json`): one ES module, minified.

The build was run twice and gave the same bytes both times.

## Building it again

You need `podman` (or `docker`) and, for this step only, a network. Nothing
is installed on your machine: Node lives in the container and is gone when
the build ends.

    tools/build-editor.sh

That installs exactly the packages the lockfile names (`npm ci`), bundles
`src/editor.js`, and writes `assets/editor/editor.js` and its checksum.
With docker: `CONTAINER=docker tools/build-editor.sh`.

To confirm that the committed bundle is what the sources produce, without
changing anything:

    tools/build-editor.sh --check

Then, as after any change:

    cargo run --release --manifest-path builder/Cargo.toml
    python3 tools/smoke.py

and commit the source, the lockfile if it changed, the bundle and the
checksum **together**, so that the repository never holds a bundle that does
not match its sources.

## Changing the editor's behaviour

Edit `editor/src/editor.js` and build again. Its colours are not in that
file: they are the `--code-…` variables at the top of
`assets/css/terakoya.css`, once for light and once for dark, and changing
those needs no rebuild.

The rest of the site uses one function from the bundle, `makeEditor`,
described above its definition in `src/editor.js`. It is called from
`assets/js/cell.js` (the code boxes) and `assets/js/desk.js` (the practice
desk's `edit` box). If you change what `makeEditor` takes or returns, change
those two with it.

Two things are left out on purpose. There is no autocompletion, and brackets
do not close themselves: a student here is learning to type every stroke.
Tab indents, and Escape followed by Tab leaves the box, so the keyboard is
never trapped.

## Moving to newer versions

Do this when there is a reason to: a fault that a newer release mends, or a
security notice. CodeMirror 6 keeps its interfaces stable, so it is usually
uneventful, but run the browser test afterwards all the same.

**A newer CodeMirror or esbuild.** From the repository's root, open a shell
in the same container the build uses:

    podman run --rm -it -v "$PWD/editor":/work:Z -w /work \
        "$(sed -n 's/^NODE_IMAGE="\(.*\)".*/\1/p' tools/build-editor.sh)" sh

and inside it, for whichever packages are to move:

    npm install --save-exact @codemirror/view@latest
    npm install --save-exact --save-dev esbuild@latest
    exit

`--save-exact` keeps `package.json` to exact versions, and npm rewrites
`package-lock.json` to match. Then run `tools/build-editor.sh`, test, bring
the version list in this file up to date, and commit.

**Another language.** Install its package the same way (for example
`@codemirror/lang-javascript`), import it in `src/editor.js`, add it to
`LANGUAGES` there, and build.

**A newer Node.** Pull the tag you want and read its digest:

    podman pull docker.io/library/node:22-alpine
    podman image inspect docker.io/library/node:22-alpine --format '{{index .RepoDigests 0}}'

Put that `docker.io/library/node@sha256:…` value in `NODE_IMAGE` in
`tools/build-editor.sh`, with the tag and Node version in the comment
beside it, and build. Node's version seldom changes the bundle at all.

## Inside the airgap

Nothing here needs to cross. The bundle travels with the repository like any
other file. If the editor must ever be rebuilt where there is no network,
carry in the Node image (`podman save` / `podman load`) and a copy of
`editor/node_modules/` from a machine that has built it, and run
`npm run build` in the container by hand.
