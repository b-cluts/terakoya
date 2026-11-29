# The terakoya's image: the built site and the server that hands it out,
# and beside it the keeper (keeper/), which the sign-in deployment runs from
# this same image.
#
# Build it with tools/build-image.sh, which says how; deploy/README.md says
# what to do with the result.
#
# The first stage runs on the machine doing the build, whatever it is, and
# cross-compiles the server for the machine the image is for. Nothing is ever
# run for the target inside the build, so a desk machine can make the arm64
# image for a Raspberry Pi with no emulator. The same file builds on a Pi.

# SETTINGS. Every outside thing this build reaches for is named here, and
# can be given another value with --build-arg (tools/build-image.sh passes
# them on from the environment). Where there is no internet, point each at
# whatever stands in for it there. deploy/README.md has the full list.
#
# BUILDER: an image with Rust in it, to compile with. The default is the
# official one, pinned by digest (rust:1.100-alpine). Any image will do that
# has cargo and, already installed, the Rust target for the machine the
# image is for (x86_64- or aarch64-unknown-linux-musl).
ARG BUILDER=docker.io/library/rust@sha256:8d0e82abfdf9a38071e07cabc5afba4ddbe077631a80e4e742a760c38beadc33

FROM --platform=$BUILDPLATFORM $BUILDER AS build

# Filled in by the build: arm64 for a Pi, amd64 for a desk machine.
ARG TARGETARCH

WORKDIR /src

# The Rust libraries, from the repository itself: nothing is fetched.
COPY .cargo .cargo
COPY vendor vendor

# The server first, so that editing a page does not compile it again.
COPY server server
COPY keeper keeper
# musl makes a program that needs no outside libraries, so the last stage
# holds nothing but the program. rust-lld, which comes with Rust, links for
# any machine, so no cross compiler is installed.
RUN set -eu; \
    case "$TARGETARCH" in \
      arm64) target=aarch64-unknown-linux-musl ;; \
      amd64) target=x86_64-unknown-linux-musl ;; \
      *) echo "no build for $TARGETARCH" >&2; exit 1 ;; \
    esac; \
    rustup target list --installed | grep -qx "$target" || rustup target add "$target"; \
    for part in server keeper; do \
      RUSTFLAGS="-C linker=rust-lld" \
        cargo build --release --locked --offline --manifest-path "$part/Cargo.toml" --target "$target"; \
      cp "$part/target/$target/release/terakoya-$part" "/terakoya-$part"; \
    done

# The site. The builder runs here, on the build machine.
COPY builder builder
RUN cargo build --release --locked --offline --manifest-path builder/Cargo.toml
COPY credits.toml ./
COPY assets assets
COPY pages pages
RUN test -f assets/vendor/pyodide/VERSION \
      || { echo "assets/vendor/pyodide is missing: run tools/fetch-vendor.sh first" >&2; exit 1; }; \
    builder/target/release/terakoya-builder . && mkdir /data


FROM scratch

COPY --from=build /terakoya-server /terakoya-server
COPY --from=build /terakoya-keeper /terakoya-keeper
COPY --from=build /src/dist /site
# An empty folder for the ledger, owned by the user below. Mount storage that
# lasts over it: without that, the ledger dies with the container.
COPY --from=build --chown=65532:65532 /data /data

ENV TERAKOYA_LISTEN=0.0.0.0:8000 \
    TERAKOYA_SITE=/site \
    TERAKOYA_DATA=/data

# Not root. There is no user list in the image, so it is a bare number.
USER 65532:65532
EXPOSE 8000
VOLUME /data
ENTRYPOINT ["/terakoya-server"]
