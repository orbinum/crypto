# Fuzzing

libFuzzer targets, built with [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz), for every
decoder and verifier that takes bytes from outside: the runtime's verifier intake, the memo
openers the wallet runs on what an indexer serves, and the address and key decoders a payer
runs on what a payee hands it. The threat model's surfaces S1, S4, S5 and S6
([threat model](../docs/security/threat-model.md)) are the scope. The node's `zk-verifier`
decodes each digest of an extrinsic with `digest_from_bytes` and calls these same verifiers,
so `digests`, `statements` and the proof targets cover its intake.

Every target checks that nothing panics, allocates without bound or loops. Most also check a
property:

| Target | Input | Property |
|---|---|---|
| `proof_unshield` | proof bytes for an honest unshield and call statement | only the honest proof verifies |
| `proof_transfer` | proof bytes for an honest transfer of each shape | only that shape's honest proof verifies; no proof verifies another shape's statement |
| `proof_wire` | proof bytes | a decoded proof encodes back to the same bytes |
| `statement_binding` | changes to an honest unshield or 2 → 2 transfer statement, or the chain id | the honest proof never verifies a changed statement |
| `statements` | any statement, chain id and short proof | a statement `public_values` refuses never verifies |
| `digests` | digests, values, assets, Merkle paths, limbs | a digest decodes only from canonical words and encodes back |
| `memos` | memo bytes | only what was sealed opens, to the sealed note; a decoded note encodes back |
| `addresses` | `orbpq1` text and bundle bytes | each decodes only from the form its encoder writes |
| `keys` | X-Wing keys and ciphertexts, ML-DSA-44 keys and signatures | every check returns; a made-up signature never verifies |

The fixtures in `src/fixtures/` are built once per process: an honest proof of each kind from
the `samples` witnesses, and the memos, addresses and bundles `vectors/` pins with the keys
that open them. Mutating a fixture reaches past the first length check, where random bytes
never get.

## Running

This is its own workspace: cargo-fuzz needs a nightly toolchain and sanitizers, and the
crates' pinned toolchain never sees it. It links `patches/p3-air` as the runtime does.

```sh
cargo install cargo-fuzz
cd fuzz
cargo +nightly run --release --bin seeds        # writes the starting corpus under corpus/
cargo +nightly fuzz run -O proof_unshield -- -max_total_time=600 -fork=4
cargo +nightly fuzz list                        # every target
```

`-O` builds with optimisations; the release profile in `Cargo.toml` keeps debug assertions
and overflow checks on, so arithmetic overflow panics as it would in a debug build. A crash is written under `artifacts/<target>/`; replay it with
`cargo +nightly fuzz run -O <target> artifacts/<target>/<file>`. `corpus/`, `artifacts/` and
`coverage/` are not committed.

CI runs every target for a short time on each pull request (`.github/workflows/fuzz.yml`)
and for longer every night.
