#!/usr/bin/env bash
# Builds the site for Vercel into dist/: the existing JavaScript pages at the root and the Rust life counter in
# dist/life-counter/. api/players.js is deployed by Vercel itself and is not part of dist/.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$ROOT/dist"
TRUNK_VERSION="0.22.2"
TOOLS="$ROOT/.build-tools"

# The Vercel build image has no Rust; a local build uses the toolchain that is already installed.
if ! command -v cargo >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --profile minimal --default-toolchain stable --target wasm32-unknown-unknown
  # shellcheck source=/dev/null
  source "$HOME/.cargo/env"
fi
rustup target add wasm32-unknown-unknown
# Rust needs a C linker for build scripts; install one if the image has none.
if ! command -v cc >/dev/null 2>&1; then
  dnf install -y gcc
fi

if ! command -v trunk >/dev/null 2>&1; then
  mkdir -p "$TOOLS"
  # The musl build: the glibc build needs a newer glibc than Vercel's Amazon Linux 2023 image has.
  curl --proto '=https' --tlsv1.2 -sSfL \
    "https://github.com/trunk-rs/trunk/releases/download/v${TRUNK_VERSION}/trunk-x86_64-unknown-linux-musl.tar.gz" \
    | tar -xz -C "$TOOLS"
  export PATH="$TOOLS:$PATH"
fi

rm -rf "$OUT"
mkdir -p "$OUT"

# The JavaScript pages that are not rewritten yet. life-counter.html is left out: vercel.json redirects it.
cp "$ROOT"/{index.html,manager.html,app.js,calendar-page.js,database-ui.js,pwa.js,styles.css,sw.js,manifest.webmanifest} "$OUT/"
cp -R "$ROOT/icons" "$OUT/icons"

(cd "$ROOT/web" && trunk build --release --public-url /life-counter/ --dist "$OUT/life-counter")
rm -f "$OUT/life-counter/.trunk-lock"
node "$ROOT/scripts/write-service-worker.mjs" "$OUT/life-counter"
