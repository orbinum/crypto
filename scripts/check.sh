#!/usr/bin/env bash
# What "ready to commit" means for this workspace (docs/development/architecture.md, Checking):
# one version across Cargo and npm, formatting, the architecture rules (orbinum-arch over
# arch.toml), Clippy with warnings as errors, every test, the independent soundness recalculation,
# the SMT check when cvc5 is installed,
# the no_std build of the crates the runtime uses, and the npm package, loaded in Node against the
# vectors when node is installed. Stops at the first failure.
set -euo pipefail
cd "$(dirname "$0")/.."

echo "== version"
bash scripts/check-version.sh

echo "== fmt"
cargo fmt --all -- --check

echo "== architecture (orbinum-arch, arch.toml)"
if ! command -v orbinum-arch > /dev/null; then
  echo "orbinum-arch is missing: cargo install orbinum-arch --version 0.2.0 --locked" >&2
  exit 1
fi
orbinum-arch
echo "== clippy"
cargo clippy --workspace --all-targets --all-features -- -D warnings

echo "== tests"
cargo test --release --workspace --all-features
echo "== pinned proofs (the sequential prover the wallet ships; parallel proofs differ)"
cargo test --release -p orbinum-air --features samples --test e2e pinned_proofs
echo "== soundness recalculated apart from p3-security"
python3 scripts/soundness.py > /dev/null
if command -v "${CVC5:-cvc5}" > /dev/null; then
  echo "== SMT check: every AIR's specification, for every trace"
  cargo test --release -p orbinum-air --test e2e smt_specs -- --ignored
else
  echo "== SMT check skipped: no cvc5 (set CVC5 or put it on the path)"
fi

echo "== no_std (wasm32v1-none): the crates the node's runtime builds"
for crate in orbinum-primitives orbinum-keys orbinum-memo orbinum-air; do
  cargo build --release -p "$crate" --target wasm32v1-none
done

echo "== npm package (@orbinum/crypto)"
bash scripts/build-wasm.sh
if command -v node > /dev/null; then
  node scripts/smoke-wasm.mjs
else
  echo "== npm package smoke test skipped: no node"
fi

echo "== ready"
