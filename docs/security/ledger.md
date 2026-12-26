# Ledger soundness

What a verified proof, together with the shielded pool's own checks, guarantees about
the pool's ledger. [SOUNDNESS.md](../../SOUNDNESS.md) grades the proofs; this document
argues the step from "every accepted proof's statement is true" to the four properties
below. The pool's checks live in the node repository (`frame/shielded-pool`); paths
below are relative to it.

The argument is written reasoning, not machine-checked.

## Model

**Notes.** `owner = C(tag(OWNER), sk)`, `hidden = C(owner, blinding)` and
`cm = C(hdr(value, asset), hidden)` ([primitives](../protocol/primitives.md)). A note is
a leaf of the pool's forest: trees of depth 20, filled one after another.

**Pool state.**
- the forest's leaves;
- for each tree, the roots it accepts: the current root of the active tree, past roots
  for a retention window, and the final root of every sealed tree, kept forever;
- the nullifier set, which only grows;
- the ledger: per asset, the value the pool holds for notes and unclaimed fees.

**Operations.**
- `shield` takes a public amount into the pool and adds one leaf.
- A transfer spends N inputs and adds N outputs (N = 2, 4 or 8).
- An unshield spends one note, pays an amount out and may add a change leaf.
- A bound spend is an unshield whose recipient the chain derives from an action, such as
  a private call.
- Fees leave through the fee sink or wait as an author's pending fees.

**Adversary.** Anyone can submit any spend with any proof bytes and any public values.
The adversary does not know the spending keys of other users' notes.

## Properties

| # | Property |
|---|---|
| C1 | **Supply.** For each asset, the value of the notes still spendable, plus the fees still pending, equals the value that entered the pool minus the value that left it. |
| C2 | **Authority.** A note is spent only by whoever holds its spending key. |
| C3 | **One spend.** No leaf is spent twice. |
| C4 | **Binding.** A spend pays exactly the recipient, amount, fee, asset and change in its statement, on this chain, within its window. |

Each property holds if every link listed under it holds. The links are the proof's
invariants (I in the [threat model](threat-model.md)), the assumptions (A in
SOUNDNESS.md) and the pool's checks (P, below).

## The pool's checks

| # | Check | Where (node) |
|---|---|---|
| P1 | `shield` computes `cm` itself from the amount it moved into the pool account and the given `hidden`, which must be canonical and non-zero. No proof is involved. | `engine/operations/deposit/shield.rs`, `shield_request.rs` |
| P2 | Each input's `(root, tree)` must be a root that tree accepts. A root is never accepted for another tree. | `engine/merkle/storage/known_roots.rs` |
| P3 | Each nullifier must be canonical, non-zero, absent from the set and unique within the extrinsic. All of them are inserted before the dispatch ends. | `operations/spend/*/validate.rs`, `engine/state/ledger/nullifiers.rs` |
| P4 | The statement is built from the extrinsic's fields. The chain derives the recipient of a bound spend, and the chain id is the genesis hash. | `operations/spend/*/*_request.rs`, `zk-verifier` `chain_id.rs` |
| P5 | An exit needs `amount ≠ 0`, a native asset, and notes backing `amount + fee`: the ledger less the fees pending (`note_backed`). A transfer needs them to back its fee. The fee must cover the spend's price. | `operations/spend/unshield/validate.rs`, `operations/spend/transfer/validate.rs`, `assets/rules.rs`, `state/ledger/pending_fees.rs` |
| P6 | The ledger moves with every operation: up on a shield, down on an exit, down by the absorbed fee. Native solvency (`ledger + ED ≤ pool balance`) is checked after each fee settlement. | `engine/state/ledger/*.rs`, `operations/fees/settle_fee.rs` |
| P7 | A spend names an anchor block and a deadline. The anchor must be a recent block of this chain, and the spend expires within `MaxSpendLifetime`. | `operations/spend/common/window_check.rs` |
| P8 | A failed check after verification undoes the whole dispatch, nullifiers and leaves included. | FRAME's storage layer per dispatch |
| P9 | A pool reset clears every accepted root before it clears the nullifier set, and refuses spends while it runs. | `engine/state/migrations`, `engine/state/lifecycle/reset.rs` |

## C1 Supply

By induction over accepted operations. The invariant: every leaf holds a note whose
value, at its asset, entered the pool through a shield or the output of an accepted
spend. The total of unspent leaves, plus pending fees, equals what entered minus what
left.

- **Shield.** The leaf's `cm` commits to the amount the pool received (P1). Binding (A1)
  means no other value or asset opens it.
- **Transfer.** The proof shows `Σ inputs = Σ outputs + fee` over the integers (I7, I8).
  Each real input opens a leaf under an accepted root of its tree (I11, P2), so its value
  entered earlier. A dummy input carries zero value (I10's `NZ`). Each output commits to
  the value the conservation equation gives it (I9).
- **Unshield and bound spend.** The proof shows `note = amount + fee + change` (I7). The
  pool pays `amount` out, takes the fee and adds the change leaf (P5, P6).
- **No leaf counts twice**, by C3.

The induction rests on binding: an adversary who opens a leaf to a value it never held
has found a Poseidon collision (A1). The ledger never decides supply; it only stops an
exit the notes do not back, so the fees pending stay payable even if a proof were false
(P5, P6).

**Issued assets.** A pallet-backed asset (a private-staking share) enters through its
issuing pallet without currency behind it. C1 holds for it only as far as that pallet
issues correctly.

## C2 Authority

A spend proves knowledge of `sk` with `owner = C(tag(OWNER), sk)` under the leaf's
`hidden` (I10, the owner opening). Without `sk`, forging that proof needs a Poseidon
preimage (A1) or a false proof (L1–L6 in SOUNDNESS.md). A call spend also proves that
its call digest comes from the same `sk` (I12), so no one else can spend into the
call's account or out of it.

## C3 One spend

The nullifier is `C(C([NULLIFIER, pos, tree, 0…], cm), nk)` with `nk = C(tag(NULLIFIER_KEY), sk)` (I10):
- one value per leaf, since `pos` and `tree` locate the leaf;
- the same nullifier however often it is computed, since it is fixed by the leaf and `sk`.

Duplicate commitments at two positions are two notes, each funded separately (P1, C1),
with two nullifiers. The set refuses a nullifier it already holds, or one repeated within
an extrinsic (P3). Encodings are canonical, so no second byte string names the same
nullifier (W7). A rolled-back dispatch inserts nothing (P8). A reset never leaves a root
spendable against an empty set (P9).

## C4 Binding

Every public value is bound through the Fiat–Shamir transcript (I13): the recipient, the
amount, the fee, the asset, the change commitment, the memo hash and the call digest.
Fiat–Shamir is modelled as a random oracle (A3). The transcript also absorbs the chain
id, so a proof made for another chain does not verify here.

The pool builds the statement from the fields it then executes (P4). For a bound spend it
derives the recipient from the action itself. The memo hash covers:
- the window (P7), so a spend cannot outlive its deadline or move to a fork that lacks its
  anchor;
- for a bound spend, the action, so its gas, steps and deadline cannot change after
  proving.

## Composition

An adversary breaks one of C1–C4 only by doing one of three things:
- forging a proof of a false statement, with probability at most about 2^-132 per
  attempt (SOUNDNESS.md, the headline claim);
- breaking A1 (a Poseidon collision or preimage);
- breaking A3 (Fiat–Shamir as a random oracle).

The pool's checks P1–P9 add no assumption. They are deterministic and run on every node.

## Limits

- **A spend with zero fee skips the solvency check.** The fee settlement returns early
  when `fee = 0`, so no solvency check follows. That is reachable only when a spend's
  price is zero. Supply still holds (C1), but the safety check does not run.
- **No on-chain check that the ledger equals the notes.** Only the proofs and the
  induction above give C1. The chain checks solvency and the exits.
- **Issued assets** rest on their issuing pallet (C1).
- **Written, not machine-checked.** No model checker or proof assistant has verified this
  argument against the pallet's code.
