# Threat model: orbinum/crypto
<!-- threat-model-format: 1 -->

## System
orbinum/crypto is the post-quantum cryptography of Orbinum's shielded pool, a privacy pool on a Substrate chain. It ships as
libraries: `orbinum-primitives` (Poseidon1 over KoalaBear, notes, nullifiers, depth-20 tree, call accounts),
`orbinum-keys` (X-Wing, derivation from the wallet root, `orbpq1` addresses and bundles), `orbinum-memo` (memos and their
byte layout), `orbinum-air` (Plonky3 0.8 STARK AIRs: unshield, unshield-call, transfer 2/4/8; `prove`, `verify`) and
`orbinum-wasm` (npm `@orbinum/crypto`, a JSON/hex wasm-bindgen API). The node's no_std runtime links air (`verify`,
statements), primitives (digest decoding, `commitment_from_hidden`) and memo (`layout`) and runs `verify` on every block
of every node; wallets (extension, mobile WebView, Node) run the prover on user devices, wasm, single-threaded, without the
`parallel` feature. Testnet today, mainnet later (assumed: an external audit precedes mainnet). `patches/p3-air` is
Plonky3's p3-air with Orbinum's `ORBINUM PATCH` changes only. Do not ship: `arch.toml`, `tests/`, `examples/`, `vectors/`,
`scripts/` (except the npm build), `fuzz/` (its own workspace), the `samples` feature of air.

## Principals
- P1 Extrinsic submitter / malicious prover: anyone; submits unsigned extrinsics. Controls: proof bytes, every field of
  `UnshieldPublic` / `TransferPublic` (roots, tree indices, nullifiers, commitments, amount, fee, asset, change
  commitment, recipient, memo hash, call digest), memo bytes, the 48-byte digests the runtime decodes (hidden owner on `shield`), and any trace it
  commits to. Trusted for: nothing.
- P2 Indexer or RPC node: serves wallets memos, leaves, roots, Merkle paths and registry bundles. Controls: every byte it
  serves, and which it withholds. Trusted for: nothing (assumed: availability only).
- P3 Payee / payer: the payee chooses the `orbpq1` address, the bundle hex and the payment request; the payer chooses the
  memo bytes and note plaintext it seals. Trusted for: the terms of their own payment, not for keys or proofs.
- P4 Wallet user / application: calls `@orbinum/crypto`. Controls: wallet root bytes, account and handshake/message
  indexes, witnesses (sk, blinding, values, paths), the 64 entropy bytes, channel keys. Trusted for: its own secrets; to
  pass CSPRNG entropy (`crypto.getRandomValues`) and indexes it never reuses (assumed); a proof's masking does not
  rest on that entropy alone (I17). Two devices restored from
  one mnemonic can still repeat a handshake index before either sees the other's: that reuses no key (I20), it only
  links the two handshakes through their equal outgoing tag.
- P5 Node operator / release: builds the runtime from this code with the same pinned Plonky3 and `p3-air` patch, and
  activates AIR ids. Trusted for: the build and the activation.

## Assets
- A1 Pool funds: a false proof mints value or spends notes the attacker does not own.
- A2 Chain liveness: a panic or unbounded work in `verify` or a decoder on P1's bytes stops block production.
- A3 Spend authority: the wallet root and spending keys `sk`; whoever holds them spends the notes.
- A4 Witness privacy: which note, value, owner, blinding and leaf a proof uses; links between handshakes and channels.
- A5 Memo confidentiality and integrity: note plaintexts, channel chain keys, the sender's recovery block.
- A6 Payment integrity: the X-Wing key and owner a payer encrypts and pays to.
- A7 Call accounts: only the note's owner may spend into, or from, the keyless account its call digest names.

## Wanted
- W1 A proof, trace or statement that passes verification of a false statement in any AIR (unshield, unshield-call,
  transfer n2/n4/n8): value not conserved, a limb at or above 2^26 (top limb 2^24), a carry that balances modulo p, a
  nullifier that is not `C(C([NF, pos, tree, 0…], cm), nk)` with `nk = C(tag(NK), sk)`, `pos` the proven leaf's index and `tree` the public tree index, a dummy that adds value, a note not under the public root, a call digest
  not derived from the spending `sk`, or a public value (recipient, memo hash, fee, asset, change commitment, call digest)
  that can change after proving. Where: S1, S2. Why: mints or steals pool funds (A1, A7).
- W2 Attacker bytes that panic, allocate without bound, or cost more than one fixed-size check in `verify`, `decode`,
  `public_values`, `format_of`, `digest_from_bytes` or `commitment_from_hidden`. Where: S1, S6. Why: halts every node (A2).
- W3 A prover path that leaks the witness: hiding randomness not taken from the caller's entropy, a fixed or reused seed,
  witness data in a statement, proof or error string. Where: S3, S2. Why: deanonymises spenders (A4).
- W4 A memo key used for two plaintexts under the zero nonce, a memo that opens to a note its sender did not seal, a tag
  or ciphertext that links channels, or a recovery block another party can open. Where: S4. Why: A5, A4.
- W5 A bundle accepted for an address it does not hash to, an X-Wing key failing FIPS 203 §7.2 accepted, or two strings
  decoding to one address. Where: S5, S4. Why: the payer pays a key the payee does not hold (A6).
- W6 Two derivations or hash inputs that share an encoding (labels, domain tags, fixed-width parts), a spending key
  recoverable from a view key, owner or bundle. Where: S5, S6. Why: A3.
- W7 Two byte encodings of one digest, nullifier, commitment or public value accepted, or `digest_from_bytes_reduced` on
  untrusted bytes. Where: S6, S1, S3. Why: a nullifier spent twice under two encodings (A1).
- W8 Prover and verifier built from different code: a Plonky3 version, the `p3-air` patch or a feature that changes the
  AIR, the parameters or the proof encoding. Where: S7, S2. Why: honest proofs refused or weaker checks shipped (A1, A2).

## Not wanted
- N1 Defects in `orbinum-arch` (an outside tool that only checks the layout), in `tests/`, `examples/`, `fuzz/` and benchmarks, and in `crates/air/src/samples/**` (feature
  `samples`, honest witnesses for tests; assumed off in the runtime build). Reason: does not ship. Source: owners;
  `crates/air/src/lib.rs` header.

## Validation
- V1 Soundness: name the statement and the witness or trace modification, and show it passes `p3_air::check_all_constraints`
  (as `crates/air/tests/support/e2e/*/check.rs` builds it) with the statement's `public_values`, or show proof bytes
  that `unshield::verify` / `transfer::verify` accepts. A trace the statement checks already refuse is not a finding.
- V2 Availability: give the attacker bytes, the size and checks they pass (`MAX_PROOF_BYTES`, `decode`, `format_of`), and
  the panic, allocation or time they cause inside the runtime path (no_std, `wasm32v1-none`).
- V3 Privacy and memos: show the two plaintexts under one key and nonce, the opened note, or the witness bit recovered
  from proof bytes or API output, starting from inputs the named principal controls.
- V4 Keys and addresses: show the address, the bundle bytes and the call that accepts them, or the two inputs that share
  an encoding.
- V5 Check with `cargo test --release --workspace --all-features` (debug is too slow for production proofs); the soundness
  harnesses are `crates/air/tests/e2e/*_soundness.rs`; `scripts/check.sh` adds the no_std builds and the pinned proofs
  (`cargo test --release -p orbinum-air --features samples --test e2e pinned_proofs`).

## Surfaces
### S1 Runtime verifier intake
- paths: `crates/air/src/lib.rs`, `crates/air/src/*/mod.rs`, `crates/air/src/unshield/verif*.rs`,
  `crates/air/src/unshield/unshield_public.rs`, `crates/air/src/unshield/statement_error.rs`,
  `crates/air/src/transfer/verif*.rs`, `crates/air/src/transfer/transfer_public.rs`,
  `crates/air/src/transfer/statement_error.rs`, `crates/air/src/common/proof/*.rs`, `crates/air/src/common/proof/wire/*.rs`,
  `crates/air/src/common/bytes.rs`
- reached by: P1
- input: proof bytes and the statement the pallet builds from the extrinsic.
- invariants:
  - I1 Proof bytes over `MAX_PROOF_BYTES` (256 KiB) are refused before parsing; the proof's encoding (`wire`) has one
    form per value: a bool, an option tag, a length or a string in any other form is refused, as are a length past the
    bytes left (before anything is reserved for it) and trailing bytes; `degree_bits` must equal `log2(rows) + 1` of
    the statement's AIR. Enforced: `crates/air/src/common/proof/decode.rs` `decode`,
    `crates/air/src/common/proof/wire/from_bytes.rs` `from_bytes`; tested in
    `crates/air/tests/unit/common/proof/wire/from_bytes.rs` and `crates/air/tests/e2e/malformed_proofs.rs`.
  - I2 An unshield statement refuses an asset or a tree index at or above p (`TreeOutOfRange`) and `Some` all-zero
    change commitment; public values come
    from the statement only. Enforced: `crates/air/src/unshield/unshield_public.rs` `UnshieldPublic::public_values`.
  - I3 A transfer statement refuses a shape other than 2/4/8 or lists of unequal length, an asset or a tree index at
    or above p (`TreeOutOfRange`), two equal nullifiers. Enforced:
    `crates/air/src/transfer/transfer_public.rs` `TransferPublic::shape`, `TransferPublic::public_values`.
  - I4 The statement picks the AIR: `call` present selects the call AIR; a transfer is checked against the AIR of its
    shape and that AIR's height (`WrongShape`). Enforced: `crates/air/src/unshield/verifier.rs` `Verifier::verify`;
    `crates/air/src/transfer/verify_with.rs` `verify_with`.
  - I5 The verifier uses the pinned `PARAMS` and zero entropy, and maps every Plonky3 error to `Invalid`. Enforced:
    `crates/air/src/unshield/verifier.rs` `Verifier::verify`, `crates/air/src/transfer/verify_with.rs` `verify_with`.
  - I5a The Fiat–Shamir transcript starts from a domain label, the AIR's id, every FRI setting and size of the
    configuration, and the chain's id (its genesis hash), which the verifier takes from its caller: a proof verifies
    only under the AIR, the settings and the chain it was made for, never on another network or a chain with another
    genesis. The prover's seeds hash the chain's id too. Enforced: `crates/air/src/config/stark/transcript.rs`
    `transcript`, `crates/air/src/config/stark/config.rs` `config` (through `prover_config` and `verifier_config`),
    `crates/air/src/config/stark/prover_seeds.rs`
    `prover_seeds`; tested in `crates/air/tests/unit/config/stark/config.rs` and the production e2e tests.
- sinks: `wire::from_bytes`, `p3_uni_stark::verify`; the pallet's acceptance of nullifiers, commitments and
  payouts.

### S2 AIR constraints and STARK parameters
- paths: `crates/air/src/unshield/air.rs`, `crates/air/src/unshield/kind.rs`, `crates/air/src/unshield/layout.rs`,
  `crates/air/src/transfer/air.rs`, `crates/air/src/transfer/layout.rs`, `crates/air/src/transfer/shape.rs`,
  `crates/air/src/transfer/selectors.rs`, `crates/air/src/*/row_*.rs`, `crates/air/src/common/constraints/*.rs`,
  `crates/air/src/common/permutation/*.rs`, `crates/air/src/common/window.rs`, `crates/air/src/config/**`,
  `patches/p3-air/src/**`
- reached by: P1 (any trace it commits to)
- input: the committed trace and the public values.
- invariants:
  - I6 Every even/odd row pair is a Poseidon1 permutation. Enforced: `crates/air/src/common/permutation/air.rs`
    `P2Air::eval`.
  - I7 Conservation holds limb by limb: unshield `AMOUNT + FEE + CHANGE + carry_in = NOTE + carry·2^26` with carries in
    {0, 1, 2}; transfer on the final row with signed carries from boolean bits minus `carry_offset`, the integer bound
    below p asserted at compile time. Enforced: `crates/air/src/unshield/air.rs` `UnshieldAir::eval`;
    `crates/air/src/transfer/air.rs` `TransferAir::eval`; `crates/air/src/transfer/layout.rs` const assertion.
  - I8 Every note and change limb is rebuilt from 26 boolean bits, bits 24 and 25 clear on a top limb. Enforced:
    `crates/air/src/common/constraints/range.rs` `range`.
  - I9 A note header is exactly `[NOTE, limbs, public asset, 0…]`. Enforced:
    `crates/air/src/common/constraints/note_header.rs` `note_header`.
  - I10 The nullifier key is `NK = C(tag(NK), SK)` and the nullifier `C(C([NF, POS, TREE, 0…], CM), NK)`, with the `SK` whose
    owner opens the note, `POS = Σ BIT_l·2^l` the index its Merkle path spells and `TREE` the
    input's public tree index; in a transfer `NZ = 1` iff the input's
    limbs are non-zero, every input's nullifier equals the public one, a real input's root equals the public one.
    The AIR does not tie `TREE` to the root: that each public root is a root of the tree its statement names is
    the pallet's check (assumed: the node accepts a root only for its own tree). Enforced: `crates/air/src/common/constraints/tagged_input.rs` `tagged_input`, `nullifier_input.rs`
    `nullifier_input`, `position.rs` `position`, `right_half_is.rs`
    `right_half_is`, `output_is.rs` `output_is`, `nonzero_flag.rs` `nonzero_flag`; `TransferAir::eval`.
  - I11 Each Merkle level orders `(cur, SIB)` by a boolean BIT and the last output is the public root. Enforced:
    `crates/air/src/common/constraints/merkle_level.rs` `merkle_level`; `UnshieldAir::eval` (`P_ROOT_OUT`).
  - I12 Unshield change: with non-zero change the public change commitment is the computed one, without change it is
    zero. Call kind: `view = C(tag(VIEW), SK)` and the public call digest is `C(view, [CALL, index, 0…])`. Enforced:
    `crates/air/src/unshield/air.rs` `UnshieldAir::eval`.
  - I13 Recipient and memo hash are public values no constraint reads; they are bound through the Fiat–Shamir
    transcript. Enforced: `p3_uni_stark::verify` (upstream); tested in `crates/air/tests/e2e/unshield.rs`,
    `crates/air/tests/e2e/transfer.rs`.
  - I14 Every AIR declares degree 4, equal to the symbolic walk; the patched p3-air trusts the declared degree. Enforced:
    `BaseAir::max_constraint_degree` in both `air.rs`; `patches/p3-air/src/symbolic/builder.rs` (`ORBINUM PATCH`);
    tests `the_declared_degree_is_the_walked_degree`.
  - I15 `PARAMS` give at least `MIN_PROVEN_BITS` (132) proven bits for every AIR at its height, and their queries
    open no more points of the ZK masks than they have degrees of freedom. The bits are classical: in the quantum
    random-oracle model a forgery needs about 2^66 quantum queries (T²·ε). Enforced:
    `crates/air/src/config/params/pinned.rs` `PARAMS` (compile-time `zk_budget_holds`, `zk_budget.rs`),
    `crates/air/src/config/security/soundness.rs` `security`; tests `production_parameters_reach_132_proven_bits`,
    `call_parameters_reach_132_proven_bits`, `a_wider_folding_arity_breaks_the_zk_budget`.
- sinks: acceptance of a false statement by `p3_uni_stark::verify`.

### S3 Prover and the wasm witness API
- paths: `crates/air/src/*/prove*.rs`, `crates/air/src/*/*_witness.rs`, `crates/air/src/*/witness_error.rs`,
  `crates/air/src/*/raw.rs`, `crates/air/src/*/trace.rs`, `crates/air/src/transfer/input_note.rs`,
  `crates/air/src/transfer/output_note.rs`, `crates/air/src/common/blocks/**`, `crates/wasm/src/lib.rs`,
  `crates/wasm/src/bindings/**`, `crates/wasm/src/api/*.rs`, `crates/wasm/src/api/encoding/**`,
  `crates/wasm/src/api/error/**`, `crates/wasm/src/api/transfer/**`, `crates/wasm/src/api/unshield/**`,
  `crates/wasm/src/api/path/**`, `crates/wasm/src/api/notes/**`, `crates/wasm/src/api/call/**`
- reached by: P4, P2 (paths, siblings, leaves, roots), P3 (output owner, values)
- input: witness and statement JSON, hex digests, decimal u128, entropy bytes, proof bytes to verify locally.
- invariants:
  - I16 A witness is refused before proving when sums differ or overflow u128, the asset is at or above p, a path is not
    20 levels, the shape is not 2/4/8 with equal counts, no input is real, or two inputs share a nullifier. Enforced:
    `crates/air/src/transfer/transfer_witness.rs` `TransferWitness::raw`, `TransferWitness::statement`;
    `crates/air/src/unshield/unshield_witness.rs` (`WitnessError`); `crates/wasm/src/api/transfer/shape.rs` `shape`.
  - I17 `prove` takes exactly 64 caller bytes and never masks with them directly: `prover_seeds` hashes them with the
    AIR's name, the chain's id, the public values and the whole trace (the witness, `sk` included) into the two seeds, the first for the
    hiding leaf salts and the second for the FRI masks of `HidingFriPcs`. Repeated or weak entropy therefore never masks
    two different statements or witnesses alike, and a retry of one proof repeats it byte for byte (the sequential
    prover; a `parallel` prover needs fresh entropy for every proof). Entropy of 64 zero bytes is refused
    (`ProveError::Entropy`). Enforced: `crates/wasm/src/api/encoding/entropy.rs` `entropy`;
    `crates/air/src/config/stark/prover_seeds.rs` `prover_seeds`; `crates/air/src/unshield/prove.rs`,
    `crates/air/src/transfer/prove.rs` `prove`; `crates/air/src/config/stark/prover_config.rs` `prover_config`
    (only it takes seeds, as `ProverSeeds`, wiped on drop; `verifier_config` fixes zero seeds and only verifies).
  - I18 Every digest crossing the JS boundary is 48 bytes of hex with canonical words; witness JSON denies unknown fields.
    Enforced: `crates/wasm/src/api/encoding/digest.rs` `digest`; `crates/wasm/src/api/transfer/transfer_witness_json.rs`
    `TransferWitnessJson`.
  - I36 Hex bytes are decoded in place into their fixed-size array, and a refusal names the field and the lengths, never
    a character of the input, so a malformed secret reaches no log. The JavaScript string or `Uint8Array` the caller
    passes stays the caller's: the wipe covers Rust's copies only, best-effort at the boundary. Enforced: `crates/wasm/src/api/encoding/bytes.rs`
    `bytes`.
- sinks: `p3_uni_stark::prove`; proof and statement bytes published on chain.

### S4 Memos: seal and open
- paths: `crates/memo/src/lib.rs`, `crates/memo/src/plaintext.rs`, `crates/memo/src/aead/**`,
  `crates/memo/src/channel/**`, `crates/memo/src/handshake/**`, `crates/memo/src/kdf/**`, `crates/memo/src/tagged/**`,
  `crates/memo/src/account/**`, `crates/wasm/src/api/memo/**`
- reached by: P2 (memo bytes it serves), P3 (memos and notes it seals, the recipient bundle), P4 (root, indexes, channel)
- input: memo bytes from the chain or indexer, channel keys and message indexes, note JSON, address and bundle.
- invariants:
  - I19 Openers check format and length (`format_of`, `tag_of`) before slicing and return `None` for any memo not the
    caller's. Enforced: `crates/memo/src/handshake/open.rs` `open`, `open_outgoing.rs` `open_outgoing`,
    `open_sent_note.rs` `open_sent_note`, `crates/memo/src/tagged/open.rs` `open`, `crates/memo/src/tagged/tag_of.rs`
    `tag_of`.
  - I20 ChaCha20-Poly1305 with the zero nonce under a key derived for one message and bound to the commitment of the
    note it seals (`note_key`), so each key seals one plaintext even when a wallet repeats a message index or an
    encapsulation seed (two devices on one mnemonic, a restore with a payment in flight): two leaves with one commitment
    hold one note, so a repeated key seals the same plaintext. A tagged memo binds its format byte and tag; a handshake's note binds the header (format byte, X-Wing
    ciphertext, outgoing tag), and its recovery block binds the header and the sealed note under a key derived from the
    outgoing secret, the X-Wing ciphertext and the commitment, so the recipient cannot swap the note and a repeated
    handshake index reuses no key. The wasm sealers compute the commitment from the note and its owner, never from the
    caller. Message 0 of a channel is its handshake's: tagged memos start at `FIRST_TAGGED` (1). A sealed part of the
    wrong length is refused. Enforced: `crates/memo/src/aead/open.rs` `open`, `crates/memo/src/handshake/seal.rs`
    `seal`, `crates/memo/src/handshake/outgoing_key.rs` `outgoing_key`, `crates/memo/src/handshake/recovery_aad.rs`
    `recovery_aad`, `crates/memo/src/kdf/note_key.rs` `note_key`, `crates/memo/src/tagged/seal.rs` `seal`,
    `crates/wasm/src/api/memo/seal_tagged.rs` `seal_tagged`, `crates/wasm/src/api/memo/note_cm.rs` `note_cm`.
  - I21 A decrypted note refuses an asset at or above p and a non-canonical blinding. Enforced:
    `crates/memo/src/plaintext.rs` `NotePlaintext::decode`.
  - I22 Every memo key and tag is `SHAKE256(len(label) ‖ label ‖ parts)` with a distinct label. Enforced:
    `crates/memo/src/kdf/shake.rs` `kdf`, `crates/memo/src/kdf/labels.rs`.
  - I23 Tag windows are at most 4096 messages and `from + count` must not overflow. Enforced:
    `crates/wasm/src/api/memo/channel_tags.rs` `channel_tags`.
  - I35 An opener compares a memo's tag with the expected one in constant time (`subtle`), and the note keys, the
    shared secrets and the plaintexts a sealer or an opener derives are wiped when dropped, as a channel's message keys
    are. Enforced: `crates/memo/src/tagged/open.rs` `open`, `crates/memo/src/handshake/open_outgoing.rs`
    `open_outgoing`, `crates/memo/src/channel/message.rs` `Message`, the `Zeroizing` buffers in
    `crates/memo/src/{tagged,handshake}/*.rs`.
- sinks: `ChaCha20Poly1305` encrypt/decrypt, X-Wing `encapsulate`/`decapsulate`, notes the wallet records as its own.

### S5 Keys, addresses and bundles
- paths: `crates/keys/src/**`, `crates/wasm/src/api/keys/**`, `crates/wasm/src/api/memo/seal_handshake.rs`
- reached by: P3 (address, bundle hex), P2 (registry bundles), P4 (root, account and handshake indexes)
- input: `orbpq1` strings, 1265-byte bundles, 32-byte wallet roots.
- invariants:
  - I24 A bundle is exactly `BUNDLE_BYTES`, version 1, a canonical owner, and an ML-KEM-768 key passing FIPS 203 §7.2.
    Enforced: `crates/keys/src/address/bundle.rs` `Bundle::from_bytes`; `crates/keys/src/xwing/public_key.rs`
    `PublicKey1216::from_bytes`.
  - I25 An address decodes as bech32m only, prefix `orbpq`, exactly 33 data bytes, version 1, and only from the one
    text `encode` gives (no padding bits set, no padding character more). Enforced: `crates/keys/src/address/orbpq.rs`
    `Address::decode`.
  - I26 A handshake is sealed only to a bundle that hashes to the given address. Enforced:
    `crates/wasm/src/api/memo/seal_handshake.rs` `seal_handshake` (`Address::matches`).
  - I27 Every derived key is `SHAKE256(len(label) ‖ label ‖ root ‖ fixed-width parts)` under distinct labels; the
    encapsulation seed binds account, counter and the recipient key; the root is exactly 32 bytes and zeroized on drop,
    and the byte seeds it derives (self channel, outgoing secret, encapsulation seed) come back in `Zeroizing`.
    Enforced: `crates/keys/src/derive/wallet_root.rs` `WalletRoot::sub`, `WalletRoot::encapsulation_seed`;
    `crates/keys/src/derive/labels.rs`; `crates/wasm/src/api/keys/root.rs` `root`.
- sinks: `PublicKey1216::encapsulate` to the payee's key; the owner written into output notes.

### S6 Runtime primitives and memo layout
- paths: `crates/primitives/src/**`, `crates/memo/src/layout/**`
- reached by: P1 (digests, hidden owner, value and asset on `shield`, memo bytes), P2 (leaves wallets hash)
- input: 48-byte digests, u128 values, u32 asset ids and call indexes, memo bytes, Merkle paths.
- invariants:
  - I28 `digest_from_bytes` refuses any word at or above p. Enforced: `crates/primitives/src/digest/digest_from_bytes.rs`
    `digest_from_bytes`.
  - I29 A note header refuses an asset at or above p, a call block an index at or above p, a Merkle root a path that is
    not `TREE_DEPTH` levels. Enforced: `crates/primitives/src/note/header.rs` `header`,
    `crates/primitives/src/call/call_block.rs` `call_block`, `crates/primitives/src/merkle/root.rs` `root`.
  - I30 A memo is accepted only as `0x11` with 101 bytes or `0x12` with 1317 bytes. Enforced:
    `crates/memo/src/layout/format_of.rs` `format_of`.
  - I31 Each kind of hash input that does not fill a block starts with its own domain tag (owner, note header,
    nullifier, view key, call, nullifier key); Merkle nodes, the hidden owner and the nullifier's outer layer compress two full
    digests untagged, and the fixed tree depth keeps a node from passing as a leaf. Enforced:
    `crates/primitives/src/tags.rs`, `crates/primitives/src/merkle/root.rs` `root`; outputs pinned by
    `crates/primitives/tests/e2e/vectors.rs` against `vectors/primitives.json`.
- sinks: `commitment_from_hidden` inserted into the pool tree; nullifiers stored as spent.

### S7 Build and pinned dependencies
- paths: `Cargo.toml`, `Cargo.lock`, `crates/*/Cargo.toml`, `rust-toolchain.toml`, `patches/p3-air/Cargo.toml`,
  `patches/p3-air/ORBINUM.md`, `scripts/build-wasm.sh`, `scripts/check.sh`, `crates/wasm/npm/package.json`
- reached by: P5
- input: dependency versions, patches, features, toolchain.
- invariants:
  - I32 Plonky3 crates are pinned with `=0.8.0`, the ones the others depend on included (`p3-keccak`, `p3-maybe-rayon`,
    `p3-mds`, `p3-poseidon2`, `p3-util`), so every workspace that links `orbinum-air` resolves the same Plonky3.
    Enforced: `Cargo.toml` `[workspace.dependencies]`, `crates/air/Cargo.toml` `[dependencies]`.
  - I33 `p3-air` resolves to `patches/p3-air` through `[patch.crates-io]`. Enforced: `Cargo.toml` `[patch.crates-io]`.
  - I34 The npm package builds without the `parallel` feature, and the sequential prover's proofs are pinned. Enforced:
    `scripts/build-wasm.sh`; `crates/air/tests/e2e/pinned_proofs.rs`.
- sinks: the wasm the wallets load; the runtime the nodes execute.

## Global invariants
- G1 The crates the runtime links (`primitives`, `keys`, `memo`, `air`) are `no_std` and `#![forbid(unsafe_code)]`.
  Enforced: each `crates/*/src/lib.rs`; `orbinum-arch`'s `forbid_unsafe` rule over `arch.toml`; `scripts/check.sh` (`wasm32v1-none`).
- G2 One encoding per value: digests as 12 canonical little-endian words, 32-byte recipient and memo hash as 16 limbs of
  16 bits, u128 as five limbs. Enforced: `crates/primitives/src/digest/digest_from_bytes.rs` `digest_from_bytes`,
  `crates/air/src/common/bytes.rs` `bytes_to_limbs16`, `crates/primitives/src/value/limbs.rs` `limbs`.
- G3 Prover and verifier build the same AIR with the same `PARAMS`. Enforced: `crates/air/src/config/stark/config.rs`
  `config`, through `prover_config` and `verifier_config`, called by `prove` and `verify` in `crates/air/src/unshield/` and `crates/air/src/transfer/`.
