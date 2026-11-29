#!/usr/bin/env bash
# Fetches the one outside piece the site needs: Pyodide, which is CPython
# compiled to WebAssembly and is what runs the Python cells in the browser.
#
# You do not need to run this to build the site: the files it fetches are
# committed, in assets/vendor/pyodide/, so that the site can be built where
# there is no network. Run it to move to a newer Pyodide (change VERSION and
# SHA256 below, run it, build, run tools/smoke.py, and commit the result),
# or with --check to make sure the committed files are the release's own.
#
# It fetches one exact release from the Pyodide project on GitHub and checks
# the archive against a known checksum.
#
# Pyodide is distributed under the Mozilla Public License 2.0; its licence is
# kept beside the files.
set -euo pipefail

VERSION=314.0.8
SHA256=ff3e5f9d9bc8e98ff30b99515535fc24d375994f47a978c61975d653e162ca37
URL="https://github.com/pyodide/pyodide/releases/download/${VERSION}/pyodide-core-${VERSION}.tar.bz2"

root="$(cd "$(dirname "$0")/.." && pwd)"
dest="$root/assets/vendor/pyodide"

if [ "${1:-}" != "--check" ] && [ -f "$dest/VERSION" ] && [ "$(cat "$dest/VERSION")" = "$VERSION" ]; then
  echo "pyodide $VERSION is already in place"
  exit 0
fi

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

echo "fetching pyodide $VERSION"
curl -fsSL -o "$tmp/pyodide.tar.bz2" "$URL"
echo "$SHA256  $tmp/pyodide.tar.bz2" | sha256sum -c - >/dev/null \
  || { echo "checksum mismatch: refusing to use the download" >&2; exit 1; }

tar -xjf "$tmp/pyodide.tar.bz2" -C "$tmp"

FILES="pyodide.mjs pyodide.asm.mjs pyodide.asm.wasm python_stdlib.zip pyodide-lock.json"

if [ "${1:-}" = "--check" ]; then
  for f in $FILES; do
    cmp -s "$tmp/pyodide/$f" "$dest/$f" || { echo "$f DIFFERS from pyodide $VERSION as released" >&2; exit 1; }
  done
  echo "the committed pyodide is release $VERSION, byte for byte"
  exit 0
fi

rm -rf "$dest"
mkdir -p "$dest"
# Only what a browser needs; the archive also carries a command-line Python.
for f in $FILES; do
  cp "$tmp/pyodide/$f" "$dest/$f"
done
# The licence travels with the files. The archive does not hold it, so it
# is fetched from the project's repository at the same release.
curl -fsSL -o "$dest/LICENSE" "https://raw.githubusercontent.com/pyodide/pyodide/${VERSION}/LICENSE"
echo "$VERSION" > "$dest/VERSION"
echo "pyodide $VERSION is in assets/vendor/pyodide"
