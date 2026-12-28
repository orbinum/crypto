# Proofs

Crate: `orbinum-air` (`no_std` + `alloc`). It holds:
- Orbinum's AIRs, written for Plonky3's uni-STARK;
- the pinned parameters every proof uses;
- the two entry points both sides share: the wallet calls `prove`, the runtime calls
  `verify`.

With a STARK, the AIR and its parameters are the verification key. Prover and verifier
must build from the same code at the same exact version, so every Plonky3 crate is pinned
with `=0.8.0` (see [dependencies](../dependencies/pinned-dependencies.md)).

## Statements

| AIR id | Statement | Public values |
|---|---|---|
| `orbinum/unshield/v2` | Spend one note: pay `amount` to a public recipient, pay `fee`, keep the rest as change | root, nullifier, amount, fee, asset, change commitment, recipient, memo hash, tree |
| `orbinum/unshield-call/v2` | The same spend into a keyless call account | the above, plus the call digest |
| `orbinum/transfer/v2-n2`, `-n4`, `-n8` | N input notes become N output notes and a fee | N roots, N nullifiers, N commitments, asset, fee, memo hash, N trees |

`shield` has no proof. The pool computes the commitment from the hidden owner it is given
(see [primitives](primitives.md)).

### Unshield

- The AIR proves, from the same `sk`:
  - ownership of the note;
  - its membership under `root`;
  - its nullifier, `C(C([NF, pos, tree, 0…], cm), nk)` with `nk = C(tag(NK), sk)`, `pos` the
    leaf index its path spells and `tree` the public tree index;
  - the change commitment.
- Conservation `note = amount + fee + change` is checked limb by limb, with carries bounded
  to {0, 1, 2}. Without that bound it would only hold modulo p.
- A whole-note exit has no change. Its change commitment is zero in the AIR and `None` in
  the statement, and `Some(0)` is refused.
- `recipient` and `memo_hash` are public values the AIR never reads. The Fiat–Shamir
  transcript absorbs every public value before any challenge, so they are bound anyway.
- The call variant also derives `view = C(tag(VIEW), sk)` and publishes
  `call = C(view, [CALL, index, 0…])`. Only the note's owner can spend into, or out of,
  that call account.

### Transfer

- Each shape (`Shape`: 2, 4 or 8) is its own AIR. A wallet pads a smaller payment to the
  smallest shape that fits, using value-0 notes. A transaction reveals its shape, not how
  many of its notes are real.
- Real inputs: each is proven against its own root and reveals its nullifier.
- Dummy inputs (value 0): a dummy proves no membership, but reveals its nullifier
  `C(C([NF, POS, TREE, 0…], CM), NK)`, `NK` derived from its `SK`, `POS` from its path's
  bits and `TREE` its public tree index, as a real input does. A wallet draws the dummy's
  key and blinding at random and repeats a real input's root and tree, so nothing public
  tells a dummy from a real input. A dummy cannot take another note's nullifier without that note's key.
- Conservation: `Σ in = Σ out + fee` holds exactly over `u128`. Accumulated limbs and signed
  carries never wrap around p.
- `TransferPublic::public_values` refuses, before any proof is read, what the circuit leaves
  to the statement:
  - lists of different lengths, or a shape other than 2, 4 or 8;
  - a non-canonical asset;
  - two equal nullifiers;
  - a tree index that is not a canonical field element.
- The pallet still checks that every root is known as the root of the tree its input
  names (the circuit leaves a dummy's free) and
  that no nullifier is spent, and it charges a fee. A transfer of dummies alone balances
  only with zero outputs and a zero fee, so it creates nothing and the pallet refuses it.

## Trace design

Both AIRs embed the width-24 Poseidon1 permutation, one permutation every two rows
(`common::permutation`). A trace keeps only the digest's 12 lanes of its output: no
constraint reads the other 12, so they are neither columns nor constraints. The order of the hash calls is fixed, so periodic selector columns
give each permutation its role. Those columns are public and never committed. The module
docs of `unshield` and `transfer` list the schedule row by row.

Each AIR declares its constraint degree (`max_constraint_degree`), and a test checks the
declaration against Plonky3's symbolic walk. With our
[p3-air patch](../../patches/p3-air/ORBINUM.md) the declaration replaces the walk, which
cuts verification from ~60 ms to ~2–3 ms.

## STARK configuration

| Part | Choice |
|---|---|
| Field | KoalaBear. FRI challenges are in its degree-5 extension (`X^5 + X^2 − 1`). |
| Commitments | Merkle trees over SHA3-384 (192 bits of collision resistance, ~128 against a quantum collision search) |
| Transcript | Fiat–Shamir over SHA3-256, seeded with a domain label, the AIR id, every FRI setting and size, and the chain's id, its genesis hash (`transcript`): a proof verifies only for the AIR, the settings and the chain it was made for |
| Zero knowledge | `HidingFriPcs` with salted leaves (5 elements), its seeds hedged: SHAKE256 of the AIR, the chain, the public values, the trace and the caller's entropy (`prover_seeds`) |
| Encoding | `common::proof::wire`: serde's model with fixed-width little-endian integers (a field element in 4 bytes, a digest in 48) and minimal LEB128 lengths; one encoding per proof, no trailing bytes |
| Parameters (`PARAMS`) | `log_blowup` 5, 52 queries, folding arity up to 4, final polynomial length 16. Grinding: batch 16, commit 8, query 16, out-of-domain 16 bits. |

- `PARAMS` gives at least 132 proven bits (`MIN_PROVEN_BITS`) for every statement: 135
  for the unshield, the call and the 2 → 2 transfer, 134 for the 4 → 4 and 8 → 8, under
  the DKT26 bound; 128 to 131 under BCHKS25 (see SOUNDNESS.md).
- `config::security` computes the proven and conjectured soundness of any AIR under any
  settings, and tests require at least `MIN_PROVEN_BITS`.
- These bits are classical. Against a quantum adversary, Fiat–Shamir soundness in the
  quantum random-oracle model falls as about T²·ε for T hash queries: at ε = 2^-132, a
  forgery needs about 2^66 quantum queries, not 2^132.
- Each query opens a whole folding coset (up to 4 points) of the batch mask, which has
  `2·N` degrees of freedom at `N = rows_for_zk(52) = 128` rows; with its out-of-domain
  evaluations (2 points × 5 coordinates), 218 openings out of 256. `zk_budget_holds`
  asserts this conservative count at compile time, so a folding arity of 8 needs fewer
  queries or a taller trace.
- Changing any field of `PARAMS` changes every proof.

## Entry points

| Function | Caller | Notes |
|---|---|---|
| `unshield::prove`, `transfer::prove` | wallet | They take the witness, the chain's id (`CHAIN_ID_BYTES`, its genesis hash) and `PROVER_ENTROPY_BYTES` (64) of randomness, which the caller draws from a CSPRNG. A chain id of zeros is refused (`ProveError::Chain`), as is entropy of zeros (`ProveError::Entropy`). They return the statement and the proof bytes. |
| `unshield::verify`, `transfer::verify` | runtime | They check a statement and a proof on a chain's id, building the AIR they need. A chain id of zeros is refused (`VerifyError::Chain`). |
| `unshield::Verifier`, `transfer::Verifier` | runtime, many proofs | They build the AIRs once. |

Every refusal is a typed error (`ProveError`, `VerifyError` and the statement and witness
errors). Malformed proof bytes are refused without panicking; the e2e test
`malformed_proofs` checks every kind of change to a proof's shape.

## Cost

Measured on 2026-12-26: native release build, AMD Ryzen 5 4600H, WSL2. Each figure is the
median of 5 runs, made with `cargo run --release -p orbinum-air --example
measure_transfer`.

| Shape | Rows × columns | Prove | Verify (`Verifier`) | Proof |
|---|---|---|---|---|
| 2 → 2 | 128 × 227 | 228 ms | 2.1 ms | 162 KB |
| 4 → 4 | 256 × 231 | 321 ms | 2.4 ms | 188 KB |
| 8 → 8 | 512 × 235 | 592 ms | 2.8 ms | 205 KB |

`examples/measure.rs` measures the unshield (239 ms to prove, 164 KB) and the call spend
(220 ms, 160 KB). Verifying with `verify`, which builds the AIR each time, takes 5.6–8.8 ms.

## Test helpers

The `samples` feature provides deterministic honest witnesses for the node's tests. Every
secret in it is public, so production builds never enable it.
