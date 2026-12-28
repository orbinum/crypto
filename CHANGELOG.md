# Changelog

All notable changes to orbinum/crypto: the crates and the `@orbinum/crypto` package, which
share one version (`[workspace.package]` in `Cargo.toml`).

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this
project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html). Until 1.0, a
minor version may break: any change to an AIR, its parameters, a primitive, a key
derivation or a memo format changes what the node accepts or what a wallet can open. Such
changes are marked **breaking**.

## [Unreleased]

Every proof, nullifier and memo changes: a chain on 0.3 resets its shielded state, and
wallets rescan from the reset.

### Added

- `orbinum-primitives`: the nullifier key `nk = C(tag(NULLIFIER_KEY), sk)`
  (`note::nullifier_key`, `tags::NULLIFIER_KEY = 6`). It computes the nullifiers of a
  spending key's notes and cannot spend them. `merkle::position(path)` reads a path's leaf
  index from its first `TREE_DEPTH` steps.
- `orbinum-keys`: `WalletRoot::nullifier_key(account)` and `nullifier_key_at(account,
  address)`.
- `orbinum-memo`: `NotePlaintext::commitment(h, owner)`, the commitment of a note to an
  owner, and `Message::index`.
- `orbinum-air`: `prover_config(s, air_id, chain, seeds)` builds the prover's
  configuration from `ProverSeeds`, which only `prover_seeds` makes, compares in constant
  time and wipes on drop; `verifier_config(s, air_id, chain)` builds the verifier's.
- `orbinum-air`: `ProveError::Entropy`, `ProveError::Chain`, `VerifyError::Chain`, and
  `TreeOutOfRange` in the statement and witness errors.
- `@orbinum/crypto`: `nullifierKey(sk)`. The package ships the `NOTICE` file next to the
  `LICENSE`.
- `orbinum-air` SMT check (`tests/e2e/smt_specs.rs`): every AIR's constraints, unrolled
  over a production-height trace with the permutation left free and encoded as linear
  integer arithmetic, imply its specification for every trace; cvc5 finds no
  counterexample. CI runs it in the Test job, and `scripts/check.sh` when cvc5 is
  installed.
- `orbinum-air` constraint-necessity tests: for every constraint of every AIR, a trace that
  breaks only it and changes the public values. They take 20 to 35 minutes per AIR and run
  when an AIR or what it depends on changes (`.github/workflows/necessity.yml`).
- `scripts/soundness.py` recomputes the proven bits apart from `p3-security`, from Block et
  al.'s round structure and DKT26's bound. CI requires it to agree with `config::security`,
  and `the_recalculation_describes_every_air` keeps its table of AIRs current.
- `orbinum-keys` tests ML-DSA-44 against the NIST ACVP key-generation, signature-generation
  and signature-verification vectors and the Wycheproof signing and verification vectors
  (`tests/e2e/ml_dsa_kat.rs`), for the interfaces Orbinum uses.
- `fuzz/`: libFuzzer targets for the proof decoder and both verifiers, statements, an
  honest proof against changed statements, digests, memo openers, addresses, bundles and
  keys. Every honest fixture is checked to verify, `proof_transfer` covers the three shapes,
  each refusing the others' proofs, and `statements` requires a refused statement to be
  refused before its proof is read. The targets build with debug assertions and overflow
  checks, and CI caps a single allocation at 512 MiB. CI runs them on every pull request
  and every night (`.github/workflows/fuzz.yml`).
- `.github/workflows/sanitizers.yml`: every crate's tests under AddressSanitizer, the AIRs'
  proving and verifying included, when the code or the lockfile changes.
- `scripts/smoke-wasm.mjs` loads the built npm package in Node and checks it against
  `vectors/memo.json`; CI's package job and `scripts/check.sh` run it.
- `SOUNDNESS.md` grades each claim (proved, checked, tested, argued, assumed, trusted),
  lists the assumptions and trusted code it rests on, the proven bits under each
  Johnson-regime bound, the evidence and its controls, and its limitations.
- `docs/security/ledger.md` argues what a verified proof and the pool's own checks
  guarantee together: supply, spend authority, one spend per leaf and binding.
- `arch.toml` declares each crate's layers and exemptions for
  [`orbinum-arch`](https://github.com/orbinum/rust-arch) 0.2.0, which CI's Architecture job
  and `scripts/check.sh` run. It replaces the workspace's own `crates/arch`.

### Changed

- **Breaking** `orbinum-primitives`: `note::nullifier(h, cm, tree, position, nk)` takes
  the note's tree index, its leaf position and the nullifier key:
  `nf = C(C([NF, position, tree, 0…], cm), nk)`. Every nullifier changes. Two leaves with
  one commitment, in one tree or in two, have two nullifiers, so the chain need not refuse a
  repeated commitment, and copying a pending shield no longer blocks it.
  `vectors/primitives.json` (version 4) adds each note's `nullifier_key`, `tree` and
  `position`.
- **Breaking** `orbinum-primitives`: `value::from_limbs` returns `Option<u128>`, `None` for
  a limb at or above 2^26 or a top limb at or above 2^24. It summed any limbs, overflowing
  in a debug build and wrapping in a release one.
- **Breaking** `orbinum-keys`: `WalletRoot::self_channel_seed`, `outgoing_secret` and
  `encapsulation_seed` return `Zeroizing<[u8; N]>`, so the caller's copy is wiped on drop.
- **Breaking** `orbinum-memo`: every key that seals a note is bound to the note's
  commitment, `kdf::note_key(key, cm) = kdf(NOTE_KEY, key ‖ cm)`: a tagged memo seals under
  `note_key(mk_n, cm)`, a handshake's note under `note_key(mk_0, cm)` and its recovery
  block under `note_key(kdf(OUTGOING_KEY, outgoing_secret ‖ ct_xwing), cm)`. The chain holds
  one plaintext per commitment, so a message index or encapsulation seed a wallet repeats
  (two devices on one mnemonic, a restore with a payment in flight) never seals two notes
  under one key and the zero nonce. The openers take the leaf's commitment.
  `vectors/memo.json` changes and pins each note's commitment.
- **Breaking** `orbinum-memo`: `tagged::seal(h, message, owner, note)` computes the
  commitment itself and returns `None` for a message below `FIRST_TAGGED` or a note with no
  commitment; `tagged::open` returns `None` below `FIRST_TAGGED`, so message 0 of a channel,
  the handshake's, is never sealed twice. `handshake::seal(h, root, account, index,
  recipient, note)` derives the encapsulation seed and the outgoing secret from one
  handshake index and the commitment from the recipient bundle's owner, so a caller cannot
  pair the seed of one index with the secret of another. `account::outgoing_secret`
  returns `Zeroizing<[u8; 32]>`. `ChainKey` no longer implements `PartialEq`.
- **Breaking** `orbinum-air`: both spend AIRs derive `NK` from `SK` (`R_NK`, the `NK`
  register) and hash the nullifier from it: an input takes 26 permutations in a transfer,
  the heights stay 128, 256 and 512, and the unshield schedule moves one row down. A `POS`
  column rebuilds the leaf's position from the Merkle bits (`POS' = (1 − reset)·POS +
  2^l·BIT'`, the weights a periodic column) and the nullifier's first row hashes
  `[NF, POS, TREE, 0…]` (`constraints::position`, `constraints::nullifier_input`), `TREE`
  a public value: the unshield statement ends with `tree` (before the call digest) and the
  transfer statement with one tree per input (`trees`), a dummy repeating the first real
  input's. A tree index at or above the field's order is refused (`TreeOutOfRange`). The
  AIRs are `orbinum/unshield/v2`, `orbinum/unshield-call/v2` and
  `orbinum/transfer/v2-n{2,4,8}`, for the node's statement version 2.
- **Breaking** `orbinum-air`: the Fiat–Shamir transcript starts from a domain label, the
  AIR's id, every FRI setting and size of the configuration, and the chain's id, its
  genesis hash (`config::transcript`, `CHAIN_ID_BYTES`). A proof verifies only under the
  AIR, the settings and the chain it was made for: it never replays on another network or
  on a chain with another genesis. `unshield::prove`/`verify`, `transfer::prove`/`verify`
  and both `Verifier::verify` take the chain's id and refuse one of zeros (`Chain`).
- **Breaking** `orbinum-air`: a proof's masking is hedged. `prover_seeds` derives the two
  seeds of `HidingFriPcs` as SHAKE256 of the AIR's name, the chain's id, the public values,
  the whole trace and the caller's entropy, so a repeated or weak entropy source never masks
  two different statements or witnesses alike, and a retried proof repeats itself byte for
  byte (the sequential prover). `prove` refuses 64 zero bytes of entropy
  (`ProveError::Entropy`). `config::config` is no longer public: the prover builds its
  configuration with `prover_config` and the verifier with `verifier_config`.
- **Breaking** `orbinum-air`: `PARAMS` grind 16 bits in the batch, query and out-of-domain
  phases and 8 in each commit round, for at least 132 proven bits on every AIR under the
  DKT26 bound (`MIN_PROVEN_BITS`): 135 for the unshield, the call and the 2 → 2 transfer,
  134 for the 4 → 4 and 8 → 8.
- **Breaking** `orbinum-air`: the permutation's trace keeps only the digest's 12 output
  lanes (`P2_KEPT`). No constraint read the other 12, so each AIR loses 6 columns and 12
  constraints.
- **Breaking** `orbinum-air`: proofs are encoded with `common::proof::wire` instead of
  postcard: integers keep their width, little-endian (a field element is 4 bytes, a
  SHA3-384 digest 48), and lengths and variant indices are minimal LEB128. Proofs shrink by
  12–18 KB (~7–8 %). A non-canonical encoding, a map, a length past the end and trailing
  bytes are refused. `postcard` is no longer a dependency.
- **Breaking** `@orbinum/crypto`:
  - `nullifier(commitment, tree, position, nk)` takes the leaf's tree index, its position
    and the nullifier key; a position outside the tree and a tree index at or above the
    field's order are refused. The unshield witness and statement JSON carry `tree`, a
    transfer input `tree` and the transfer statement `trees`.
  - `proveUnshield(witness, chain, entropy)`, `proveTransfer(witness, chain, entropy)`,
    `verifyUnshield(statement, chain, proof)` and `verifyTransfer(statement, chain, proof)`
    take the chain's genesis hash.
  - `sealTagged(channel, n, owner, note)` and `sealHandshake` compute the commitment from
    the note and its owner; `openTagged(channel, n, commitment, memo)`,
    `openHandshake(root, account, commitment, memo)` and `openOutgoing(root, account, index,
    commitment, memo)` take the leaf's.
- `orbinum-air`: `zk_budget_holds` checks at compile time that `PARAMS` open no more
  points of the ZK masks than they have degrees of freedom, `2^max_log_arity ·
  num_queries + 2 · EXT_DEGREE ≤ 2 · rows_for_zk(num_queries)` (218 of 256 with
  `PARAMS`), and that there is a random codeword per extension coordinate: raising the
  folding arity to 8 does not compile.
- `orbinum-air`: `prove` and `UnshieldWitness::statement` refuse a statement with the
  witness error of the same name (`From<StatementError> for WitnessError`).
- `orbinum-air` uses the `shake` crate for SHAKE256, as `orbinum-keys` and `orbinum-memo`
  do; `tiny-keccak` keeps SHA3 only.
- `@orbinum/crypto`: a JSON input it cannot read is refused with the kind of error, its line
  and its column, and never serde's message, which quoted the value refused; a bundle that
  is not hex is refused without echoing the character. `verifyUnshield` keeps its verifier.
- CI: a change to documentation only (`*.md` files, `docs/`) skips every build and test,
  and `All Checks Passed` still reports; fuzzing, sanitizers and necessity do not run for
  it either. A release refuses a tag on such a commit, whose CI built no package.

### Security

- `orbinum-keys` and `orbinum-memo` enable `shake`'s `zeroize` feature themselves, so the
  SHAKE256 state and reader that derive keys are wiped on drop whatever else is built.
- `orbinum-memo`: the openers compare a memo's tag with the expected one in constant time
  (`subtle`), and `Message`, the note and outgoing keys, the shared secrets, the inner key
  of a handshake's recovery block and the plaintexts a sealer or an opener derives are
  wiped when dropped. The AEAD cipher wipes its copy of a note's key
  (`chacha20poly1305`'s `zeroize`); `NotePlaintext`'s `Debug` shows none of its fields;
  `Message` no longer compares keys with `==`, which is not constant time.
- `@orbinum/crypto`: `openHandshake` and `openOutgoing` return nothing for a note that does
  not commit to the leaf's commitment under the owner it was sealed to: a sender who knows
  the note key cannot hand the recipient a note other than the one the leaf holds.
  `openTagged` and the `orbinum-memo` openers state that their caller recomputes the
  commitment, which needs the recipient's owner.
- `@orbinum/crypto`: hex bytes are decoded in place, and a refusal names the field and the
  lengths (`sk: expected 48 bytes, got 1`, `sk: not hex`) instead of echoing a character of
  the input, so a malformed secret reaches no log. The handshake seal, the outgoing opener
  and `outgoingTag` wipe the encapsulation seed and the outgoing secret.
- Release: the npm job runs in the `npm-release` environment, which only a `v*` tag can
  deploy to, reads no npm token, so only the trusted publisher publishes, and publishes the
  package CI built after checking it byte for byte against the release's assets. It runs a
  pinned npm (11.21.3); the GitHub release job keeps no credentials in its checkout. The
  documented attestation check pins the signer workflow and the tag.
- CI builds the npm package without a cache and with a pinned `wasm-bindgen-cli`, and
  every build, test and fuzz run uses `--locked`. The `no_std` check builds
  `orbinum-keys` too, which the node's runtime links.

## [0.3.1] - 2026-12-23

### Fixed

- `@orbinum/crypto`: every function shares one Poseidon1 hasher, built on first use. Each
  call built its own, and computing the permutation's optimized constants cost more than the
  hashes it made: opening a wallet's state, which checks each note's owner, commitment and
  nullifier, spent half its time there.

## [0.3.0] - 2026-12-16

### Added

- `orbinum-keys`: `ROTATE_KEY_CONTEXT` (`orbinum/v1/rotate-key`), the bound key's
  consent to its replacement: `genesis_hash ‖ account ‖ nonce ‖ new_public_key`, the nonce
  of the extrinsic that rotates as a little-endian u32. The node's `account-keys` pallet
  requires it to replace a bound key.
- `@orbinum/crypto`: `signRotateKey(root, account, genesisHash, target, nonce,
  newPublicKey, randomness)`.
- `vectors/account.json`: a `rotate-key` signature per case.

### Changed

- **Breaking** `orbinum-air` transfer: a dummy input (value 0) publishes its own nullifier
  `C(C(tag(NF), CM), SK)` instead of zero, so a transfer no longer shows how many of its
  inputs are real. The circuit binds every input's nullifier; only a real input's root is
  bound. `TransferPublic::public_values` drops `NoRealInput` and `DummyRoot`
  (`StatementError`) and refuses any two equal nullifiers. The pallet must require every
  root to be known and spend every nullifier. `TransferWitness::statement` still refuses a
  transfer with no real input (`WitnessError::NoRealInput`). A wallet draws a dummy's key
  and blinding at random. The transfer proofs change (`pinned_proofs`), the statements do
  not. The AIRs keep their v1 names: no chain had verified a v1 transfer, so the node stays
  at statement version 1.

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

[Unreleased]: https://github.com/orbinum/crypto/compare/v0.3.1...HEAD
[0.3.1]: https://github.com/orbinum/crypto/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/orbinum/crypto/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/orbinum/crypto/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/orbinum/crypto/releases/tag/v0.1.0
