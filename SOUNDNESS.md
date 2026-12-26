# Soundness

What orbinum/crypto claims, what each claim rests on, and how strong that support is. The
[threat model](docs/security/threat-model.md) names every invariant and the function that
enforces it. This document grades those invariants and the assumptions under them, so a
reviewer knows which ones to check first.

## Terms

| Term | Meaning |
|---|---|
| **proved** | A published theorem, cited with its statement. Not proved again here. |
| **checked** | Enforced when the code compiles or by a static rule: a `const` assertion, a type, an architecture rule. |
| **tested** | A test or fuzz target exercises it, with a control that shows the test can fail. Tests cover cases, not every input. |
| **argued** | Written reasoning in this repository, not machine-checked. |
| **assumed** | A cryptographic hardness assumption. If it fails, the claims above it fail. |
| **trusted** | Code this repository relies on and does not verify: a compiler, a library, a generator. |

## The headline claim

> No one makes the runtime accept a spend it should refuse, with probability above about
> 2^-132 per attempt against a classical attacker, or about T²·2^-132 against a quantum
> attacker making T hash queries.

A spend it should refuse is one that mints value, spends a note without its key, spends a
note twice, or pays someone other than the statement says. The claim holds only if every
link below holds.

| # | Link | Grade |
|---|---|---|
| L1 | Poseidon1 over KoalaBear, width 24, is collision and preimage resistant. Notes bind their contents, a nullifier names one note, and a Merkle path proves membership. | assumed (A1) |
| L2 | SHA3-384 is collision resistant (the STARK's Merkle commitments), and SHA3-256 behaves as a random oracle (the Fiat–Shamir transcript). | assumed (A2, A3) |
| L3 | FRI over KoalaBear's degree-5 extension has round-by-round soundness error at most the bound `config::security` computes, in the Johnson regime. | proved (DKT26), with Plonky3's extension to its batching (trusted, T2) |
| L4 | A round-by-round sound interactive proof, compiled with Fiat–Shamir in the random-oracle model, is a sound non-interactive argument with straight-line extraction. There is no recursion, so no extra assumption about proving inside a proof enters. | proved (BCS16, CCH+19); the quantum bound proved in CMS19 |
| L5 | Each AIR's constraints accept a trace exactly when the statement is true. | tested |
| L6 | Plonky3 0.8's `uni-stark` verifier, with the `p3-air` patch, checks what the IOP specifies. | trusted (T2, T3) |
| L7 | The pallet's checks on top of a valid proof (known root of the named tree, unspent nullifiers, fee) close the gaps the AIR leaves to the statement. | argued in the node repository; listed under [Limitations](#limitations) |

L5 is the weakest link: the AIRs have no formal proof against a written specification. The
evidence for it is the soundness harnesses below.

## Assumptions

| # | Assumption | Where it is used | Margin |
|---|---|---|---|
| A1 | Poseidon1, KoalaBear, width 24, S-box x^3, 4 + 4 full rounds and 40 partial (the specification asks for 23), truncated to 12 elements, is collision, preimage and second-preimage resistant | notes, nullifiers, the pool tree, call digests, everything inside the AIRs | a 12-element digest is about 372 bits: about 186 bits against classical collision search, about 124 against quantum |
| A2 | SHA3-384 is collision resistant | the STARK's Merkle trees (`config::sha3`) | 192 bits classical, about 128 quantum |
| A3 | SHA3-256 is a random oracle | the Fiat–Shamir transcript (`config::stark::transcript`) | the soundness bound, not the hash, is the limit |
| A4 | SHAKE256 is a PRF and a KDF under distinct labels | every derived key (`orbinum-keys::derive`), memo keys and tags (`orbinum-memo::kdf`), the prover's seeds (`prover_seeds`) | 256-bit output |
| A5 | X-Wing (ML-KEM-768 with X25519, draft-connolly-cfrg-xwing-kem-11) is IND-CCA secure if either part is | handshakes to a payee's address | ML-KEM-768 targets NIST category 3 |
| A6 | ChaCha20-Poly1305 is IND-CPA and INT-CTXT for a key used once | memo encryption | one plaintext per key (I20) |
| A7 | ML-DSA-44 is EUF-CMA secure | account signatures | NIST category 2 |
| A8 | The caller's entropy is unpredictable | the 64 bytes `prove` takes, the wallet root | the prover hashes the entropy with the trace and statement, so weak entropy never masks two statements alike (I17) |

## Trusted base

| # | Component | Version | Why it is trusted |
|---|---|---|---|
| T1 | rustc and core/alloc | 1.93.0 (`rust-toolchain.toml`) | it compiles both the prover and the runtime verifier |
| T2 | Plonky3: `p3-uni-stark`, `p3-fri`, `p3-security`, `p3-merkle-tree`, `p3-challenger`, `p3-commit`, `p3-dft`, `p3-field`, `p3-koala-bear`, `p3-poseidon1`, `p3-poseidon1-air` | `=0.8.0`, pinned | the proof system, its soundness calculator (`p3-security`, including its own derivation of the batched-curve bound) and the permutation; unaudited for this use |
| T3 | `patches/p3-air` | Plonky3 0.8.0 p3-air with Orbinum's `ORBINUM PATCH` changes | it trusts each AIR's declared constraint degree instead of walking it; `the_declared_degree_is_the_walked_degree` tests the declaration |
| T4 | RustCrypto and others: `ml-kem` 0.3.7, `ml-dsa` 0.1.3, `x25519-dalek` 3, `chacha20poly1305` 0.11, `sha3` 0.12, `shake` 0.1, `tiny-keccak` 2, `bech32` 0.12 | `Cargo.lock` | the primitives behind A2–A7; `ml-dsa` has no published audit |
| T5 | `scripts/grain.py` | — | it generates the Poseidon1 round constants with the Grain LFSR of the Poseidon paper; the constants are pinned by vectors, not re-derived at build time |
| T6 | `wasm-bindgen` | 0.2.100 | it builds the `@orbinum/crypto` package the wallets run |

## Claims by surface

The invariants (I) and global invariants (G) are the threat model's.

### Proofs (S1, S2)

| Claim | Grade | Evidence |
|---|---|---|
| Every AIR gives at least 132 proven bits at its height: 135 for the unshield, the call and the 2 → 2 transfer, 134 for the 4 → 4 and 8 → 8 (I15) | proved under L3, computed by T2 | `config::security`; tests `production_parameters_reach_132_proven_bits`, `call_parameters_reach_132_proven_bits` |
| Grinding contributes 16 bits each to batching, queries and the out-of-domain point, and 8 to each commit round | checked | `PARAMS` in `config/params/pinned.rs` |
| Against a quantum attacker the same proof costs about 2^66 hash queries; grinding loses half its bits to Grover | proved (CMS19), applied here | [proofs](docs/protocol/proofs.md) |
| Conservation holds over the integers: limbs are 26-bit, carries bounded, no wrap modulo p (I7, I8) | tested | `unshield_soundness.rs`, `transfer_soundness.rs`; the bound below p is a `const` assertion in `transfer/layout.rs` (checked) |
| A nullifier is `C(C([NF, pos, tree, 0…], cm), nk)` with `nk` from the spending key, `pos` the proven leaf, `tree` the public tree (I10) | tested | `nullifier_key_soundness.rs`, `position_soundness.rs` |
| Membership: the path's last output is the public root (I11) | tested | `unshield_soundness.rs`, `transfer_soundness.rs` |
| A call digest is derived from the spending key (I12) | tested | `unshield_call_soundness.rs` |
| Recipient, memo hash and every other public value are bound through the transcript, as is the chain id (I5a, I13) | tested | `unshield.rs`, `transfer.rs`; the `statement_binding` fuzz target |
| Every trace cell of the 2 → 2 transfer is constrained or never read | tested, for that shape only | `every_cell_is_bound_or_unread` |
| Each AIR's declared degree equals its symbolic degree (I14) | tested | `the_declared_degree_is_the_walked_degree` |
| A proof has one encoding; malformed bytes are refused without panicking or allocating past what is left (I1, W2, W7) | tested | `malformed_proofs.rs`, `wire/from_bytes.rs` unit tests; fuzz targets `proof_wire`, `proof_unshield`, `proof_transfer` |
| A statement the checks refuse never reaches the proof (I2, I3, I4) | tested | statement-error unit tests; the `statements` fuzz target |
| Prover and verifier build the same AIR and parameters (G3, I32–I34) | checked, tested | one `config` for both; pinned Plonky3; `pinned_proofs.rs` reproduces the sequential prover's proofs byte for byte |

### Zero knowledge (S3)

| Claim | Grade | Evidence |
|---|---|---|
| A proof reveals nothing about the witness beyond the statement | argued from Plonky3's `HidingFriPcs` (salted leaves, masked codewords) | T2; no formal analysis here |
| The queries open no more points of each mask than it has degrees of freedom | checked | `zk_budget_holds`, a `const` assertion on `PARAMS`; `a_wider_folding_arity_breaks_the_zk_budget` |
| Masks never repeat across statements or witnesses, even with repeated entropy; all-zero entropy is refused (I17) | argued under A4, tested | `prover_seeds`; `hedged_prover.rs` |
| No witness data appears in a statement, proof or error | argued | statement and error types carry no witness field |

### Memos (S4)

| Claim | Grade | Evidence |
|---|---|---|
| Each memo key seals one plaintext, even when a wallet repeats a message index or encapsulation seed (I20) | argued under A4, A6, tested | `note_key` binds the commitment; `repeated_index.rs` |
| A changed memo never opens; openers return `None` for any memo not the caller's, without panicking (I19, I21) | tested | `tampering.rs`; the `memos` fuzz target |
| A handshake is confidential to the payee and its recovery block to the payer | assumed A5, A6, argued | `handshake.rs`, `payment.rs` |
| Labels never collide (I22, I27) | argued, tested | distinct labels in `kdf/labels.rs` and `derive/labels.rs`, each prefixed by its length; vectors pin every output |

### Keys and addresses (S5)

| Claim | Grade | Evidence |
|---|---|---|
| An address decodes only from the text `encode` writes; a bundle only from its bytes (I24, I25, W5) | tested | `address_vectors.rs`, `round_trip.rs`; the `addresses` fuzz target |
| An X-Wing key failing FIPS 203 §7.2 is refused (I24) | tested | `xwing_draft11.rs`; the `keys` fuzz target |
| ML-DSA-44 matches the standard for the interfaces Orbinum uses | tested | `ml_dsa_kat.rs` against NIST ACVP and Wycheproof vectors |
| A spending key is not recoverable from a view key, owner, nullifier key or bundle (W6) | assumed A1, A4 | one-way derivations |

### Runtime primitives (S6) and build (S7)

| Claim | Grade | Evidence |
|---|---|---|
| A digest decodes only from canonical words, and encodes back to its bytes (I28, G2) | tested | `refusals.rs`; the `digests` fuzz target |
| Domain tags separate every hash input that does not fill a block (I31) | argued, tested | `tags.rs`; `vectors.rs` pins outputs |
| The runtime crates are `no_std` and forbid `unsafe` (G1) | checked | `#![forbid(unsafe_code)]`, `crates/arch`, the `wasm32v1-none` build |

## Evidence that the tests have content

A test that never fails proves nothing. These show the harnesses can fail:
- each `*_soundness.rs` harness runs the honest witness or trace through the same check and
  needs it to pass, and the splicing attacks (`nullifier_key_soundness.rs`,
  `position_soundness.rs`) also run the splice with the honest value as a control, so a
  refusal comes from the constraint under test and not from a broken trace;
- `every_cell_is_bound_or_unread` adds 1 to every cell of an honest 2 → 2 trace and needs
  each change to be refused or to change nothing read;
- `pinned_proofs.rs` fails on any change to the AIRs, the parameters or the encoding;
- the fuzz targets that assert a property (only the honest proof verifies, one encoding per
  value, only what was sealed opens) start from honest fixtures that pass it.

## Limitations

- **No formal proof of the AIRs.** L5 rests on targeted attacks and one cell-perturbation
  test. Nothing shows that deleting any single constraint lets an attack through, and no
  constraint is checked against a written specification by a solver or a proof assistant.
- **Cell perturbation covers one shape.** `every_cell_is_bound_or_unread` runs on the 2 → 2
  transfer only, not on the unshield, the call, or the 4 → 4 and 8 → 8 transfers.
- **The soundness figure comes from one calculator.** The bits are those `p3-security`
  computes, including its own extension of DKT26 to batched curves. No independent
  recalculation exists.
- **The figure rests on DKT26.** Under the earlier Johnson-regime bound (BCIKS20) the same
  parameters give about 105–114 bits in the commit and batching rounds.
- **The quantum level is about 2^66 queries**, not 128 bits. Mainnet may want a higher
  target; it costs about twice the queries.
- **No ledger-level argument.** That a valid proof plus the pallet's checks gives supply
  integrity and spend authority is argued only informally, across this repository and the
  node's.
- **Zero knowledge is not analysed here**; it rests on Plonky3's construction and the budget
  check.
- **No constant-time analysis.** Memo trial decryption, X-Wing decapsulation and the prover
  are not checked for timing leaks.
- **No mutation testing, sanitizers or Miri.** The crates forbid `unsafe`; their
  dependencies (Plonky3's SIMD code among them) do not.
- **No external audit.**

## References

- BCIKS20: Ben-Sasson, Carmon, Ishai, Kopparty, Saraf. *Proximity Gaps for Reed–Solomon
  Codes.* ePrint 2020/654.
- BCS16: Ben-Sasson, Chiesa, Spooner. *Interactive Oracle Proofs.* TCC 2016-B.
- CCH+19: Canetti, Chen, Holmgren, Lombardi, Rothblum, Rothblum, Wichs. *Fiat–Shamir: From
  Practice to Theory.* STOC 2019 (round-by-round soundness).
- CMS19: Chiesa, Manohar, Spooner. *Succinct Arguments in the Quantum Random Oracle Model.*
  TCC 2019.
- DKT26: Dao, Kominers, Thaler. ePrint 2026/2056, Theorem 5.12 (Johnson-regime proximity
  gaps).
- FIPS 203 (ML-KEM), FIPS 204 (ML-DSA); draft-connolly-cfrg-xwing-kem-11 (X-Wing).
- Grassi, Khovratovich, Rechberger, Roy, Schofnegger. *Poseidon: A New Hash Function for
  Zero-Knowledge Proof Systems.* USENIX Security 2021.
