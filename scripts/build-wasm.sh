#!/usr/bin/env bash
# Builds crates/wasm into crates/wasm/pkg: the npm package @orbinum/crypto.
# Needs the wasm32-unknown-unknown target and wasm-bindgen-cli at the exact
# version of the wasm-bindgen crate (cargo install wasm-bindgen-cli --version 0.2.100).
set -euo pipefail
cd "$(dirname "$0")/.."
TARGET_DIR="${CARGO_TARGET_DIR:-target}"
cargo build --release --locked -p orbinum-wasm --target wasm32-unknown-unknown
rm -rf crates/wasm/pkg
wasm-bindgen --target web --out-dir crates/wasm/pkg --out-name orbinum_crypto \
  "$TARGET_DIR/wasm32-unknown-unknown/release/orbinum_wasm.wasm"
cp crates/wasm/npm/package.json crates/wasm/npm/README.md crates/wasm/pkg/
cp LICENSE NOTICE crates/wasm/pkg/
echo "built crates/wasm/pkg ($(du -h crates/wasm/pkg/orbinum_crypto_bg.wasm | cut -f1) wasm)"
