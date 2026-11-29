#!/bin/sh
# Gathers the source of every Rust library the five programs use into
# vendor/, exactly as their Cargo.lock files name them, so that the school
# can be built with no network. Run it after changing any Cargo.toml or
# Cargo.lock, and commit what it leaves. It needs the network itself.
#
#   tools/vendor-crates.sh           gather
#   tools/vendor-crates.sh --check   fail if vendor/ is not what the lock
#                                    files call for
set -eu

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

gather() {  # gather INTO
    # Outside this repository's own settings, which say "look only in vendor/".
    CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" cargo --config 'source.crates-io.replace-with = "crates-io"' \
        vendor --locked --quiet \
        --manifest-path builder/Cargo.toml \
        --sync server/Cargo.toml --sync runner/Cargo.toml \
        --sync keeper/Cargo.toml --sync terminal/Cargo.toml \
        "$1" >/dev/null
}

if [ "${1:-}" = "--check" ]; then
    fresh="$(mktemp -d)"
    trap 'rm -rf "$fresh"' EXIT
    gather "$fresh/vendor"
    if diff -r -q vendor "$fresh/vendor" >/dev/null; then
        echo "vendor/ is exactly what the lock files call for ($(ls vendor | wc -l) libraries)"
        exit 0
    fi
    echo "vendor/ DIFFERS from what the lock files call for; run tools/vendor-crates.sh" >&2
    exit 1
fi

rm -rf vendor
gather vendor
echo "gathered $(ls vendor | wc -l) libraries into vendor/ ($(du -sh vendor | cut -f1))"
