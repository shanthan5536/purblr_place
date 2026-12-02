#!/usr/bin/env bash
set -euo pipefail

rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown

mkdir -p web
cp target/wasm32-unknown-unknown/release/purble_place.wasm web/purble_place.wasm

echo "Copied WebAssembly build to web/purble_place.wasm"
