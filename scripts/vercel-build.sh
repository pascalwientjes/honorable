#!/usr/bin/env bash
# Builds the calendar at dist/ and the other Rust apps in their own subdirectories.
# Vercel deploys api/ separately.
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

# The calendar first: it is built into dist/ itself, which Trunk empties. The old JavaScript pages are not deployed;
# vercel.json redirects life-counter.html and manager.html.
(cd "$ROOT/web" && trunk build calendar/index.html --release --public-url / --dist "$OUT")
(cd "$ROOT/web" && trunk build --release --public-url /life-counter/ --dist "$OUT/life-counter")
(cd "$ROOT/web" && trunk build manager/index.html --release --public-url /manager/ --dist "$OUT/manager")
(cd "$ROOT/web" && trunk build calculator/index.html --release --public-url /calculator/ --dist "$OUT/calculator")
(cd "$ROOT/web" && trunk build leaderboard/index.html --release --public-url /leaderboard/ --dist "$OUT/leaderboard")
rm -f "$OUT/leaderboard/.trunk-lock" "$OUT/calculator/.trunk-lock" "$OUT/.trunk-lock" "$OUT/life-counter/.trunk-lock" "$OUT/manager/.trunk-lock"
node "$ROOT/scripts/write-service-worker.mjs" "$OUT" calendar
node "$ROOT/scripts/write-service-worker.mjs" "$OUT/life-counter" life-counter
node "$ROOT/scripts/write-service-worker.mjs" "$OUT/manager" manager
node "$ROOT/scripts/write-service-worker.mjs" "$OUT/calculator" calculator
node "$ROOT/scripts/write-service-worker.mjs" "$OUT/leaderboard" leaderboard

# Static admin shell. All calendar data and recurrence rules are read from the database.
cp -R "$ROOT/admin" "$OUT/swu-beheer"
