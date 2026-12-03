#!/usr/bin/env python3
"""Writes BILL-OF-MATERIALS.md: every outside thing the terakoya is made of.

Nothing in it is typed by hand that can be read from the files that do the
pinning: the lock files, vendor/, the Containerfiles, the build scripts. Run
it after changing any of those, and commit the result.

    python3 tools/bill-of-materials.py           write the document
    python3 tools/bill-of-materials.py --check   fail if it is out of date
"""

import json
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "BILL-OF-MATERIALS.md"


def read(path):
    return (ROOT / path).read_text()


def find(pattern, text, what):
    found = re.search(pattern, text, re.S)
    if not found:
        sys.exit(f"bill-of-materials: could not find {what}")
    return found.group(1)


def table(head, rows):
    lines = ["| " + " | ".join(head) + " |", "|" + "|".join("---" for _ in head) + "|"]
    lines += ["| " + " | ".join(str(cell).replace("|", "\\|") for cell in row) + " |" for row in rows]
    return "\n".join(lines) + "\n"


def crates():
    """The Rust libraries in vendor/, and which of our programs call for each."""
    used = {}
    for program in ["builder", "server", "runner", "keeper", "terminal"]:
        for package in tomllib.loads(read(f"{program}/Cargo.lock"))["package"]:
            if "source" in package:
                used.setdefault((package["name"], package["version"]), []).append(program)
    rows = []
    for folder in sorted((ROOT / "vendor").iterdir()):
        manifest = tomllib.loads((folder / "Cargo.toml").read_text())["package"]
        checksum = json.loads((folder / ".cargo-checksum.json").read_text())["package"]
        key = (manifest["name"], manifest["version"])
        rows.append([
            f"`{manifest['name']}`", manifest["version"],
            manifest.get("license") or f"see `{manifest.get('license-file', 'the crate')}`",
            ", ".join(used.get(key, ["?"])), f"`{checksum[:16]}…`",
        ])
    return rows


def npm():
    """The npm packages of the two browser bundles."""
    packages = json.loads(read("editor/package-lock.json"))["packages"]
    bundled, tools = [], []
    for path, package in sorted(packages.items()):
        if not path.startswith("node_modules/"):
            continue
        name = path.split("node_modules/")[-1]
        row = [f"`{name}`", package["version"], package.get("license", "?"), f"`{package.get('integrity', '?')[:23]}…`"]
        # esbuild comes as one package per kind of machine; only the one for
        # the build machine is ever installed.
        (tools if package.get("dev") or package.get("optional") else bundled).append(row)
    return bundled, tools


def images():
    builder = find(r"ARG BUILDER=(\S+)", read("Containerfile"), "the builder image")
    runner = read("Containerfile.runner")
    script = read("tools/build-image.sh")
    rows = [
        ["Rust, to compile with (`rust:1.100-alpine`)", f"`{builder}`", "build only", "`BUILDER`"],
        ["Rust, as the Rust pod's base (`rust:1.100-slim`, Debian), arm64",
         "`" + find(r"FROM (\S+) AS rust-arm64", runner, "the arm64 runner base") + "`", "in the Rust pods", "`RUNNER_BASE`"],
        ["the same, amd64", "`" + find(r"FROM (\S+) AS rust-amd64", runner, "the amd64 runner base") + "`", "in the Rust pods", "`RUNNER_BASE`"],
    ]
    for name, tag, source, setting, where in [
        ("oauth2-proxy", "v7.15.6", "quay.io/oauth2-proxy/oauth2-proxy", "OAUTH2_PROXY_IMAGE", "the sign-in door"),
        ("kubectl", "v1.37.2", "registry.k8s.io/kubectl", "KUBECTL_IMAGE", "beside the keeper"),
        ("dex", "v2.41.1", "ghcr.io/dexidp/dex", "DEX_IMAGE", "the stand-in sign-in service; trials only"),
    ]:
        block = find(rf"fetch {name} {re.escape(tag)} {re.escape(source)} \\\n(.*?)\"\$\{{{setting}", script, f"{name}'s digests")
        arm, amd = re.findall(r"sha256:[0-9a-f]{64}", block)
        rows.append([f"{name} {tag}, arm64", f"`{source}@{arm}`", where, f"`{setting}`"])
        rows.append([f"{name} {tag}, amd64", f"`{source}@{amd}`", where, f"`{setting}`"])
    node = find(r'NODE_IMAGE="(\S+)"', read("tools/build-editor.sh"), "the Node image")
    rows.append(["Node, to rebuild the browser bundles (`node:22-alpine`)", f"`{node}`", "only when a bundle changes", "edit the script"])
    return rows


def main():
    fetch = read("tools/fetch-vendor.sh")
    jj = read("Containerfile.jj")
    cargo_file = read("Containerfile.cargo")
    # The cargo image carries the same jj: one thing to bring in, not two.
    for name in ("JJ_VERSION", "JJ_SHA256_ARM64", "JJ_SHA256_AMD64"):
        pattern = rf"ARG {name}=(\S+)"
        if find(pattern, jj, name) != find(pattern, cargo_file, name):
            sys.exit(f"{name} differs between Containerfile.jj and Containerfile.cargo")
    kube_file = read("Containerfile.kube")
    bundled, tools = npm()
    rust = crates()
    alpine = [line.split("\t") for line in read("tools/jj-image-packages.tsv").splitlines() if line]
    cargo = [line.split("\t") for line in read("tools/cargo-image-packages.tsv").splitlines() if line]
    kube = [line.split("\t") for line in read("tools/kube-image-packages.tsv").splitlines() if line]
    photos = tomllib.loads(read("credits.toml"))
    text = f"""# Bill of materials

Everything from outside that the terakoya is built from or runs on: what it
is, which version, where it comes from, how it is pinned, and its licence.
This file is written by `tools/bill-of-materials.py` from the files that do
the pinning. Do not edit it by hand.

There are three sorts of thing here, and it matters which is which:

1. **Kept in this repository.** A clone has them. Nothing need be fetched.
2. **Fetched when an image is built.** Each has a setting, so that it can be
   taken from somewhere else (`deploy/README.md`, "Building where there is no
   internet").
3. **Expected of the cluster.** Not ours to supply.

Licences are given as each thing's own makers declare them. Nobody has
reviewed them for this project.

## 1. Kept in this repository

### Pyodide

Python compiled to WebAssembly, which runs students' Python in their own
browsers. In `assets/vendor/pyodide/`, as released.

{table(["What", "Version", "Licence", "From", "Checked by"], [[
    "Pyodide (core)", find(r"\nVERSION=(\S+)", fetch, "Pyodide's version"),
    "MPL-2.0 (kept beside it)", "github.com/pyodide/pyodide, release archive `pyodide-core`",
    "sha256 of the archive `" + find(r"\nSHA256=(\S+)", fetch, "Pyodide's checksum")[:16] + "…`; `tools/fetch-vendor.sh --check`"]])}
Pyodide carries CPython and its standard library within it, under the Python
Software Foundation's licence, and other parts under their own.

### Rust libraries

The source of every library our five programs use, in `vendor/`, exactly as
published on crates.io ({len(rust)} of them). Cargo is told to use these and
nothing else (`.cargo/config.toml`). `tools/vendor-crates.sh --check` proves
the folder is what the lock files call for. The checksum is the one crates.io
published for the package.

Some are only ever compiled on other systems (the ones named for Windows or
Apple's), and are here because the lock files name them; nothing of theirs
is in any image.

{table(["Library", "Version", "Licence", "Used by", "sha256"], rust)}
### In the two browser bundles

`assets/editor/editor.js` (the code box) and `assets/editor/terminal.js`
(the terminal window) are built from these npm packages and committed.
`editor/package-lock.json` pins each; `tools/build-editor.sh --check`
rebuilds the bundles and compares.

{table(["Package", "Version", "Licence", "Integrity"], bundled)}
Used to build the bundles, and not in them:

{table(["Package", "Version", "Licence", "Integrity"], tools)}
### Photographs

{len(photos)} images in `assets/img/`, each with its author, licence and source in
`credits.toml`, which the build enforces and the site's credits page shows.

## 2. Fetched when an image is built

### Container images

Pinned by digest. "Setting" is the name to give `tools/build-image.sh`
another source under.

{table(["What", "Pinned as", "Where it ends up", "Setting"], images())}
The Rust images are the Rust project's official ones, under MIT or
Apache-2.0, built on Alpine and on Debian, each of which brings its own
packages under their own licences. oauth2-proxy is MIT. kubectl and Dex are
Apache-2.0.

### jj

The version-control tool the jj pages teach, placed in the jj pod's image as
its makers publish it: one program, needing no outside libraries. The same
program, of the same version and checksums, is placed in the cargo pod's
image too, where the mushitori path searches a project's history with it.

{table(["What", "Version", "Licence", "From", "sha256"], [
    ["jj, arm64", find(r"ARG JJ_VERSION=(\S+)", jj, "jj's version"), "Apache-2.0", "github.com/jj-vcs/jj, release archive (setting: `JJ_SOURCE`)",
     "`" + find(r"ARG JJ_SHA256_ARM64=(\S+)", jj, "jj's arm64 checksum") + "`"],
    ["jj, amd64", find(r"ARG JJ_VERSION=(\S+)", jj, "jj's version"), "Apache-2.0", "the same",
     "`" + find(r"ARG JJ_SHA256_AMD64=(\S+)", jj, "jj's amd64 checksum") + "`"]])}
jj is itself built from many Rust libraries, which its own project accounts
for.

### Rust, in the cargo pod's image

The Rust project's own release for Alpine's kind of Linux, of which the
compiler, cargo, the standard library, clippy and rustfmt are placed in the
cargo pod's image. One archive for each kind of machine.

{table(["What", "Version", "Licence", "From", "sha256"], [
    ["Rust, arm64", find(r"ARG RUST_VERSION=(\S+)", cargo_file, "Rust's version"), "MIT OR Apache-2.0", "static.rust-lang.org, release archive (setting: `RUST_SOURCE`)",
     "`" + find(r"ARG RUST_SHA256_ARM64=(\S+)", cargo_file, "Rust's arm64 checksum") + "`"],
    ["Rust, amd64", find(r"ARG RUST_VERSION=(\S+)", cargo_file, "Rust's version"), "MIT OR Apache-2.0", "the same",
     "`" + find(r"ARG RUST_SHA256_AMD64=(\S+)", cargo_file, "Rust's amd64 checksum") + "`"]])}
Rust is itself built from many libraries, LLVM among them, which its own
project accounts for.

### kwok, Kubernetes and etcd, in the kube pod's image

The practice cluster of the helm branch's second subject: kubectl, the
three programs of a Kubernetes control plane, etcd, and kwok, which
stands in for the nodes. Each is its makers' own published program, one
file for each kind of machine (etcd's comes in an archive). The three
versions go together: Kubernetes is the newest that this kwok is tested
with, and etcd the one this kwok pairs with it.

{table(["What", "Version", "Licence", "From", "sha256 (arm64, amd64)"], [
    [what, find(rf"ARG {version}_VERSION=(\S+)", kube_file, f"{what}'s version"), "Apache-2.0", source,
     "`" + find(rf"ARG {name}_SHA256_ARM64=(\S+)", kube_file, f"{what}'s arm64 checksum") + "`<br>`"
     + find(rf"ARG {name}_SHA256_AMD64=(\S+)", kube_file, f"{what}'s amd64 checksum") + "`"]
    for what, version, name, source in [
        ("kwok", "KWOK", "KWOK", "github.com/kubernetes-sigs/kwok, release file (setting: `KWOK_SOURCE`)"),
        ("kwokctl", "KWOK", "KWOKCTL", "the same"),
        ("kube-apiserver", "K8S", "APISERVER", "dl.k8s.io, release file (setting: `K8S_SOURCE`)"),
        ("kube-controller-manager", "K8S", "CONTROLLER_MANAGER", "the same"),
        ("kube-scheduler", "K8S", "SCHEDULER", "the same"),
        ("kubectl", "K8S", "KUBECTL", "the same"),
        ("etcd", "ETCD", "ETCD", "github.com/etcd-io/etcd, release archive (setting: `ETCD_SOURCE`)"),
    ]])}
Each is itself built from many Go libraries, which its own project
accounts for.

### Alpine packages, in the jj pod's image

Fetched from Alpine's package mirror (setting: `ALPINE_MIRROR`) and **not
pinned**: a build takes whatever its Alpine branch holds that day. This is
what the last build recorded here took ({len(alpine)} packages; the list is
written by `tools/build-image.sh jj` into `tools/jj-image-packages.tsv`, and
every image carries its own at `/usr/share/terakoya/alpine-packages.tsv`).

{table(["Package and version", "Licence"], [[f"`{name}`", licence] for name, licence in alpine])}

### Alpine packages, in the cargo pod's image

A shell, the GNU tools, the editors, and the C compiler and linker that
Rust needs to finish a program. From the same mirror, and **not pinned**
either. This is what the last build recorded here took ({len(cargo)}
packages; written by `tools/build-image.sh cargo` into
`tools/cargo-image-packages.tsv`).

{table(["Package and version", "Licence"], [[f"`{name}`", licence] for name, licence in cargo])}

### Alpine packages, in the kube pod's image

A shell, the GNU tools, jq and the editors. From the same mirror, and
**not pinned** either. This is what the last build recorded here took
({len(kube)} packages; written by `tools/build-image.sh kube` into
`tools/kube-image-packages.tsv`).

{table(["Package and version", "Licence"], [[f"`{name}`", licence] for name, licence in kube])}
## 3. Expected of the cluster

Not supplied by this repository:

- **k3s**, with what it brings: Traefik (the ingress), local-path storage,
  CoreDNS, and its own enforcing of network policies. Tried on k3s v1.37.
- **A sign-in service** that speaks OpenID Connect: GitLab, in the
  deployment this is meant for.

## Not part of the school

Used on a desk machine to build or test, and never shipped: Rust and cargo;
podman; Python 3; Firefox and geckodriver (the browser tests); git and jj
(checking the jj pages); and, fetched as images by the test scripts,
kustomize and kubeconform (checking the manifests).
"""
    if "--check" in sys.argv:
        if OUT.exists() and OUT.read_text() == text:
            print("the bill of materials is up to date")
            return
        sys.exit("the bill of materials is OUT OF DATE: run tools/bill-of-materials.py")
    OUT.write_text(text)
    print(f"wrote {OUT.name}: {len(rust)} Rust libraries, {len(bundled)} bundled npm packages, {len(alpine)} Alpine packages")


if __name__ == "__main__":
    main()
