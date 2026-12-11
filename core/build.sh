#!/bin/sh
# Tests the Rust core, compiles it to WebAssembly and puts it where the page loads it: js/core.wasm (committed, so
# the site itself still needs no build). Run this after any change under core/. Needs Rust (https://rustup.rs) and
# its WebAssembly target: rustup target add wasm32-unknown-unknown
set -eu
cd "$(dirname "$0")"
cargo test --quiet
cargo build --release --target wasm32-unknown-unknown --quiet
cp target/wasm32-unknown-unknown/release/worldtime_core.wasm ../js/core.wasm
echo "js/core.wasm: $(wc -c < ../js/core.wasm | tr -d ' ') bytes"
