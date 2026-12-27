#!/bin/bash
# The browser engine: web/page/engine/jangdan.wasm. Then serve web/page with any static server.
set -euo pipefail
cd "$(dirname "$0")"; root=$(cd .. && pwd)
RUSTFLAGS="-C target-feature=+simd128 --remap-path-prefix=$root=. --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo --remap-path-prefix=${RUSTUP_HOME:-$HOME/.rustup}=rustup" cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/jangdan_web.wasm page/engine/jangdan.wasm
