# Consumers

Who builds on orbinum/crypto, what they take from it, and what they must keep in step with it.

## The rule: one version on both sides

With a STARK, the AIR and its parameters are the verification key. A proof made by one
version of `orbinum-air` is only accepted by the same version. So:

- Consumers depend on orbinum/crypto at an exact version: the node at a git tag, the
  wallets at the same version of `@orbinum/crypto` on npm.
- Changing an AIR, `PARAMS` or a primitive is a breaking change. The wallet prover and the
  node verifier must ship it together.
- Every workspace that builds `orbinum-air` repeats the `[patch.crates-io]` of
  `p3-air`. Cargo ignores a dependency's `[patch]` sections, so without it the build falls
  back to the upstream p3-air. That build is still correct, but verification is ~20× slower
  (see [the patch](../../patches/p3-air/ORBINUM.md)).

## The node

| Takes | For |
|---|---|
| `orbinum-air` | the statements (`UnshieldPublic`, `TransferPublic`), `verify` and the `Verifier`s, run in the runtime on every block |
| `orbinum-primitives` | digest decoding and `commitment_from_hidden` for shields |
| `orbinum-keys` | `signing`: ML-DSA-44 verification and the account id of a post-quantum account |
| `orbinum-memo` | `layout`: the formats and lengths a stored memo must have |

- The node builds these crates `no_std` for `wasm32v1-none`.
  `scripts/check.sh` builds that same target here, so a change that breaks the runtime
  fails in this repository first.
- The node's own `orbinum-stark-verifier` crate wraps them: it runs `verify_unshield` and
  `verify_transfer` on transaction bytes, natively and in wasm.
- The `samples` feature gives the node's tests honest witnesses.
- The chain id it passes to `verify` is its genesis hash, the same 32 bytes wallets prove
  under. A statement carries each input's tree index, and the node refuses a nullifier it
  has seen, whichever tree it came from.

The node takes the crates and the `p3-air` patch from git at one tag
(`https://github.com/orbinum/crypto`, `tag = "vX.Y.Z"`); the patch must name the same tag as
the crates. For local work against a checkout, a temporary `[patch]` points both at
`../crypto`.

## The wallets

| Consumer | Takes |
|---|---|
| `wallet-sdk` | `@orbinum/crypto` at an exact version: keys, addresses, notes, memos and proofs (see [the package](wasm-package.md)) |
| `orbinum-wallet` (extension and mobile) | the same package, through `wallet-sdk` |
| `@orbinum/ts-sdk` | the memo format and its key derivation, reimplemented in TypeScript and checked against `vectors/memo.json` |

`vectors/` is the contract for every reimplementation (see
[test vectors](../protocol/test-vectors.md)).

What a wallet must pass:
- the chain's genesis hash to `proveUnshield` and `proveTransfer` (`chain`): a proof verifies
  only under the chain id it was made with;
- 64 bytes from a CSPRNG (`crypto.getRandomValues`) as `entropy` to every proof: the
  prover hedges them with the witness, and refuses 64 zero bytes;
- the leaf's tree index and position with the nullifier key to `nullifier`, and the tree
  in the witness and statement JSON (`tree`, `trees`);
- the leaf's commitment to every memo opener. `openHandshake` and `openOutgoing` check that
  the note they open commits to it; after `openTagged` the caller recomputes the note's
  commitment under its own owner and drops a note whose commitment differs.

## End to end across the repositories

`scripts/e2e-local.ps1` runs the whole path on Windows with WSL:
1. It builds `@orbinum/crypto` here (`scripts/build-wasm.sh`).
2. `wallet-sdk` uses it to prove an unshield and a transfer.
3. The node's `orbinum-stark-verifier` verifies those exact proofs.

The repositories must be checked out side by side.
