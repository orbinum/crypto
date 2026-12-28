# The `@orbinum/crypto` package

Crate: `orbinum-wasm`. It compiles the workspace to WebAssembly for the wallets: the
browser extension, the mobile app's WebView and Node. The logic lives in `api/`, plain Rust
tested natively. `bindings/` only exports it with `wasm-bindgen` and turns errors into JS
`Error` messages.

## Building

```sh
scripts/build-wasm.sh     # → crates/wasm/pkg
```

The script needs:
- the `wasm32-unknown-unknown` target;
- `wasm-bindgen-cli` at the exact version of the `wasm-bindgen` crate
  (`cargo install wasm-bindgen-cli --version 0.2.100`).

It builds with `--target web` and copies `crates/wasm/npm/package.json`, its `README.md` (the page npm shows), the
`LICENSE` and the `NOTICE` into `pkg/`.
- The package is ESM.
- It exports `orbinum_crypto.js`, its types and `orbinum_crypto_bg.wasm`.
- Each release publishes it to npm (`npm install @orbinum/crypto`), with provenance.

## Encoding at the boundary

| Value | Form |
|---|---|
| Digest (key, owner, nullifier key, commitment, nullifier, root, blinding, call digest) | 96 hex characters: 12 little-endian `u32` words. Non-canonical words are refused. |
| `u128` (value, amount, fee) | a decimal string, because JS numbers stop at 2^53 |
| 32-byte strings (recipient, memo hash, channel) | hex, with or without `0x` |
| Wallet root, memos, proofs, entropy | `Uint8Array` in. A sealed handshake comes back as hex inside its JSON. |
| Witnesses, statements, notes, opened memos | JSON with camelCase keys |
| Merkle path | `[{ "sibling": hex, "right": bool }, …]`, leaf first |

The module has no randomness source of its own. A prover takes 64 bytes of entropy from
its caller (`crypto.getRandomValues`) and hashes them with the statement and the witness
into its masking, so a repeated or weak source never masks two different proofs alike; a
retried proof comes back byte for byte. Entropy of 64 zero bytes is refused
(`prove: Entropy`).

## Functions

| Area | Function | Returns |
|---|---|---|
| Keys | `spendingKey(root, account)`, `owner(sk)`, `nullifierKey(sk)`, `viewKey(root, account)` | digest |
| | `accountAddress(root, account)` | `{ owner, address, bundle }`: the bundle in hex is what a payer checks against the address |
| | `boundOutput(root, account, index)` | `{ blinding, hidden }` of the `index`-th bound output |
| Account signing | `accountSigner(root, account)` | `{ publicKey, address, accountId }`: the account's ML-DSA-44 key, its EVM address and its account (`address ‖ 00×12`), in hex |
| | `pqAddress(publicKey)` | the EVM address of a key |
| | `pqAccountId(publicKey)` | the account of a key |
| | `signExtrinsic(root, account, signer, payload, randomness)` | the signature over `signer ‖ payload` (hex): `signer` the 32-byte account it is for, `randomness` 32 fresh random bytes |
| | `signBindKey(root, account, genesisHash, target, randomness)` | the proof that binds the key to `target` |
| | `signRotateKey(root, account, genesisHash, target, nonce, newPublicKey, randomness)` | the bound key's consent to its replacement by `newPublicKey` (1312 bytes in hex), for the extrinsic with `nonce` |
| | `verifyExtrinsic(publicKey, signer, payload, signature)` | whether the signature verifies, as the runtime checks it |
| Call accounts | `callDigest(view, index)`, `callAccount(call)` | the call digest; its EVM address |
| Notes | `hiddenOwner(owner, blinding)`, `noteCommitment(value, asset, owner, blinding)`, `commitmentFromHidden(value, asset, hidden)`, `nullifier(commitment, tree, position, nk)`, `merkleRoot(leaf, path)` | digest |
| Memos | `memoFormat(memo)`, `memoTag(memo)` | the format, or the tag of a tagged memo, or `undefined` |
| | `selfChannel(root, account)`, `channelTags(channel, from, count)` | the account's own channel; the tags of a window of messages |
| | `sealTagged(channel, n, owner, note)`, `openTagged(channel, n, commitment, memo)` | message `n ≥ 1` of a channel, sealed under the commitment of the note to `owner`; its note, opened under the leaf's `commitment`, or `undefined`. The caller checks that the note commits to `commitment` under the recipient's owner (`noteCommitment`). |
| | `sealHandshake(root, account, index, address, bundle, note)` | `{ memo, channel }`. A bundle that does not hash to the address, or whose key fails FIPS 203's check, is refused. |
| | `openHandshake(root, account, commitment, memo)` | the recipient's channel and note under the leaf's `commitment`, or `undefined`, also for a note that does not commit to it under the account's owner |
| | `outgoingTag(root, account, index)`, `openOutgoing(root, account, index, commitment, memo)` | the sender's tag; `{ channel, owner, note }` it recovers under the leaf's `commitment`, or `undefined`, also for a note that does not commit to it under `owner` |
| Proofs | `proveUnshield(witness, chain, entropy)`, `proveTransfer(witness, chain, entropy)` | `{ statement, proof }`: the statement as JSON and the proof bytes, for the chain whose genesis hash is `chain` (32 bytes of hex, never all zeros); the proof verifies on no other. |
| | `verifyUnshield(statement, chain, proof)`, `verifyTransfer(statement, chain, proof)` | nothing, or it throws; a chain id of zeros throws |
| | `airIds()` | the AIR ids this build proves |

- `nullifier` refuses a position at or above `2^20` (`OutsideTheTree`) and a tree index at
  or above the field's order (`TreeOutOfRange`). A wallet splits a pool-wide leaf index by
  the chain's leaves per tree.
- A statement names its AIR in `air`, and a statement for another AIR is refused.
- An unshield witness with `callIndex` becomes a spend into that call account.
- A transfer's inputs and outputs are lists of the same length, 2, 4 or 8. The wallet pads
  them with value-0 notes.

## Witness and statement JSON

Every object refuses an unknown key. Optional keys may be left out.

| Object | Keys |
|---|---|
| Unshield witness | `sk`, `noteValue`, `asset`, `blinding`, `path`, `tree`, `amount`, `fee`, `changeValue`, `changeOwner`, `changeBlinding`, `recipient`, `memoHash`, `callIndex` (optional) |
| Unshield statement | `air`, `root`, `tree`, `nullifier`, `amount`, `fee`, `asset`, `changeCommitment` (`null` without change), `recipient`, `memoHash`, `call` (optional) |
| Transfer witness | `inputs`, `outputs`, `asset`, `fee`, `memoHash` |
| Transfer input | `value`, `sk`, `blinding`, `path`, `tree` |
| Transfer output | `value`, `owner`, `blinding` |
| Transfer statement | `air`, `roots`, `trees`, `nullifiers`, `commitments`, `asset`, `fee`, `memoHash` |

`tree` and `trees` are the index of the pool's tree that holds each input; a dummy input
repeats the first real input's.

The memo formats and the meaning of each value are in [memos](../protocol/memos.md) and
[proofs](../protocol/proofs.md). The generated `orbinum_crypto.d.ts` has the exact
signatures.
