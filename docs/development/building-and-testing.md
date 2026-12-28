# Building and testing

## Toolchain

`rust-toolchain.toml` pins Rust 1.93.0, the node's toolchain, so the runtime verifier builds
identically in both repositories. It also installs the targets the crates ship to:

| Target | For |
|---|---|
| `wasm32v1-none` | the node's runtime (`no_std`) |
| `wasm32-unknown-unknown` | `@orbinum/crypto` |
| `wasm32-wasip1` | measuring the prover under Node's WASI |

## Commands

```sh
cargo test --release --workspace --all-features   # every test; release, because production-parameter proofs are slow in debug
cargo build --release -p orbinum-air --target wasm32v1-none   # what the runtime builds (also primitives, keys, memo)
scripts/build-wasm.sh                             # @orbinum/crypto into crates/wasm/pkg
scripts/check.sh                                  # everything below
```

`scripts/check.sh` is what "ready to commit" means:
- one version across Cargo and npm (`scripts/check-version.sh`);
- formatting (`cargo fmt --check`);
- the architecture rules (`orbinum-arch` over `arch.toml`; it stops if the binary is
  missing);
- Clippy on every target and feature, with warnings as errors;
- every test;
- the pinned proofs: the sequential prover the wallet ships must reproduce
  byte-identical proofs (parallel proofs differ);
- the soundness recalculation (`scripts/soundness.py`): the proven bits recomputed apart
  from `p3-security`, which must agree with it and reach 132;
- the SMT check (`smt_specs`), when cvc5 is installed (`CVC5` or on the path);
- the `no_std` build for `wasm32v1-none` of the crates the runtime uses
  (`orbinum-primitives`, `orbinum-keys`, `orbinum-memo` and `orbinum-air`);
- the npm package build, then `scripts/smoke-wasm.mjs`, which loads it in Node and checks
  it against `vectors/memo.json`, when node is installed.

It stops at the first failure. CI runs the same checks, plus `cargo deny check` (see
[CI and releases](releasing.md)); run that one locally with
`cargo install cargo-deny && cargo deny check`.

## Tests

Each crate's tests follow [the architecture](architecture.md):

| Folder | Holds |
|---|---|
| `tests/unit/` | one file per source file, mirroring `src/`, through the public API |
| `tests/e2e/` | whole flows: a proof from the prover accepted by the verifier, malformed proofs refused, memos sealed and opened end to end, the pinned [vectors](../protocol/test-vectors.md) |
| `tests/support/` | shared fixtures |

`orbinum-arch` checks the architecture rules over every crate `arch.toml` lists (see
[architecture](architecture.md)).

## Constraint necessity

`crates/air/tests/e2e/constraint_necessity.rs` shows that each AIR needs each of its
constraints. For each constraint it searches for a trace that breaks only that constraint
and changes the public values. It takes about 20 minutes per AIR, 35 for the 8 → 8
transfer, so its tests are `#[ignore]`d:

```sh
cargo test --release -p orbinum-air --test e2e constraint_necessity -- --ignored
```

CI runs them, one AIR per job, on the latest commit of any pull request or push to `main`
that changes the AIRs, the primitives, the p3-air patch, the lockfile or the test itself
(`.github/workflows/necessity.yml`); the result is deterministic, so nothing else reruns it.

## SMT check

`crates/air/tests/e2e/smt_specs.rs` checks each AIR against a written specification for
every trace it accepts, not only the tested ones. It unrolls the constraints over every row
of a production-height trace, leaves the permutation free, encodes the rest as linear
integer arithmetic (`tests/support/e2e/smt`), and asks [cvc5](https://cvc5.github.io)
for a trace that breaks each claim: conservation over the integers, limb ranges, the
nonzero flag and the change, the leaf position, the Merkle ordering and every hash's
inputs and outputs. Each claim must have none. Honest traces must satisfy every hypothesis,
so the encoding rules out no trace the AIR accepts.

It takes under a minute and needs cvc5 1.5 (`CVC5`, or `cvc5` on the path):

```sh
CVC5=/path/to/cvc5 cargo test --release -p orbinum-air --test e2e smt_specs -- --ignored
```

CI runs it in the Test job, with cvc5's static build pinned by digest; `scripts/check.sh`
runs it when cvc5 is installed. `SMT_DUMP=<dir>` writes every script it sends to cvc5.

## Mutation testing

[cargo-mutants](https://mutants.rs) changes the code one operator or return value at a
time and checks that some test fails. It runs by hand, not in CI:

```sh
cargo install cargo-mutants --locked
cargo mutants --profile release -p orbinum-primitives -p orbinum-memo -p orbinum-keys
cargo mutants --profile release -p orbinum-air \
  --file "crates/air/src/common/proof/**" --file crates/air/src/common/bytes.rs \
  --file "crates/air/src/*/*_public.rs" --file crates/air/src/unshield/kind.rs \
  --file "crates/air/src/config/params/**" --file crates/air/src/config/stark/prover_seeds.rs \
  --file "crates/air/src/config/sha3/**" -- --test unit --lib
```

The AIRs' constraints are left out: constraint necessity deletes each one, a stronger
check than changing an operator. [SOUNDNESS.md](../../SOUNDNESS.md#evidence) lists the
mutants no test catches and why each one changes nothing.

## Fuzzing

`fuzz/` holds libFuzzer targets for the verifier intake, the memo openers and the address
and key decoders. It is its own workspace, built with nightly; see
[its README](../../fuzz/README.md). CI runs every target for two minutes on each pull
request and for twenty every night.

## Sanitizers

The crates forbid `unsafe`; their dependencies do not. AddressSanitizer runs the tests
with the standard library rebuilt under it, the AIRs' proving and verifying included, so
Plonky3's SIMD arithmetic and the RustCrypto code run as they ship. It needs nightly with
`rust-src`:

```sh
export RUSTFLAGS=-Zsanitizer=address RUSTDOCFLAGS=-Zsanitizer=address
ASAN="--release --target x86_64-unknown-linux-gnu -Zbuild-std"
cargo +nightly test $ASAN -p orbinum-primitives -p orbinum-memo -p orbinum-keys -p orbinum-wasm
cargo +nightly test $ASAN -p orbinum-air --features samples --test unit --test e2e \
  -- --skip smt_specs --skip constraint_necessity
```

It takes about ten minutes. CI runs it when the code or the lockfile changes
(`.github/workflows/sanitizers.yml`). Miri is not used: it interprets a Poseidon1
permutation slowly enough that the suite would take days, and it runs Plonky3's portable
path, not the SIMD code that ships.

## Measurements

Measurements are examples you run by hand. They are not tests.

```sh
cargo run --release -p orbinum-air --example measure            # unshield
cargo run --release -p orbinum-air --example measure_transfer   # transfer, every shape
cargo run --release -p orbinum-primitives --example hash_rate   # the permutation
```

## Generated constants

The Poseidon1 round constants in `orbinum-primitives` come from the Grain LFSR of the
Poseidon paper:
- `scripts/grain.py` prints them;
- `scripts/grain_rs.py` writes them as a Rust file.

Regenerate them only on purpose: new constants change every digest, every vector and every
proof.
