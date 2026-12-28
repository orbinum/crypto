# Soundness

What orbinum/crypto claims, what each claim rests on, and how strong that support is. The
[threat model](docs/security/threat-model.md) names every invariant (I, G) and the function
that enforces it. This document grades those invariants and the assumptions under them, so
a reviewer knows what to check first. [Ledger soundness](docs/security/ledger.md) carries
the argument up to the pool's ledger.

## Grades

| Grade | Meaning |
|---|---|
| **proved** | A published theorem, cited with its statement. Not proved again here. |
| **checked** | Enforced for every input when the code compiles, by a static rule or by a solver: a `const` assertion, a type, an architecture rule, the SMT check. |
| **tested** | A test or fuzz target exercises it, and a control shows the test can fail. Tests cover cases, not every input. |
| **argued** | Written reasoning in this repository, not machine-checked. |
| **assumed** | A cryptographic hardness assumption. If it fails, the claims above it fail. |
| **trusted** | Code this repository relies on and does not verify: a compiler, a library, a generator. |

## The headline claim

> No one makes the runtime accept a spend it should refuse, with probability above about
> 2^-132 per attempt against a classical attacker, under the DKT26 bound (L3); about
> 2^-128 under the older BCHKS25 bound.

A spend it should refuse is one that:
- mints value;
- spends a note without its key;
- spends a note twice;
- pays someone other than the statement says.

The figure is round-by-round soundness. An attacker who computes 2^q hashes gains about
2^q times that figure.

The claim holds only if every link below holds:

| # | Link | Grade |
|---|---|---|
| L1 | Poseidon1 is collision and preimage resistant. Notes bind their contents, a nullifier names one note, and a Merkle path proves membership. | assumed (A1) |
| L2 | SHA3-384 is collision resistant, and SHA3-256 behaves as a random oracle. | assumed (A2, A3) |
| L3 | FRI over KoalaBear's degree-5 extension has round-by-round error within the bound in [Proven bits](#proven-bits), in the Johnson regime. | proved (DKT26); Plonky3 composes it (T2), and an independent script recomputes it |
| L4 | Fiat–Shamir turns a round-by-round sound IOP into a sound non-interactive argument with straight-line extraction. No recursion adds an assumption. | proved (BCS16, CCH+19) |
| L5 | Each AIR accepts a trace exactly when the statement is true. | checked with the permutation left free (SMT check, T7); the permutation tested ([Evidence](#evidence)) |
| L6 | Plonky3 0.8's `uni-stark` verifier, with the `p3-air` patch, checks what the IOP specifies. | trusted (T2, T3) |
| L7 | The pool's checks on top of a valid proof close what the AIR leaves to the statement: known roots, unspent nullifiers, fees. | argued ([ledger](docs/security/ledger.md)) |

L5 is the weakest link. The SMT check holds each AIR to a written specification for
every trace, but leaves the permutation free and trusts its encoder and cvc5; no proof
assistant checks it.

## Proven bits

`config::security` gets the bits from `p3-security`. `scripts/soundness.py` recomputes them
without sharing code with it, from the round structure of Block et al. and DKT26's closed
bound, and CI requires the two to agree. Both use the same settings:
- rate 1/32 and 52 queries;
- folding by 4;
- grinding of 16 bits before the batching, out-of-domain and query challenges, and 8 before
  each commit round.

| AIR | Trace | DKT26 (production) | BCHKS25 | BCIKS20 | Binding round |
|---|---|---|---|---|---|
| unshield | 2^8 | 135 | 131 | 117 | batching |
| call | 2^8 | 135 | 131 | 117 | batching |
| transfer 2 → 2 | 2^8 | 135 | 131 | 117 | batching |
| transfer 4 → 4 | 2^9 | 134 | 130 | 115 | batching |
| transfer 8 → 8 | 2^10 | 134 | 128 | 113 | queries, with batching 0.5 bits above |

- **Trace.** The committed height: zero knowledge doubles the witness rows.
- **The bound decides the margin.** DKT26 (a 2026 preprint) gives the production figures.
  Other Johnson-regime bounds give fewer bits:
  - BCHKS25, as Ethereum Foundation's soundcalc computes it, keeps 128 or more;
  - BCIKS20 does not.
- **Unique-decoding regime.** It gives 65 bits for every AIR, so the proven figure relies on
  the list-decoding regime.
- **Against a quantum attacker** the same proof costs about 2^66 hash queries (CMS19, T²·ε).
  Grover halves the bits of grinding.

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
| T2 | Plonky3: `p3-uni-stark`, `p3-fri`, `p3-security`, `p3-merkle-tree`, `p3-challenger`, `p3-commit`, `p3-dft`, `p3-field`, `p3-koala-bear`, `p3-poseidon1`, `p3-poseidon1-air` | `=0.8.0`, pinned | the proof system, its soundness calculator and the permutation; unaudited for this use |
| T3 | `patches/p3-air` | Plonky3 0.8.0 p3-air with Orbinum's `ORBINUM PATCH` changes | it trusts each AIR's declared constraint degree instead of walking it; `the_declared_degree_is_the_walked_degree` tests the declaration |
| T4 | RustCrypto and others: `ml-kem` 0.3.7, `ml-dsa` 0.1.3, `x25519-dalek` 3, `chacha20poly1305` 0.11, `sha3` 0.12, `shake` 0.1, `tiny-keccak` 2, `bech32` 0.12, `subtle` 2, `zeroize` 1 | `Cargo.lock` | the primitives behind A2–A7, constant-time comparison and wiping; `ml-dsa` has no published audit |
| T5 | `scripts/grain.py` | — | it generates the Poseidon1 round constants with the Grain LFSR of the Poseidon paper; vectors pin the constants, and the build does not derive them again |
| T6 | `wasm-bindgen` | 0.2.100 | it builds the `@orbinum/crypto` package the wallets run |
| T7 | cvc5, and the SMT check's encoder (`crates/air/tests/support/e2e/smt`) | 1.5.0, pinned by digest in CI | cvc5 answers each claim; the encoder turns the constraints into its input. Honest traces must satisfy the encoding, and two controls must stay satisfiable |

## Claims by surface

### Proofs (S1, S2)

| Claim | Grade | Evidence |
|---|---|---|
| Every AIR gives at least 132 proven bits at its height (I15) | proved under L3, computed twice | [Proven bits](#proven-bits); `production_parameters_reach_132_proven_bits`, `call_parameters_reach_132_proven_bits`, `the_recalculation_describes_every_air` |
| Grinding adds 16 bits to the batching, query and out-of-domain rounds, and 8 to each commit round | checked | `PARAMS` in `config/params/pinned.rs` |
| Every constraint of every AIR is needed | tested | `constraint_necessity.rs` ([Evidence](#evidence)) |
| Conservation holds over the integers: 26-bit limbs, bounded carries, no wrap modulo p (I7, I8) | checked (SMT); tested | `smt_specs.rs`; `unshield_soundness.rs`, `transfer_soundness.rs`; a `const` assertion in `transfer/layout.rs` |
| A nullifier is `C(C([NF, pos, tree, 0…], cm), nk)`, with `nk` from the spending key, `pos` the proven leaf and `tree` the public tree (I10) | checked (SMT, the hashes' inputs); tested | `smt_specs.rs`; `nullifier_key_soundness.rs`, `position_soundness.rs` |
| Membership: the path's last output is the public root (I11) | checked (SMT, the hashes' inputs); tested | `smt_specs.rs`; `unshield_soundness.rs`, `transfer_soundness.rs` |
| A call digest is derived from the spending key (I12) | checked (SMT, the hashes' inputs); tested | `smt_specs.rs`; `unshield_call_soundness.rs` |
| The transcript binds every public value, the chain id included (I5a, I13) | tested | `unshield.rs`, `transfer.rs`; the `statement_binding` fuzz target |
| Each AIR's declared degree equals its symbolic degree (I14) | tested | `the_declared_degree_is_the_walked_degree` |
| A proof has one encoding (no maps); malformed bytes are refused without a panic, allocating at most a small multiple of the input plus serde's 1 MiB cap per level of nesting (I1, W2, W7) | tested | `malformed_proofs.rs`, `wire/from_bytes.rs` unit tests; fuzz targets `proof_wire`, `proof_unshield`, `proof_transfer` |
| A statement the checks refuse never reaches the proof (I2, I3, I4) | tested | statement-error unit tests; the `statements` fuzz target, which requires `VerifyError::Statement` for every statement `public_values` refuses |
| Prover and verifier build the same AIR and parameters (G3, I32–I34) | checked, tested | `prover_config` and `verifier_config` build one configuration and differ only in the masking seeds, which the verifier never reads; pinned Plonky3; `pinned_proofs.rs` reproduces the sequential prover's proofs byte for byte |

### Zero knowledge (S3)

| Claim | Grade | Evidence |
|---|---|---|
| A proof reveals nothing about the witness beyond the statement | argued from Plonky3's `HidingFriPcs` (salted leaves, masked codewords) | T2 |
| The queries and the out-of-domain points open no more points of each mask than it has degrees of freedom | argued: a conservative count, asserted at compile time | `zk_budget_holds`, a `const` assertion on `PARAMS`; `a_wider_folding_arity_breaks_the_zk_budget` |
| Masks never repeat across statements or witnesses, even with repeated entropy, for the sequential prover the wallets ship; all-zero entropy is refused (I17) | argued under A4, tested | `prover_seeds`; `hedged_prover.rs` |
| No witness data appears in a statement, proof or error | argued | statement and error types carry no witness field |

### Memos (S4)

| Claim | Grade | Evidence |
|---|---|---|
| Each memo key seals one plaintext, even when a wallet repeats a message index or encapsulation seed (I20) | argued under A4, A6, tested | `note_key` binds the commitment; `repeated_index.rs` |
| A changed memo never opens; openers return `None` for any memo not the caller's, without panicking (I19, I21) | tested | `tampering.rs`; the `memos` fuzz target |
| A handshake is confidential to the payee and its recovery block to the payer | assumed A5, A6, argued | `handshake.rs`, `payment.rs` |
| An opener's tag check takes the same time whatever the tag; note keys, shared secrets and plaintexts are wiped (I35, I36) | argued | `subtle::ConstantTimeEq` on tags; `Zeroizing` buffers; the AEAD, KEM and hash crates' own constant-time claims |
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
| The runtime crates are `no_std` and forbid `unsafe` (G1) | checked | `#![forbid(unsafe_code)]`, `orbinum-arch` (`forbid_unsafe`), the `wasm32v1-none` build |

## Evidence

A test that never fails proves nothing. The control column shows how each kind of test
can fail.

| Kind | What it shows | Control |
|---|---|---|
| Soundness harnesses (`crates/air/tests/e2e/*_soundness.rs`) | named attacks on each AIR fail: a wrapped limb, a carry modulo p, a foreign key, a spliced nullifier, a wrong position | the honest witness passes the same check; a splicing attack also runs with the honest value spliced in, so the refusal comes from the constraint under test |
| SMT check (`crates/air/tests/e2e/smt_specs.rs`) | for every trace each AIR accepts, with the permutation left free: conservation over the integers, limb ranges, the nonzero flag and the change, the leaf position, the Merkle ordering, and every hash's inputs and outputs | honest traces satisfy every hypothesis, so the encoding rules out no accepted trace; a leaf at 2^19 and a note of 2^127 stay possible; dropping a top-limb range bit, or the nonzero flag's `z·(1 − NZ) = 0`, makes the range and change claims fail |
| Constraint necessity (`crates/air/tests/e2e/constraint_necessity.rs`) | for each constraint of each AIR, a trace that breaks only it and changes the public values, so deleting it lets a false statement through | each test asserts the whole outcome, so a new constraint that is dead or unneeded fails it |
| Cell perturbation (`every_cell_is_bound_or_unread`) | every cell of an honest 2 → 2 trace is read by some constraint or by none | each change must be refused or change nothing read |
| Pinned proofs (`pinned_proofs.rs`) | the AIRs, parameters and encoding are the ones pinned | any change to them fails it |
| Fuzz targets (`fuzz/`) | decoders and verifiers refuse every malformed input without a panic; only the honest proof verifies, for every transfer shape; only what was sealed opens | each target starts from honest fixtures, whose proofs are checked to verify when they are built |
| AddressSanitizer (`sanitizers.yml`) | every crate's tests, the AIRs' proving and verifying included, run without an out-of-bounds access, a use after free or a leak, in our code or in the `unsafe` code of the dependencies (Plonky3's SIMD arithmetic, RustCrypto, dalek) | none planted: the crates forbid `unsafe`, so the check rests on the sanitizer's own detection, with the standard library rebuilt under it |
| Mutation testing (cargo-mutants) | the tests catch changes to the decoders, statements, parameters and primitives | the mutants the tests miss are listed and each one is explained (see below) |
| Soundness recalculation (`scripts/soundness.py`) | the proven bits, recomputed apart from `p3-security` | CI fails if either figure moves without the other |

Constraint necessity finds one kind of constraint that is not needed one at a time; each
test lists it. No constraint is unread: the permutation keeps only the digest's output
lanes.
- **Register constancy in the unshield and the call (256–271).** These hold NOTE, CHANGE,
  CARRY, INV and NZ constant. They are needed as a group, not one at a time: conservation
  and the nonzero flag run on every row, so with the other registers constant each one is
  fixed.
- **Register constancy in the transfer (256–262).** These hold LIMB, INV and NZ constant.
  The same reason applies.

Mutation testing covers:
- every function of `orbinum-primitives`, `orbinum-memo` and `orbinum-keys`;
- in `orbinum-air`: the proof's wire format, the statements, the parameters, the prover's
  seeds and SHA3.

The AIRs' constraints are left to constraint necessity, which deletes each one.

Of 530 mutants:
- 317 fail a test, or run past their time limit or their memory;
- 200 do not compile;
- 13 change nothing a caller can observe. Each one is listed here, so a new survivor
  stands out:

| Mutant | Why it changes nothing |
|---|---|
| `limbs`: `LIMBS - 1` to `LIMBS + 1` or `LIMBS / 1` | the top limb gets a 26-bit mask, and a u128's top limb has 24 bits |
| `merkle::position` and the wire's `Writer::len`: `\|` to `^` | the operands share no bit |
| `ChainKey::messages`: `<` to `<=`, `+` to `*` | one more ratchet step after the last message; its key is dropped |
| `open_outgoing`: `\|\|` to `&&` | the tag check only exits early; a memo it would refuse fails the length check or the AEAD after it (A6) |
| the wire's `size_hint`, for sequences and maps (6) | a hint only; serde caps what it preallocates |

## Limitations

- **The AIRs are checked, not proved.** The SMT check covers every trace but leaves the
  permutation free and trusts cvc5 and its encoder (T7); the permutation's constraints rest
  on Plonky3's AIR (T2) and the permutation tests. No proof assistant checks any of it.
- **The margin rests on DKT26**, a 2026 preprint. Under BCHKS25 the AIRs keep 128–131 bits;
  under BCIKS20, 113–117 ([Proven bits](#proven-bits)).
- **The quantum level is about 2^66 queries**, not 128 bits. Mainnet may want a higher
  target, which costs about twice the queries.
- **The ledger argument is written, not machine-checked**, and spans this repository and
  the node's ([ledger](docs/security/ledger.md)).
- **Zero knowledge is not analysed here.** It rests on Plonky3's construction and the
  budget check.
- **Constant time is argued, not measured.** Our code compares secret-derived tags with
  `subtle` and wipes what it derives; ML-KEM, X25519, ChaCha20-Poly1305 and Keccak rest on
  their crates' claims. No timing measurement runs. By design, trial decryption shows in its
  time whether a memo was the scanner's, and the chain-key walk its message index. Secret
  field words are reduced with `%` by the KoalaBear modulus, here and in Plonky3, which a
  wasm32 engine may run as a hardware division.
- **Only AddressSanitizer.** The crates forbid `unsafe`; their dependencies do not.
  AddressSanitizer covers memory errors on the paths the tests take; no memory or thread
  sanitizer runs, and Miri is too slow for Poseidon1 and skips the SIMD code.
- **No external audit.**

## References

- BCHKS25: ePrint 2025/2055, Theorem 4.2 (Johnson-regime list size and proximity gaps).
- BCIKS20: Ben-Sasson, Carmon, Ishai, Kopparty, Saraf. *Proximity Gaps for Reed–Solomon
  Codes.* ePrint 2020/654.
- BCS16: Ben-Sasson, Chiesa, Spooner. *Interactive Oracle Proofs.* TCC 2016-B.
- Block, Garreta, Katz, Thaler, Tiwari, Zając. *Fiat–Shamir Security of FRI and Related
  SNARKs.* ePrint 2023/1071; *On the Security of STARKs with FRI.* ePrint 2024/1553.
- CCH+19: Canetti, Chen, Holmgren, Lombardi, Rothblum, Rothblum, Wichs. *Fiat–Shamir: From
  Practice to Theory.* STOC 2019 (round-by-round soundness).
- CMS19: Chiesa, Manohar, Spooner. *Succinct Arguments in the Quantum Random Oracle Model.*
  TCC 2019.
- DKT26: Dao, Kominers, Thaler. *Reed–Solomon Codes Beyond Johnson.* ePrint 2026/2056,
  Theorem 5.12 and Appendix B; formalised in ArkLib (github.com/Verified-zkEVM/ArkLib).
- soundcalc: Ethereum Foundation's soundness calculator (github.com/ethereum/soundcalc).
- FIPS 203 (ML-KEM), FIPS 204 (ML-DSA); draft-connolly-cfrg-xwing-kem-11 (X-Wing).
- Grassi, Khovratovich, Rechberger, Roy, Schofnegger. *Poseidon: A New Hash Function for
  Zero-Knowledge Proof Systems.* USENIX Security 2021.
