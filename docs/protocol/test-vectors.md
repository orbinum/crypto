# Test vectors

`vectors/` pins the outputs of this workspace for every other implementation: the wallet
SDK, ts-protocol, the indexer and the node. Each file is written by an e2e test of its crate when
`UPDATE_VECTORS` is set. Without it, the same test checks the file on every run and fails
if the code no longer produces it.

| File | Pins | Written by |
|---|---|---|
| [`primitives.json`](../../vectors/primitives.json) | the field, the permutation, the compression, the digest encoding, the domain tags, notes (owner, hidden owner, commitment, nullifier key, tree, position, nullifier) and Merkle roots | `orbinum-primitives` tests |
| [`address.json`](../../vectors/address.json) | the `orbpq1` address, bundle and owner of known roots | `orbinum-keys`, test `address_vectors` |
| [`subaddress.json`](../../vectors/subaddress.json) | owner, bundle and `orbpq1` address of an account's addresses 0 to 2 (`spending_key_at`, `kem_key_at`); address 0 is the main one `address.json` pins | `orbinum-keys`, test `subaddress_vectors` |
| [`bound.json`](../../vectors/bound.json) | blinding, hidden owner and commitment of the first bound outputs, which a restored wallet needs to find the notes the chain minted for its actions | `orbinum-keys`, test `bound_vectors` |
| [`account.json`](../../vectors/account.json) | the ML-DSA-44 key, EVM address and account of known roots' accounts, deterministic signatures under both contexts and a hedged one | `orbinum-keys`, test `account_vectors` |
| [`memo.json`](../../vectors/memo.json) | the self channel and its tags, a tagged memo, a handshake, its channel and its outgoing tag, and the commitment each note is sealed under | `orbinum-memo`, e2e test `vectors` |

X-Wing is also checked against the three test vectors of
`draft-connolly-cfrg-xwing-kem-11`, Appendix C.

## Regenerating

Regenerate a vector only on purpose, when a protocol change is meant to change it:

```sh
UPDATE_VECTORS=1 cargo test -p orbinum-primitives
UPDATE_VECTORS=1 cargo test -p orbinum-keys address_vectors
UPDATE_VECTORS=1 cargo test -p orbinum-keys bound_vectors
UPDATE_VECTORS=1 cargo test -p orbinum-keys account_vectors
UPDATE_VECTORS=1 cargo test -p orbinum-memo vectors
```

A changed vector is a breaking change for every consumer:
1. Copy it to the repositories that read it, for example ts-protocol's
   `tests/fixtures/pq_memo_vectors.json` for `memo.json`.
2. Record it in the changelogs.
