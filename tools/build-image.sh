#!/bin/sh
# Builds the terakoya's container images:
#
#   terakoya          the built site and its server     (Containerfile)
#   terakoya-runner   the Rust compiler and the runner  (Containerfile.runner)
#   terakoya-jj       jj, git, bash, the GNU tools,     (Containerfile.jj)
#                     jq, shellcheck and editors
#   terakoya-cargo    the Rust toolchain, bash, the     (Containerfile.cargo)
#                     GNU tools and editors
#   terakoya-kube     kubectl, a practice cluster      (Containerfile.kube)
#                     (kwok), bash, the GNU tools and
#                     editors
#
#   tools/build-image.sh                 the first two, for a Raspberry Pi (arm64)
#   tools/build-image.sh site            only the first
#   tools/build-image.sh runner          only the second
#   tools/build-image.sh jj              only the third
#   tools/build-image.sh cargo           only the fourth
#   tools/build-image.sh kube            only the fifth
#   tools/build-image.sh signin          fetch the sign-in door's images
#                                        (not built here; see deploy/README.md)
#   ARCH=amd64 tools/build-image.sh      for an ordinary desk machine
#
# For each image it leaves two things behind:
#
#   an image in this machine's store   localhost/terakoya:VERSION-ARCH
#   a file to carry to the cluster     dist-image/terakoya-VERSION-ARCH.tar
#
# deploy/README.md says how to get either one onto the cluster.
#
# Needs podman (or docker with buildx: CONTAINER=docker) and the network: it
# fetches the Rust image and the crates. It needs no emulator, even when the
# image is for another kind of machine (the Containerfile says why).
#
# Other settings:
#   PREFIX=registry.lan:5000   name the images for a registry of yours
#   VERSION=0.2.0              the tag; defaults to the server's version
#
# WHERE THINGS COME FROM. Each outside thing a build reaches for can be given
# another source, for building where there is no internet. Set any of these
# in the environment; unset, each keeps the pinned public default written in
# the Containerfile (or below, for the three images that are fetched whole).
# deploy/README.md says what each must be.
#
#   BUILDER=         an image with Rust, to compile with
#   RUNNER_BASE=     the image students' Rust is built and run in
#   ALPINE_MIRROR=   where Alpine's packages come from (the jj, cargo and
#                    kube images)
#   ALPINE_BRANCH=   which Alpine, e.g. v3.24
#   JJ_SOURCE=       where jj's releases come from
#   RUST_SOURCE=     where Rust's releases come from (the cargo image)
#   KWOK_SOURCE=, K8S_SOURCE=, ETCD_SOURCE=
#                    where kwok's, Kubernetes's and etcd's releases come
#                    from (the kube image)
#   OAUTH2_PROXY_IMAGE=, KUBECTL_IMAGE=, DEX_IMAGE=
#                    each a whole image reference, in place of the public
#                    one and its digest
set -eu

CONTAINER="${CONTAINER:-podman}"
ARCH="${ARCH:-arm64}"
PREFIX="${PREFIX:-localhost}"
root="$(cd "$(dirname "$0")/.." && pwd)"
VERSION="${VERSION:-$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/server/Cargo.toml" | head -n 1)}"

# The sources named in the environment, as --build-arg for a build. A
# Containerfile that has no such setting ignores it (with a note).
sources() {
    for name in BUILDER RUNNER_BASE ALPINE_MIRROR ALPINE_BRANCH JJ_SOURCE RUST_SOURCE KWOK_SOURCE K8S_SOURCE ETCD_SOURCE; do
        eval "value=\${$name:-}"
        [ -z "$value" ] || printf -- '--build-arg %s=%s ' "$name" "$value"
    done
}

build() {  # build NAME CONTAINERFILE
    image="$PREFIX/$1:$VERSION-$ARCH"
    file="$root/dist-image/$1-$VERSION-$ARCH.tar"
    # shellcheck disable=SC2046
    "$CONTAINER" build --platform "linux/$ARCH" $(sources) -t "$image" -f "$root/$2" "$root"
    mkdir -p "$root/dist-image"
    rm -f "$file"
    "$CONTAINER" save -o "$file" "$image"
    echo
    echo "image: $image"
    echo "file:  ${file#"$root"/}  ($(du -h "$file" | cut -f1))"
    echo
}

site() {
    [ -f "$root/assets/vendor/pyodide/VERSION" ] \
        || { echo "assets/vendor/pyodide is missing: run tools/fetch-vendor.sh first" >&2; exit 1; }
    build terakoya Containerfile
}

# The image's label is not proof of what is inside it: look for the
# compiler's own folder, which is named for the machine it runs on.
runner() {
    build terakoya-runner Containerfile.runner
    if [ -n "${RUNNER_BASE:-}" ]; then
        echo "not checked: with a RUNNER_BASE of your own, make sure yourself that it holds rustc and cc for $ARCH"
        return
    fi
    case "$ARCH" in arm64) want=aarch64 ;; amd64) want=x86_64 ;; *) want="$ARCH" ;; esac
    held="$("$CONTAINER" create --platform "linux/$ARCH" "$PREFIX/terakoya-runner:$VERSION-$ARCH")"
    found="$("$CONTAINER" export "$held" | tar -tf - | grep -c "rustup/toolchains/[^/]*$want[^/]*/bin/rustc$" || true)"
    "$CONTAINER" rm "$held" >/dev/null
    [ "$found" = 1 ] || { echo "the runner image does not hold a Rust compiler for $want: do not use it" >&2; exit 1; }
    echo "checked: the runner image holds the $want compiler"
}

# Other people's images, for the sign-in door: fetched as they are, named
# for the manifests, and written to files to carry. Each is pinned by the
# digest for one kind of machine, never by the digest that covers them all
# (Containerfile.runner says what went wrong when that was done).
fetch() {  # fetch NAME TAG SOURCE ARM64_DIGEST AMD64_DIGEST [OTHER-REFERENCE]
    case "$ARCH" in arm64) digest="$4" ;; amd64) digest="$5" ;; *) echo "no $1 for $ARCH" >&2; exit 1 ;; esac
    image="$PREFIX/$1:$2-$ARCH"
    file="$root/dist-image/$1-$2-$ARCH.tar"
    # The public image at its pinned digest, unless another was named.
    from="${6:-$3@$digest}"
    "$CONTAINER" pull -q --platform "linux/$ARCH" "$from" >/dev/null
    "$CONTAINER" tag "$from" "$image"
    got="$("$CONTAINER" image inspect "$image" --format '{{.Architecture}}')"
    [ "$got" = "$ARCH" ] || { echo "$image is for $got, not $ARCH: do not use it" >&2; exit 1; }
    mkdir -p "$root/dist-image"
    rm -f "$file"
    "$CONTAINER" save -o "$file" "$image"
    echo "image: $image"
    echo "file:  ${file#"$root"/}  ($(du -h "$file" | cut -f1))"
    echo
}

signin() {
    fetch oauth2-proxy v7.15.6 quay.io/oauth2-proxy/oauth2-proxy \
        sha256:694eee97720cc1f211b3aaeff32e43ea5db9dd2826c00ef8f8fd2ea93ffddd12 \
        sha256:01da265f8e371e6d3043b97829e171f3e4d53f9dc3817be15fb4fc29c92fe2a6 \
        "${OAUTH2_PROXY_IMAGE:-}"
    # Stands beside the keeper and speaks to the cluster for it.
    fetch kubectl v1.37.2 registry.k8s.io/kubectl \
        sha256:1c652f3ee7a49fea921d49ba8102b5fd3d909f6561e2fd02acf0bbd3e8547153 \
        sha256:d85a5b8b12b50020cc8e3f748cec093cc3746ca250c2b5ed34646b764cf927dc \
        "${KUBECTL_IMAGE:-}"
    # The stand-in sign-in service, for trying the door without GitLab.
    fetch dex v2.41.1 ghcr.io/dexidp/dex \
        sha256:4ef1c507feb9cdb4c0c06c19823562b2ab4631659710ce4219a9c5261750a2de \
        sha256:bdf1b97afc58a4b5696348d9f15f02654688a9620cf4ca510ff36fcbbf54a86e \
        "${DEX_IMAGE:-}"
}

case "${1:-both}" in
    site) site ;;
    runner) runner ;;
    both) site; runner ;;
    jj)
        build terakoya-jj Containerfile.jj
        # What Alpine packages this build holds, kept for the bill of materials.
        held="$("$CONTAINER" create --platform "linux/$ARCH" "$PREFIX/terakoya-jj:$VERSION-$ARCH")"
        "$CONTAINER" cp "$held:/usr/share/terakoya/alpine-packages.tsv" "$root/tools/jj-image-packages.tsv"
        "$CONTAINER" rm "$held" >/dev/null
        echo "wrote tools/jj-image-packages.tsv ($(wc -l < "$root/tools/jj-image-packages.tsv") packages)"
        ;;
    signin) signin ;;
    cargo)
        build terakoya-cargo Containerfile.cargo
        # What Alpine packages this build holds, kept for the bill of materials.
        held="$("$CONTAINER" create --platform "linux/$ARCH" "$PREFIX/terakoya-cargo:$VERSION-$ARCH")"
        "$CONTAINER" cp "$held:/usr/share/terakoya/alpine-packages.tsv" "$root/tools/cargo-image-packages.tsv"
        "$CONTAINER" rm "$held" >/dev/null
        echo "wrote tools/cargo-image-packages.tsv ($(wc -l < "$root/tools/cargo-image-packages.tsv") packages)"
        ;;
    kube)
        build terakoya-kube Containerfile.kube
        # What Alpine packages this build holds, kept for the bill of materials.
        held="$("$CONTAINER" create --platform "linux/$ARCH" "$PREFIX/terakoya-kube:$VERSION-$ARCH")"
        "$CONTAINER" cp "$held:/usr/share/terakoya/alpine-packages.tsv" "$root/tools/kube-image-packages.tsv"
        "$CONTAINER" rm "$held" >/dev/null
        echo "wrote tools/kube-image-packages.tsv ($(wc -l < "$root/tools/kube-image-packages.tsv") packages)"
        ;;
    *) echo "usage: tools/build-image.sh [site|runner|both|jj|cargo|kube|signin]" >&2; exit 2 ;;
esac
