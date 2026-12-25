# Pinned dependencies

The cryptography this workspace trusts from outside, and how each piece is held in place.

## Plonky3

Every Plonky3 crate is pinned with `=0.8.0`. That covers the direct dependencies and the
transitive ones the AIRs reach: `p3-keccak`, `p3-maybe-rayon`, `p3-mds`, `p3-poseidon2`
and `p3-util`.
- The AIR and its parameters are the verification key, so a silent minor update could
  change what the node accepts.
- Moving to another Plonky3 version is a breaking change, and it has to happen on both
  sides at once (see [consumers](../integration/consumers.md)).
- Plonky3 0.9 (in release candidates since 2026-10) deprecates `p3-poseidon1-air` and
  `p3-poseidon2-air`, which `orbinum-air` uses today. Migrating to 0.9 is planned
  separately.

### The p3-air patch

`p3-air` is not taken from crates.io. It is a patched copy in
[`patches/p3-air`](../../patches/p3-air/ORBINUM.md), applied through
`[patch.crates-io]`:
- it makes the declared constraint degree authoritative;
- it shares one degree memo across constraints.

Together these take verification from ~60 ms to ~2–3 ms. The copy keeps Plonky3's
licences. The plan to upstream both changes and drop the patch is in
[upstream contributions](upstream-contributions.md).

## Other cryptography

| Crate | Version | Use |
|---|---|---|
| `ml-kem` | 0.3.7, `zeroize` | ML-KEM-768 inside X-Wing |
| `ml-dsa` | 0.1.3, `alloc`, `zeroize` | ML-DSA-44 account signatures (FIPS 204). Not independently audited yet; tested against the NIST ACVP and Wycheproof ML-DSA-44 vectors (`orbinum-keys` `ml_dsa_kat`) |
| `zeroize` (in `orbinum-wasm`) | 1 | Zeroes the copy of the wallet root the wasm API makes |
| `x25519-dalek` | 3, `static_secrets`, `zeroize` | X25519 inside X-Wing |
| `sha3` | 0.12 | SHA3-256: the X-Wing combiner and `orbpq1` addresses |
| `shake` | 0.1 | SHAKE256: key derivation, X-Wing key expansion, the memo KDF and post-quantum accounts |
| `tiny-keccak` | 2, `sha3` | SHA3-384 and SHA3-256 for the STARK commitments and the transcript |
| `chacha20poly1305` | 0.11 (`aead` 0.6, `AeadInOut`) | the memo AEAD |
| `bech32` | 0.12 | `orbpq1` addresses |
| `zeroize` | 1, `derive` | clearing secret intermediates |
| `wasm-bindgen` | `=0.2.100` | the npm package; `wasm-bindgen-cli` must match it exactly |

`Cargo.lock` is kept in the repository, so the versions that are not pinned exactly are
still fixed for this workspace's own builds.

The December 2026 security review checked every dependency against the OSV database. Two
advisories matched, and neither affects this workspace:
- RUSTSEC-2026-0620 (`curve25519-dalek` 4.1.3): it is in the AVX-512 backend, which is
  compiled only with a nightly toolchain, and the shipped targets are wasm32.
- RUSTSEC-2024-0436 (`paste`): it only reports that the crate is unmaintained. `paste` is a
  compile-time macro that `p3-field` pulls in. The [threat model](../security/threat-model.md) covers the
build and the pinned dependencies (surface S7).

Neither applies any more: `x25519-dalek` 3 builds on `curve25519-dalek` 5, and `cargo deny`
no longer reports `paste`. `deny.toml` ignores no advisory.
