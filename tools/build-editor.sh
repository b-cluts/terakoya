#!/bin/sh
# Builds the two bundles in assets/editor/ from editor/:
#   editor.js     the code editor (CodeMirror)
#   terminal.js   the terminal window (xterm.js)
#
# You only need this when one of them is to change: see editor/README.md.
# The built files are committed, so building the site does not need this,
# and neither Node nor a network is needed day to day.
#
# Node runs inside a container, so nothing is installed on this machine.
# Needs podman (or docker: CONTAINER=docker tools/build-editor.sh) and, this
# once, the network: it fetches the Node image and the packages named in
# editor/package-lock.json.
#
#   tools/build-editor.sh            build from the pinned versions
#   tools/build-editor.sh --check    build, and fail if the result differs
#                                    from the file already committed
set -eu

# The official Node image, pinned by digest. To move to a newer Node, pull
# the tag you want and put its digest here (editor/README.md says how).
NODE_IMAGE="docker.io/library/node@sha256:12f54cafa58d0e96554ae05871e29663ff7241836377dc9a7916449b8adb062c"  # node:22-alpine, Node 22.23.5

CONTAINER="${CONTAINER:-podman}"
root="$(cd "$(dirname "$0")/.." && pwd)"
out="$root/assets/editor"

# `npm ci` installs exactly what package-lock.json names, or fails.
"$CONTAINER" run --rm -v "$root/editor":/work:Z -w /work "$NODE_IMAGE" \
    sh -c 'npm ci --no-audit --no-fund >/dev/null && npm run -s build'

cd "$root/editor/out"
sums="$(sha256sum editor.js terminal.js)"

if [ "${1:-}" = "--check" ]; then
    if [ "$sums" = "$(cat "$out/editor.js.sha256" "$out/terminal.js.sha256")" ]; then
        echo "the committed bundles match a fresh build"
        exit 0
    fi
    echo "the committed bundles DIFFER from a fresh build" >&2
    exit 1
fi

mkdir -p "$out"
for name in editor.js terminal.js; do
    cp "$name" "$out/$name"
    sha256sum "$name" > "$out/$name.sha256"
    echo "wrote assets/editor/$name ($(wc -c < "$name") bytes)"
done
echo "now build the site and run tools/smoke.py before committing them"
