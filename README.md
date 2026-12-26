# orbinum/crypto

The post-quantum cryptography of Orbinum's shielded pool, in one Rust workspace. It holds:
- the hash every note is built from;
- the keys and addresses that own notes;
- the encrypted memos that carry them;
- the STARK proofs that spend them.

The wallets run the prover. Every node of the chain runs the verifier.

- **Post-quantum by construction.** Ownership is knowledge of a Poseidon1 preimage. The
  KEM is X-Wing (ML-KEM-768 + X25519). Proofs are hash-based STARKs with at least 132 proven bits.
  No elliptic curve protects a note.
- **One code base for both sides.** With a STARK the AIR *is* the verification key. The
  wallet's prover and the node's verifier must build from the same code at the same
  version, so they live together here.
- **Specified by its vectors.** `vectors/` pins every output that another implementation
  (TypeScript SDK, indexer, node) must reproduce.

Status: testnet. Version 0.3.1: the node pins its tag and wallets install
`@orbinum/crypto` from npm. No external audit yet.

## Crates

| Crate | `no_std` | Contents |
|---|---|---|
| `orbinum-primitives` | yes | Poseidon1 over KoalaBear (width 24, 48-byte digests), notes, nullifiers, the depth-20 pool tree, call accounts |
| `orbinum-keys` | yes (+ `alloc`) | key derivation from the wallet root, X-Wing, `orbpq1` addresses and bundles |
| `orbinum-memo` | yes (+ `alloc`) | encrypted memos: hash-ratchet channels, tagged memos, X-Wing handshakes |
| `orbinum-air` | yes (+ `alloc`) | the unshield, unshield-call and transfer (2/4/8) AIRs on Plonky3, their pinned parameters, `prove` and `verify` |
| `orbinum-wasm` | no | the npm package `@orbinum/crypto` for the wallets |
| `orbinum-arch` | no | the architecture rules, written as tests (not shipped) |

Dependencies point one way: `primitives → keys → memo → air → wasm`, with `air`
depending on `primitives` only.

## Documentation

### Protocol: what the code computes

- [Primitives](docs/protocol/primitives.md): field, hash, notes, nullifiers, the pool tree,
  call accounts.
- [Keys and addresses](docs/protocol/keys.md): derivation from the wallet root, X-Wing,
  `orbpq1`.
- [Memos](docs/protocol/memos.md): channels, the tagged and handshake formats, the sender's
  recovery.
- [Proofs](docs/protocol/proofs.md): the statements, the AIRs, the STARK configuration, cost.
- [Test vectors](docs/protocol/test-vectors.md): what `vectors/` pins and how to regenerate
  it.

### Integration: building on it

- [Consumers](docs/integration/consumers.md): how the node and the wallets depend on this
  workspace, and what they must keep in step.
- [The `@orbinum/crypto` package](docs/integration/wasm-package.md): building it, its
  encoding, its functions.

### Development: working on it

- [Architecture](docs/development/architecture.md): the rules every crate follows, which
  `crates/arch` enforces.
- [Building and testing](docs/development/building-and-testing.md): toolchain, commands,
  `scripts/check.sh`, measurements.
- [CI, releases and repository protection](docs/development/releasing.md): versioning, the
  CHANGELOG, the CI jobs, how a release is cut, the rulesets of `main` and the tags.

### Security

- [Threat model](docs/security/threat-model.md): principals, assets, surfaces and the
  invariants each one keeps.
- [Soundness](SOUNDNESS.md): each claim graded as proved, checked, tested, argued, assumed
  or trusted, the assumptions and trusted code under it, and its limitations.
- [Ledger soundness](docs/security/ledger.md): what a verified proof and the pool's own
  checks guarantee together: supply, spend authority, one spend per note, binding.
- [Fuzzing](fuzz/README.md): libFuzzer targets for every decoder and verifier that takes
  bytes from outside.

### Dependencies

- [Pinned dependencies](docs/dependencies/pinned-dependencies.md): the external
  cryptography and how each piece is pinned.
- [Upstream contributions](docs/dependencies/upstream-contributions.md): the plan to move
  the [p3-air patch](patches/p3-air/ORBINUM.md) into Plonky3.

## Quick start

```sh
cargo test --release --workspace --all-features   # every test
scripts/check.sh                                  # everything a change must pass
scripts/build-wasm.sh                             # @orbinum/crypto into crates/wasm/pkg
```

The toolchain is pinned in `rust-toolchain.toml` to the node's (Rust 1.93.0).

## Repository layout

```text
.github/     CI, release, Dependabot and the rulesets' source
crates/      the six crates
docs/        the documentation above
fuzz/        libFuzzer targets (cargo-fuzz), their own workspace
patches/     p3-air 0.8.0 with Orbinum's patch, applied through [patch.crates-io]
scripts/     check, version, wasm build, rulesets, cross-repository e2e, round constants,
             soundness recalculation
vectors/     the pinned outputs every implementation must reproduce
CHANGELOG.md the changes of each version
SOUNDNESS.md what each claim rests on
deny.toml    the dependency policy CI enforces
```

## License

[Apache-2.0](LICENSE). `patches/p3-air` keeps Plonky3's own `MIT OR Apache-2.0` licence.
