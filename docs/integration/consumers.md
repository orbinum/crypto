# Consumers

Who builds on orbinum/crypto, what they take from it, and what they must keep in step with it.

## The rule: one version on both sides

With a STARK, the AIR and its parameters are the verification key. A proof made by one
version of `orbinum-air` is only accepted by the same version. So:

- Consumers depend on orbinum/crypto at an exact version. Until the first release they use a
  sibling checkout.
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
| `orbinum-memo` | `layout`: the formats and lengths a stored memo must have |

- The node builds these crates `no_std` for `wasm32v1-none`.
  `scripts/check.sh` builds that same target here, so a change that breaks the runtime
  fails in this repository first.
- The node's own `orbinum-stark-verifier` crate wraps them: it runs `verify_unshield` and
  `verify_transfer` on transaction bytes, natively and in wasm.
- The `samples` feature gives the node's tests honest witnesses.

Today the node links the crates by path (`../crypto/crates/*`) and the patch by path
(`../crypto/patches/p3-air`). For a release, both move to a git dependency at the same
tag.

## The wallets

| Consumer | Takes |
|---|---|
| `wallet-sdk` | `@orbinum/crypto`, linked as `"link:../crypto/crates/wasm/pkg"` until it is published: keys, addresses, notes, memos and proofs (see [the package](wasm-package.md)) |
| `orbinum-wallet` (extension and mobile) | the same package, through `wallet-sdk` |
| `ts-protocol` | the memo format, reimplemented in TypeScript and checked against `vectors/memo.json` |

`vectors/` is the contract for every reimplementation (see
[test vectors](../protocol/test-vectors.md)).

## End to end across the repositories

`scripts/e2e-local.ps1` runs the whole path on Windows with WSL:
1. It builds `@orbinum/crypto` here (`scripts/build-wasm.sh`).
2. `wallet-sdk` uses it to prove an unshield and a transfer.
3. The node's `orbinum-stark-verifier` verifies those exact proofs.

The repositories must be checked out side by side.
