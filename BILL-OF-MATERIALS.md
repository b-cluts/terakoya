# Bill of materials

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

| What | Version | Licence | From | Checked by |
|---|---|---|---|---|
| Pyodide (core) | 314.0.8 | MPL-2.0 (kept beside it) | github.com/pyodide/pyodide, release archive `pyodide-core` | sha256 of the archive `ff3e5f9d9bc8e98f…`; `tools/fetch-vendor.sh --check` |

Pyodide carries CPython and its standard library within it, under the Python
Software Foundation's licence, and other parts under their own.

### Rust libraries

The source of every library our five programs use, in `vendor/`, exactly as
published on crates.io (49 of them). Cargo is told to use these and
nothing else (`.cargo/config.toml`). `tools/vendor-crates.sh --check` proves
the folder is what the lock files call for. The checksum is the one crates.io
published for the package.

Some are only ever compiled on other systems (the ones named for Windows or
Apple's), and are here because the lock files name them; nothing of theirs
is in any image.

| Library | Version | Licence | Used by | sha256 |
|---|---|---|---|---|
| `ascii` | 1.1.0 | Apache-2.0 OR MIT | server, runner, keeper, terminal | `d92bec98840b8f03…` |
| `base64` | 0.22.1 | MIT OR Apache-2.0 | server | `72b3254f16251a83…` |
| `bitflags` | 2.13.2 | MIT OR Apache-2.0 | builder, server, runner, keeper, terminal | `3ded4057c258ba19…` |
| `block-buffer` | 0.10.4 | MIT OR Apache-2.0 | keeper | `3078c7629b62d3f0…` |
| `block2` | 0.6.2 | MIT | server, runner, keeper, terminal | `cdeb9d8705160014…` |
| `cfg-if` | 1.0.5 | MIT OR Apache-2.0 | server, runner, keeper, terminal | `4e7648175b45a9a4…` |
| `cfg_aliases` | 0.2.2 | MIT | server, runner, keeper, terminal | `f079e83a288787bc…` |
| `chunked_transfer` | 1.5.0 | MIT OR Apache-2.0 | server, runner, keeper, terminal | `6e4de3bc4ea26798…` |
| `cpufeatures` | 0.2.17 | MIT OR Apache-2.0 | keeper | `59ed5838eebb26a2…` |
| `crypto-common` | 0.1.7 | MIT OR Apache-2.0 | keeper | `78c8292055d1c1df…` |
| `ctrlc` | 3.5.3 | MIT/Apache-2.0 | server, runner, keeper, terminal | `11247e6c4f83c2b1…` |
| `digest` | 0.10.7 | MIT OR Apache-2.0 | keeper | `9ed9a281f7bc9b75…` |
| `dispatch2` | 0.3.1 | Zlib OR Apache-2.0 OR MIT | server, runner, keeper, terminal | `1e0e367e4e7da845…` |
| `equivalent` | 1.0.3 | Apache-2.0 OR MIT | builder | `00d174d5400e5e8f…` |
| `generic-array` | 0.14.7 | MIT | keeper | `85649ca51fd72272…` |
| `hashbrown` | 0.17.2 | MIT OR Apache-2.0 | builder | `735eaa21a6a5ffb2…` |
| `httpdate` | 1.0.3 | MIT OR Apache-2.0 | server, runner, keeper, terminal | `df3b46402a9d5adb…` |
| `indexmap` | 2.14.2 | Apache-2.0 OR MIT | builder | `cc4e190f5d26ca70…` |
| `itoa` | 1.0.19 | MIT OR Apache-2.0 | builder, server, runner, keeper, terminal | `3bd1574e617a9a6c…` |
| `libc` | 0.2.191 | MIT OR Apache-2.0 | server, runner, keeper, terminal | `65cd87c9a6d60536…` |
| `log` | 0.4.35 | MIT OR Apache-2.0 | server, runner, keeper, terminal | `5d15f86d12da44cd…` |
| `memchr` | 2.8.3 | Unlicense OR MIT | builder, server, runner, keeper, terminal | `cf8baf1c55e62ffc…` |
| `nix` | 0.32.0 | MIT | server, runner, keeper, terminal | `77730ed34f01f499…` |
| `objc2` | 0.6.5 | MIT | server, runner, keeper, terminal | `08849bbd4767dfae…` |
| `objc2-encode` | 4.1.0 | MIT | server, runner, keeper, terminal | `ef25abbcd74fb260…` |
| `proc-macro2` | 1.0.107 | MIT OR Apache-2.0 | builder, server, runner, keeper, terminal | `985e7ec9bb745e6c…` |
| `pulldown-cmark` | 0.12.2 | MIT | builder | `f86ba2052aebccc4…` |
| `pulldown-cmark-escape` | 0.11.0 | MIT | builder | `007d8adb5ddab6f8…` |
| `quote` | 1.0.47 | MIT OR Apache-2.0 | builder, server, runner, keeper, terminal | `1fbf4db142a473a8…` |
| `serde` | 1.0.229 | MIT OR Apache-2.0 | builder, server, runner, keeper, terminal | `4148590afebada38…` |
| `serde_core` | 1.0.229 | MIT OR Apache-2.0 | builder, server, runner, keeper, terminal | `67dca2c9c51e58a4…` |
| `serde_derive` | 1.0.229 | MIT OR Apache-2.0 | builder, server, runner, keeper, terminal | `e7a5d71263a5a7d4…` |
| `serde_json` | 1.0.154 | MIT OR Apache-2.0 | builder, server, runner, keeper, terminal | `e7e9cc8b1b852640…` |
| `serde_spanned` | 0.6.9 | MIT OR Apache-2.0 | builder | `bf41e0cfaf7226dc…` |
| `sha2` | 0.10.9 | MIT OR Apache-2.0 | keeper | `a7507d819769d01a…` |
| `syn` | 3.0.10 | MIT OR Apache-2.0 | builder, server, runner, keeper, terminal | `4ae9ccbea3a7b0b0…` |
| `tiny_http` | 0.12.0 | MIT OR Apache-2.0 | server, runner, keeper, terminal | `389915df6413a2e7…` |
| `toml` | 0.8.23 | MIT OR Apache-2.0 | builder | `dc1beb996b9d8352…` |
| `toml_datetime` | 0.6.11 | MIT OR Apache-2.0 | builder | `22cddaf88f4fbc13…` |
| `toml_edit` | 0.22.27 | MIT OR Apache-2.0 | builder | `41fe8c660ae42578…` |
| `toml_write` | 0.1.2 | MIT OR Apache-2.0 | builder | `5d99f8c9a7727884…` |
| `typenum` | 1.20.1 | MIT OR Apache-2.0 | keeper | `b6f5e870be6c3b37…` |
| `unicase` | 2.10.0 | MIT OR Apache-2.0 | builder | `357cc3acc6a03600…` |
| `unicode-ident` | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | builder, server, runner, keeper, terminal | `a2c754d6c33795a1…` |
| `version_check` | 0.9.5 | MIT/Apache-2.0 | keeper | `0b928f33d975fc6a…` |
| `windows-link` | 0.2.1 | MIT OR Apache-2.0 | server, runner, keeper, terminal | `f0805222e57f7521…` |
| `windows-sys` | 0.61.2 | MIT OR Apache-2.0 | server, runner, keeper, terminal | `ae137229bcbd6cdf…` |
| `winnow` | 0.7.15 | MIT | builder | `df79d97927682d2f…` |
| `zmij` | 1.0.23 | MIT | builder, server, runner, keeper, terminal | `29666d0abbfad1e3…` |

### In the two browser bundles

`assets/editor/editor.js` (the code box) and `assets/editor/terminal.js`
(the terminal window) are built from these npm packages and committed.
`editor/package-lock.json` pins each; `tools/build-editor.sh --check`
rebuilds the bundles and compares.

| Package | Version | Licence | Integrity |
|---|---|---|---|
| `@codemirror/autocomplete` | 6.20.4 | MIT | `sha512-yF8RhOf2SXlg00+q…` |
| `@codemirror/commands` | 6.11.2 | MIT | `sha512-NbH6Q9lmcXvf9s5/…` |
| `@codemirror/lang-python` | 6.2.1 | MIT | `sha512-IRjC8RUBhn9mGR9y…` |
| `@codemirror/lang-rust` | 6.0.2 | MIT | `sha512-EZaGjCUegtiU7kSM…` |
| `@codemirror/language` | 6.13.1 | MIT | `sha512-zfvU2r3TyylQLMj/…` |
| `@codemirror/state` | 6.7.6 | MIT | `sha512-kAz+AncRtKuIkned…` |
| `@codemirror/streamparser` | 6.0.0 | MIT | `sha512-JTFPF6xrfjt0mnfG…` |
| `@codemirror/view` | 6.44.2 | MIT | `sha512-7yxTh7+iCbxIV9QC…` |
| `@lezer/common` | 1.5.7 | MIT | `sha512-3+3PN+M/3xSjrlQz…` |
| `@lezer/highlight` | 1.2.5 | MIT | `sha512-O1GMVKgtf5YspFaR…` |
| `@lezer/lr` | 1.4.13 | MIT | `sha512-Ez6qF9rXdnR/7hTc…` |
| `@lezer/python` | 1.1.20 | MIT | `sha512-pHg8ViehmXZJZnqz…` |
| `@lezer/rust` | 1.0.3 | MIT | `sha512-XxErOjZzQ7yJt1ag…` |
| `@marijn/find-cluster-break` | 1.0.4 | MIT | `sha512-Wy0V7+SGUjnF9/Tk…` |
| `@xterm/addon-fit` | 0.10.0 | MIT | `sha512-UFYkDm4HUahf2lnE…` |
| `@xterm/xterm` | 5.5.0 | MIT | `sha512-hqJHYaQb5OptNunn…` |
| `crelt` | 1.0.7 | MIT | `sha512-aK6BbWfhf4U/wCcL…` |
| `style-mod` | 4.1.5 | MIT | `sha512-WQ2llCZa9sZSkJA+…` |
| `w3c-keyname` | 2.2.8 | MIT | `sha512-dpojBhNsCNN7T82T…` |

Used to build the bundles, and not in them:

| Package | Version | Licence | Integrity |
|---|---|---|---|
| `@esbuild/aix-ppc64` | 0.28.2 | MIT | `sha512-XExcO+dvLKvVtNTi…` |
| `@esbuild/android-arm` | 0.28.2 | MIT | `sha512-kXXoiPVVGQcnIYGO…` |
| `@esbuild/android-arm64` | 0.28.2 | MIT | `sha512-5YfKeeI8qWfBZIX+…` |
| `@esbuild/android-x64` | 0.28.2 | MIT | `sha512-O387ite7SzUyCcy3…` |
| `@esbuild/darwin-arm64` | 0.28.2 | MIT | `sha512-n4KqkOQrraxHJcgj…` |
| `@esbuild/darwin-x64` | 0.28.2 | MIT | `sha512-uq6suIWYP37qzGdd…` |
| `@esbuild/freebsd-arm64` | 0.28.2 | MIT | `sha512-n+I0BTSRIoy+d6RP…` |
| `@esbuild/freebsd-x64` | 0.28.2 | MIT | `sha512-78XJTJkvPs0kz2w6…` |
| `@esbuild/linux-arm` | 0.28.2 | MIT | `sha512-XlDnu2q5yoqems+x…` |
| `@esbuild/linux-arm64` | 0.28.2 | MIT | `sha512-pW4AC0P3it8c7do9…` |
| `@esbuild/linux-ia32` | 0.28.2 | MIT | `sha512-CYbnj78HsIeA+Dhg…` |
| `@esbuild/linux-loong64` | 0.28.2 | MIT | `sha512-buwkd8nsph4R+ajR…` |
| `@esbuild/linux-mips64el` | 0.28.2 | MIT | `sha512-ZVykbDyk7519VwiN…` |
| `@esbuild/linux-ppc64` | 0.28.2 | MIT | `sha512-CAXl+Dtd9UUuJd8p…` |
| `@esbuild/linux-riscv64` | 0.28.2 | MIT | `sha512-GeXCej4IQtU1B+Ql…` |
| `@esbuild/linux-s390x` | 0.28.2 | MIT | `sha512-3H1weTYZPxt/WOhB…` |
| `@esbuild/linux-x64` | 0.28.2 | MIT | `sha512-4xTZr1FUmSoQW4XI…` |
| `@esbuild/netbsd-arm64` | 0.28.2 | MIT | `sha512-sSATRjPeDBg3pdgH…` |
| `@esbuild/netbsd-x64` | 0.28.2 | MIT | `sha512-lqnzCV+mM0gIADaK…` |
| `@esbuild/openbsd-arm64` | 0.28.2 | MIT | `sha512-AL2qJILH7lNjrDmC…` |
| `@esbuild/openbsd-x64` | 0.28.2 | MIT | `sha512-QtiuPytchRyC4rwU…` |
| `@esbuild/openharmony-arm64` | 0.28.2 | MIT | `sha512-WkhYDmpTjLvGlScA…` |
| `@esbuild/sunos-x64` | 0.28.2 | MIT | `sha512-GPMSkTOtMnv2U2F8…` |
| `@esbuild/win32-arm64` | 0.28.2 | MIT | `sha512-PIhhEkE9uPBleRBr…` |
| `@esbuild/win32-ia32` | 0.28.2 | MIT | `sha512-YmJbfTlvU7Sdn9BB…` |
| `@esbuild/win32-x64` | 0.28.2 | MIT | `sha512-5ebpxr3nWMzrL/rn…` |
| `esbuild` | 0.28.2 | MIT | `sha512-HKVLS8dvII+xoKW9…` |

### Photographs

7 images in `assets/img/`, each with its author, licence and source in
`credits.toml`, which the build enforces and the site's credits page shows.

## 2. Fetched when an image is built

### Container images

Pinned by digest. "Setting" is the name to give `tools/build-image.sh`
another source under.

| What | Pinned as | Where it ends up | Setting |
|---|---|---|---|
| Rust, to compile with (`rust:1.100-alpine`) | `docker.io/library/rust@sha256:8d0e82abfdf9a38071e07cabc5afba4ddbe077631a80e4e742a760c38beadc33` | build only | `BUILDER` |
| Rust, as the Rust pod's base (`rust:1.100-slim`, Debian), arm64 | `docker.io/library/rust@sha256:a4a93336fc1d0e50059899e760e2d214ce8efc1beec7b38f634c4217c94dc8ec` | in the Rust pods | `RUNNER_BASE` |
| the same, amd64 | `docker.io/library/rust@sha256:6014030547c3168bb80e700b7aaf653fbb92e5ac1e2712c49a1c9ec1beea49d8` | in the Rust pods | `RUNNER_BASE` |
| oauth2-proxy v7.15.6, arm64 | `quay.io/oauth2-proxy/oauth2-proxy@sha256:694eee97720cc1f211b3aaeff32e43ea5db9dd2826c00ef8f8fd2ea93ffddd12` | the sign-in door | `OAUTH2_PROXY_IMAGE` |
| oauth2-proxy v7.15.6, amd64 | `quay.io/oauth2-proxy/oauth2-proxy@sha256:01da265f8e371e6d3043b97829e171f3e4d53f9dc3817be15fb4fc29c92fe2a6` | the sign-in door | `OAUTH2_PROXY_IMAGE` |
| kubectl v1.37.2, arm64 | `registry.k8s.io/kubectl@sha256:1c652f3ee7a49fea921d49ba8102b5fd3d909f6561e2fd02acf0bbd3e8547153` | beside the keeper | `KUBECTL_IMAGE` |
| kubectl v1.37.2, amd64 | `registry.k8s.io/kubectl@sha256:d85a5b8b12b50020cc8e3f748cec093cc3746ca250c2b5ed34646b764cf927dc` | beside the keeper | `KUBECTL_IMAGE` |
| dex v2.41.1, arm64 | `ghcr.io/dexidp/dex@sha256:4ef1c507feb9cdb4c0c06c19823562b2ab4631659710ce4219a9c5261750a2de` | the stand-in sign-in service; trials only | `DEX_IMAGE` |
| dex v2.41.1, amd64 | `ghcr.io/dexidp/dex@sha256:bdf1b97afc58a4b5696348d9f15f02654688a9620cf4ca510ff36fcbbf54a86e` | the stand-in sign-in service; trials only | `DEX_IMAGE` |
| Node, to rebuild the browser bundles (`node:22-alpine`) | `docker.io/library/node@sha256:12f54cafa58d0e96554ae05871e29663ff7241836377dc9a7916449b8adb062c` | only when a bundle changes | edit the script |

The Rust images are the Rust project's official ones, under MIT or
Apache-2.0, built on Alpine and on Debian, each of which brings its own
packages under their own licences. oauth2-proxy is MIT. kubectl and Dex are
Apache-2.0.

### jj

The version-control tool the jj pages teach, placed in the jj pod's image as
its makers publish it: one program, needing no outside libraries. The same
program, of the same version and checksums, is placed in the cargo pod's
image too, where the mushitori path searches a project's history with it.

| What | Version | Licence | From | sha256 |
|---|---|---|---|---|
| jj, arm64 | 0.47.1 | Apache-2.0 | github.com/jj-vcs/jj, release archive (setting: `JJ_SOURCE`) | `0f300e1576de8dabe0a9dedf0b87ae44f8accea5cf54d9a342a51061c1fb1bcd` |
| jj, amd64 | 0.47.1 | Apache-2.0 | the same | `d4b657f622ee50929c8916466dfa3d6a6c17a0a32b50e7b2c793707ec9ebcad7` |

jj is itself built from many Rust libraries, which its own project accounts
for.

### Rust, in the cargo pod's image

The Rust project's own release for Alpine's kind of Linux, of which the
compiler, cargo, the standard library, clippy and rustfmt are placed in the
cargo pod's image. One archive for each kind of machine.

| What | Version | Licence | From | sha256 |
|---|---|---|---|---|
| Rust, arm64 | 1.100.0 | MIT OR Apache-2.0 | static.rust-lang.org, release archive (setting: `RUST_SOURCE`) | `fb99a831b7ba7216181133eb80ce199f583fd8e9e3b43442648ab67860e74315` |
| Rust, amd64 | 1.100.0 | MIT OR Apache-2.0 | the same | `fda6aa497a5c40df71274f92463b8cf0a1d36040dc9d22ef62236fc40e62b648` |

Rust is itself built from many libraries, LLVM among them, which its own
project accounts for.

### kwok, Kubernetes and etcd, in the kube pod's image

The practice cluster of the helm branch's second subject: kubectl, the
three programs of a Kubernetes control plane, etcd, and kwok, which
stands in for the nodes. Each is its makers' own published program, one
file for each kind of machine (etcd's comes in an archive). The three
versions go together: Kubernetes is the newest that this kwok is tested
with, and etcd the one this kwok pairs with it.

| What | Version | Licence | From | sha256 (arm64, amd64) |
|---|---|---|---|---|
| kwok | 0.8.0 | Apache-2.0 | github.com/kubernetes-sigs/kwok, release file (setting: `KWOK_SOURCE`) | `628f7d277860f524a2a775c217adcc58828e7b59ab0933680315784f1b8b0e37`<br>`f5a4385a2ae1b9dd7f8acae18e002a75c0ebba124ae9d7259aa8dadb50711f46` |
| kwokctl | 0.8.0 | Apache-2.0 | the same | `5a642b27d3e975f36040d215640cd90fb4a63cb6fca0ad5865a61bcd9c81051b`<br>`d5743166c657283d6e827c7c4c20cacfd9009fd94830f06718ca7b2c7099461f` |
| kube-apiserver | 1.36.1 | Apache-2.0 | dl.k8s.io, release file (setting: `K8S_SOURCE`) | `4652cb7637891e9ca1c639802a3a4e7c658c6291fdaa8bcbd173b0d610a7b290`<br>`9b4dba0a5b945f1fe0ce18f47535c5ff0c46ae384f9222047bce39fe91b6023e` |
| kube-controller-manager | 1.36.1 | Apache-2.0 | the same | `100b2da64ff32467334eab1c9c17eeab16588b7b7de30a3d4c5d8375c43634e4`<br>`41a41cd08f8035661848e883479816d5e65f832a461c004840eb2cd54998af08` |
| kube-scheduler | 1.36.1 | Apache-2.0 | the same | `0598118032b5b5780fb1c0f3b79f295ac706dcd4294d2963ca1ea9f388b50b73`<br>`37729fdcd47c791cbebe413951150f58d36e05cbc759ad77e5cf66196fccbec8` |
| kubectl | 1.36.1 | Apache-2.0 | the same | `59f7ee8e477fae658447607dc3c8790ac17a1b016c01c622c12070e969e2d4e7`<br>`629d3f410e09bf49b64ae7079f7f0bda1191efed311f7d37fdbab0ad5b0ec2b7` |
| etcd | 3.6.10 | Apache-2.0 | github.com/etcd-io/etcd, release archive (setting: `ETCD_SOURCE`) | `e40dc34b7a512b99c651f7700c1014e9b76e02415e2e24365b248966b173524c`<br>`ed579fafab5701e3aaa95509969e7bc74776a4ae5269d32e3928408b406456ec` |

Each is itself built from many Go libraries, which its own project
accounts for.

### Alpine packages, in the jj pod's image

Fetched from Alpine's package mirror (setting: `ALPINE_MIRROR`) and **not
pinned**: a build takes whatever its Alpine branch holds that day. This is
what the last build recorded here took (50 packages; the list is
written by `tools/build-image.sh jj` into `tools/jj-image-packages.tsv`, and
every image carries its own at `/usr/share/terakoya/alpine-packages.tsv`).

| Package and version | Licence |
|---|---|
| `acl-libs-2.3.2-r1` | LGPL-2.1-or-later AND GPL-2.0-or-later |
| `alpine-baselayout-3.7.2-r1` | GPL-2.0-only |
| `alpine-baselayout-data-3.7.2-r1` | GPL-2.0-only |
| `bash-5.3.9-r1` | GPL-3.0-or-later |
| `brotli-libs-1.2.1-r0` | MIT |
| `busybox-1.37.0-r32` | GPL-2.0-only |
| `busybox-binsh-1.37.0-r32` | GPL-2.0-only |
| `c-ares-1.34.9-r0` | MIT |
| `ca-certificates-bundle-20261020-r0` | MPL-2.0 AND MIT |
| `coreutils-9.11-r0` | GPL-3.0-or-later |
| `coreutils-env-9.11-r0` | GPL-3.0-or-later |
| `coreutils-fmt-9.11-r0` | GPL-3.0-or-later |
| `coreutils-sha512sum-9.11-r0` | GPL-3.0-or-later |
| `diffutils-3.12-r0` | GPL-3.0-or-later |
| `findutils-4.10.0-r1` | GPL-3.0-or-later |
| `gawk-5.3.2-r2` | GPL-3.0-or-later |
| `git-2.54.1-r0` | GPL-2.0-only |
| `git-init-template-2.54.1-r0` | GPL-2.0-only |
| `gmp-6.3.0-r4` | LGPL-3.0-or-later OR GPL-2.0-or-later |
| `grep-3.12-r0` | GPL-3.0-or-later |
| `jq-1.8.2-r0` | MIT |
| `less-702-r0` | GPL-3.0-or-later OR BSD-2-Clause |
| `libattr-2.5.2-r2` | LGPL-2.1-or-later |
| `libcrypto3-3.5.10-r0` | Apache-2.0 |
| `libcurl-8.23.0-r0` | curl |
| `libexpat-2.11.0-r0` | MIT |
| `libffi-3.8.2-r0` | MIT |
| `libidn2-2.3.8-r0` | GPL-2.0-or-later OR LGPL-3.0-or-later |
| `libncursesw-6.6_p20260516-r0` | X11 |
| `libpsl-0.21.5-r3` | MIT |
| `libssl3-3.5.10-r0` | Apache-2.0 |
| `libunistring-1.4.2-r0` | GPL-2.0-or-later OR LGPL-3.0-or-later |
| `musl-1.2.6-r3` | MIT |
| `nano-9.3-r0` | GPL-3.0-or-later |
| `ncurses-terminfo-base-6.6_p20260516-r0` | X11 |
| `nghttp2-libs-1.70.0-r0` | MIT |
| `oniguruma-6.9.10-r0` | BSD-2-Clause |
| `pcre2-10.49-r0` | BSD-3-Clause |
| `pixman-0.46.4-r0` | MIT |
| `readline-8.3.3-r1` | GPL-3.0-or-later |
| `sed-4.9-r2` | GPL-3.0-or-later |
| `shellcheck-0.11.0-r1` | GPL-3.0-or-later |
| `skalibs-libs-2.15.0.0-r0` | ISC |
| `ssl_client-1.37.0-r32` | GPL-2.0-only |
| `utmps-libs-0.1.3.3-r0` | ISC |
| `vim-9.2.1352-r0` | Vim |
| `vim-common-9.2.1352-r0` | Vim |
| `xxd-9.2.1352-r0` | Vim |
| `zlib-1.4-r0` | Zlib |
| `zstd-libs-1.6.0-r1` | BSD-3-Clause OR GPL-2.0-or-later |


### Alpine packages, in the cargo pod's image

A shell, the GNU tools, the editors, and the C compiler and linker that
Rust needs to finish a program. From the same mirror, and **not pinned**
either. This is what the last build recorded here took (57
packages; written by `tools/build-image.sh cargo` into
`tools/cargo-image-packages.tsv`).

| Package and version | Licence |
|---|---|
| `acl-libs-2.3.2-r1` | LGPL-2.1-or-later AND GPL-2.0-or-later |
| `alpine-baselayout-3.7.2-r1` | GPL-2.0-only |
| `alpine-baselayout-data-3.7.2-r1` | GPL-2.0-only |
| `bash-5.3.9-r1` | GPL-3.0-or-later |
| `binutils-2.45.1-r1` | GPL-2.0-or-later AND LGPL-2.1-or-later AND BSD-3-Clause |
| `brotli-libs-1.2.1-r0` | MIT |
| `busybox-1.37.0-r32` | GPL-2.0-only |
| `busybox-binsh-1.37.0-r32` | GPL-2.0-only |
| `c-ares-1.34.9-r0` | MIT |
| `ca-certificates-bundle-20261020-r0` | MPL-2.0 AND MIT |
| `coreutils-9.11-r0` | GPL-3.0-or-later |
| `coreutils-env-9.11-r0` | GPL-3.0-or-later |
| `coreutils-fmt-9.11-r0` | GPL-3.0-or-later |
| `coreutils-sha512sum-9.11-r0` | GPL-3.0-or-later |
| `diffutils-3.12-r0` | GPL-3.0-or-later |
| `findutils-4.10.0-r1` | GPL-3.0-or-later |
| `gcc-15.2.0-r5` | GPL-2.0-or-later AND LGPL-2.1-or-later |
| `git-2.54.1-r0` | GPL-2.0-only |
| `git-init-template-2.54.1-r0` | GPL-2.0-only |
| `gmp-6.3.0-r4` | LGPL-3.0-or-later OR GPL-2.0-or-later |
| `grep-3.12-r0` | GPL-3.0-or-later |
| `isl26-0.26-r2` | MIT |
| `jansson-2.15.0-r0` | MIT |
| `less-702-r0` | GPL-3.0-or-later OR BSD-2-Clause |
| `libatomic-15.2.0-r5` | GPL-2.0-or-later AND LGPL-2.1-or-later |
| `libattr-2.5.2-r2` | LGPL-2.1-or-later |
| `libcrypto3-3.5.10-r0` | Apache-2.0 |
| `libcurl-8.23.0-r0` | curl |
| `libexpat-2.11.0-r0` | MIT |
| `libgcc-15.2.0-r5` | GPL-2.0-or-later AND LGPL-2.1-or-later |
| `libgcc-static-15.2.0-r5` | GPL-2.0-or-later AND LGPL-2.1-or-later |
| `libgomp-15.2.0-r5` | GPL-2.0-or-later AND LGPL-2.1-or-later |
| `libidn2-2.3.8-r0` | GPL-2.0-or-later OR LGPL-3.0-or-later |
| `libncursesw-6.6_p20260516-r0` | X11 |
| `libpsl-0.21.5-r3` | MIT |
| `libssl3-3.5.10-r0` | Apache-2.0 |
| `libstdc++-15.2.0-r5` | GPL-2.0-or-later AND LGPL-2.1-or-later |
| `libunistring-1.4.2-r0` | GPL-2.0-or-later OR LGPL-3.0-or-later |
| `mpc1-1.3.1-r1` | LGPL-3.0-or-later |
| `mpfr4-4.2.2-r0` | LGPL-3.0-or-later |
| `musl-1.2.6-r3` | MIT |
| `musl-dev-1.2.6-r3` | MIT |
| `nano-9.3-r0` | GPL-3.0-or-later |
| `ncurses-terminfo-base-6.6_p20260516-r0` | X11 |
| `nghttp2-libs-1.70.0-r0` | MIT |
| `pcre2-10.49-r0` | BSD-3-Clause |
| `pixman-0.46.4-r0` | MIT |
| `readline-8.3.3-r1` | GPL-3.0-or-later |
| `sed-4.9-r2` | GPL-3.0-or-later |
| `skalibs-libs-2.15.0.0-r0` | ISC |
| `ssl_client-1.37.0-r32` | GPL-2.0-only |
| `utmps-libs-0.1.3.3-r0` | ISC |
| `vim-9.2.1352-r0` | Vim |
| `vim-common-9.2.1352-r0` | Vim |
| `xxd-9.2.1352-r0` | Vim |
| `zlib-1.4-r0` | Zlib |
| `zstd-libs-1.6.0-r1` | BSD-3-Clause OR GPL-2.0-or-later |


### Alpine packages, in the kube pod's image

A shell, the GNU tools, jq and the editors. From the same mirror, and
**not pinned** either. This is what the last build recorded here took
(31 packages; written by `tools/build-image.sh kube` into
`tools/kube-image-packages.tsv`).

| Package and version | Licence |
|---|---|
| `acl-libs-2.3.2-r1` | LGPL-2.1-or-later AND GPL-2.0-or-later |
| `alpine-baselayout-3.7.2-r1` | GPL-2.0-only |
| `alpine-baselayout-data-3.7.2-r1` | GPL-2.0-only |
| `bash-5.3.9-r1` | GPL-3.0-or-later |
| `busybox-1.37.0-r32` | GPL-2.0-only |
| `busybox-binsh-1.37.0-r32` | GPL-2.0-only |
| `coreutils-9.11-r0` | GPL-3.0-or-later |
| `coreutils-env-9.11-r0` | GPL-3.0-or-later |
| `coreutils-fmt-9.11-r0` | GPL-3.0-or-later |
| `coreutils-sha512sum-9.11-r0` | GPL-3.0-or-later |
| `diffutils-3.12-r0` | GPL-3.0-or-later |
| `findutils-4.10.0-r1` | GPL-3.0-or-later |
| `grep-3.12-r0` | GPL-3.0-or-later |
| `jq-1.8.2-r0` | MIT |
| `less-702-r0` | GPL-3.0-or-later OR BSD-2-Clause |
| `libattr-2.5.2-r2` | LGPL-2.1-or-later |
| `libcrypto3-3.5.10-r0` | Apache-2.0 |
| `libncursesw-6.6_p20260516-r0` | X11 |
| `musl-1.2.6-r3` | MIT |
| `nano-9.3-r0` | GPL-3.0-or-later |
| `ncurses-terminfo-base-6.6_p20260516-r0` | X11 |
| `oniguruma-6.9.10-r0` | BSD-2-Clause |
| `pcre2-10.49-r0` | BSD-3-Clause |
| `pixman-0.46.4-r0` | MIT |
| `readline-8.3.3-r1` | GPL-3.0-or-later |
| `sed-4.9-r2` | GPL-3.0-or-later |
| `skalibs-libs-2.15.0.0-r0` | ISC |
| `utmps-libs-0.1.3.3-r0` | ISC |
| `vim-9.2.1352-r0` | Vim |
| `vim-common-9.2.1352-r0` | Vim |
| `xxd-9.2.1352-r0` | Vim |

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
