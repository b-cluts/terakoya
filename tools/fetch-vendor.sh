#!/usr/bin/env bash
# Fetches the one outside piece the site needs: Pyodide, which is CPython
# compiled to WebAssembly and is what runs the Python cells in the browser.
#
# It is pinned to an exact release and checked against a known checksum. The
# files land in assets/vendor/, which is not kept in version control. To carry
# the site somewhere with no network, run this first and carry the result.
#
# Pyodide is distributed under the Mozilla Public License 2.0.
set -euo pipefail

VERSION=314.0.8
SHA256=ff3e5f9d9bc8e98ff30b99515535fc24d375994f47a978c61975d653e162ca37
URL="https://github.com/pyodide/pyodide/releases/download/${VERSION}/pyodide-core-${VERSION}.tar.bz2"

root="$(cd "$(dirname "$0")/.." && pwd)"
dest="$root/assets/vendor/pyodide"

if [ -f "$dest/VERSION" ] && [ "$(cat "$dest/VERSION")" = "$VERSION" ]; then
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
rm -rf "$dest"
mkdir -p "$dest"
# Only what a browser needs; the archive also carries a command-line Python.
for f in pyodide.mjs pyodide.asm.mjs pyodide.asm.wasm python_stdlib.zip pyodide-lock.json; do
  cp "$tmp/pyodide/$f" "$dest/$f"
done
echo "$VERSION" > "$dest/VERSION"
echo "pyodide $VERSION is in assets/vendor/pyodide"
