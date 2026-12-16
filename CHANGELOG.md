# Changelog

All notable changes to orbinum/crypto: the crates and the `@orbinum/crypto` package, which
share one version (`[workspace.package]` in `Cargo.toml`).

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this
project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html). Until 1.0, a
minor version may break: any change to an AIR, its parameters, a primitive, a key
derivation or a memo format changes what the node accepts or what a wallet can open. Such
changes are marked **breaking**.

## [Unreleased]

## [0.2.0] - 2026-12-15

### Changed

- `orbinum-memo`: `chacha20poly1305` 0.11 (`aead` 0.6): the memo AEAD seals and opens
  through `AeadInOut`, with fixed-size keys, nonces and tags instead of the deprecated
  `from_slice`. The dependency tree drops `opaque-debug` and `version_check`.
- `orbinum-keys`: `ml-kem` 0.3.7 (declared minimum raised from 0.3.4). `rand` 0.10.5.
- **Breaking** for stored statement JSON: the AIR names start at v1, with the node's
  statement version 1: `orbinum/transfer/v1-n{2,4,8}` (was `v3-n…`) and
  `orbinum/unshield/v1` (was `v2`); `orbinum/unshield-call/v1` keeps its name. A name labels a statement and is checked by the wasm against the shape; it is not in
  the transcript, so proofs and the pinned digests are unchanged. A statement JSON that names
  an old AIR is refused by `verifyTransfer`.
- Keys, addresses, memos and proofs are unchanged: every vector passes as it is.

## [0.1.0] - 2026-12-13

### Added

- `orbinum-primitives`: width-24 Poseidon1 over KoalaBear with 48-byte digests, notes,
  nullifiers, the depth-20 pool tree, view keys and call accounts.
- `orbinum-keys`:
  - key derivation from the wallet root, by account and, for the owner and X-Wing key, by
    address of the account (`spending_key_at`, `kem_key_at`, `view_key_at`; address 0 is
    the main one, the only one wallets use for now);
  - X-Wing (`draft-connolly-cfrg-xwing-kem-11`), `orbpq1` addresses and bundles;
  - ML-DSA-44 (FIPS 204) account signatures (`signing`): the key from the wallet root
    (`orbinum/v1/account-signing`), signatures under a context (`orbinum/v1/extrinsic`,
    `orbinum/v1/bind-key`) with the caller's randomness, and the key's EVM address (20
    bytes of SHAKE256) and account (`[address ‖ 0x00×12]`).
- `orbinum-memo`: hash-ratchet channels, tagged memos and X-Wing handshakes with the
  sender's recovery block.
- `orbinum-air`: the unshield, unshield-call and transfer (2/4/8) AIRs, their pinned
  128-bit parameters, `prove`, `verify` and the `Verifier`s.
- `orbinum-wasm`: the `@orbinum/crypto` package: keys, addresses, payment requests,
  notes, memos, proofs and account signatures (`accountSigner`, `pqAddress`, `pqAccountId`,
  `signExtrinsic`, `signBindKey`, `verifyExtrinsic`), published to npm with provenance.
- Test vectors in `vectors/` (primitives, addresses, an account's addresses, bound outputs,
  memos, account keys and signatures), the documentation in `docs/`, CI and the release
  workflow: after CI, the version is verified, then the tag and the GitHub release are
  created, then the same tarball goes to npm by trusted publishing, with no stored token.

### Security

- `@orbinum/crypto` refuses:
  - hex inputs by their length, before they are decoded, so an oversized string allocates
    nothing;
  - all-zero signing randomness: a failing random source would make every signature
    deterministic;
  - a payload longer than the 256 bytes the runtime's `Verify` ever hands a signature
    (`MAX_PAYLOAD_BYTES`), so an account key signs no arbitrary data.
- Secrets are zeroed: the copy of the wallet root the API makes, the ML-DSA seed and its
  expanded key on drop; `signing::SecretKey` is not `Clone`.

[Unreleased]: https://github.com/orbinum/crypto/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/orbinum/crypto/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/orbinum/crypto/releases/tag/v0.1.0
