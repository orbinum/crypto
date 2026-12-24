# Keys and addresses

Crate: `orbinum-keys` (`no_std` + `alloc`). It covers:
- every private key of an account, derived from one wallet root;
- X-Wing, the KEM behind memos;
- ML-DSA-44, the key that signs an account's extrinsics;
- `orbpq1` addresses.

## Derivation from the wallet root

orbinum-wallet keeps one 32-byte root, encrypted in its keystore (`WalletRoot`). Every
key comes from it through hashes only:

```text
sub(label, root, parts) = SHAKE256(len(label) ‖ label ‖ root ‖ parts…)
```

- The label carries a one-byte length prefix and the parts have fixed widths, so no two
  inputs share an encoding.
- No curve and no signature is on the path, so breaking one account key does not reveal
  the root.
- Keys are indexed by `account: u32`, and some also by an `index: u64`. The owner and
  X-Wing key also by an address of the account (below).

| Key | Label | Use |
|---|---|---|
| `spending_key(account)` | `orbinum/v1/spend` | Owns notes. A digest whose 12 elements are each 8 bytes reduced mod p (bias < 2^-32). |
| `kem_key(account)` | `orbinum/v1/kem` | The account's X-Wing decapsulation key |
| `encapsulation_seed(account, counter, recipient)` | `orbinum/v1/encapsulation` | Randomness of the sender's `counter`-th encapsulation to `recipient`. It is deterministic, so a restore rebuilds outgoing channels. Binding the recipient means a repeated counter never reuses an ephemeral key across recipients. |
| `self_channel_seed(account)` | `orbinum/v1/self-channel` | The account's own memo channel, used for shields and change |
| `outgoing_secret(account, index)` | `orbinum/v1/outgoing` | Lets the sender recognise its `index`-th handshake and recover it |
| `bound_blinding(account, index)` | `orbinum/v1/bound-output` | Blinding of the notes the chain mints for an action (staking shares, an exit's ORB). They have no memo, and the wallet finds them as `C(owner, bound_blinding(i))`. |
| `signing_key(account)` | `orbinum/v1/account-signing` | The account's ML-DSA-44 key: the 32 bytes are the seed ξ of `KeyGen_internal`. It signs extrinsics, and a classical account binds it to move to post-quantum signatures. |
| `view_key(account)` | (`C(tag(VIEW), sk)`) | Held by watch-only wallets. It derives call accounts and cannot spend. |
| `nullifier_key(account)` | (`C(tag(NULLIFIER_KEY), sk)`) | Computes the nullifiers of the account's notes, so a watch-only wallet or an auditor the holder chooses sees which are spent. It cannot spend. |

### Addresses of an account

`spending_key_at(account, i)`, `kem_key_at(account, i)`, `view_key_at(account, i)` and
`nullifier_key_at(account, i)` give
the keys of the account's `i`-th address: its own owner and X-Wing key, so no two
addresses of an account can be linked, by the chain or by comparing payment requests,
while every note to any of them is the account's to spend (a transfer proves each input
with its own `sk`).

| Address | Parts after the root |
|---|---|
| `0`, the main address | `account` (the same keys as `spending_key`, `kem_key`, `view_key`) |
| `i > 0` | `account ‖ i`, each a little-endian `u32` |

Wallets use address 0 only for now: the derivation is fixed so later addresses are the
same in every implementation (`vectors/subaddress.json`). An account with more addresses
tries each address's X-Wing key on every handshake it receives, so wallets keep their
number small.

## X-Wing

The KEM is implemented exactly as `draft-connolly-cfrg-xwing-kem-11`: ML-KEM-768 and X25519
combined with SHA3-256. It is secure if either part is.

```text
expand(sk)  = SHAKE256(sk, 96 bytes) → d ‖ z ‖ sk_X
pk          = pk_M (1184) ‖ pk_X (32)                  1216 bytes
ct          = ct_M (1088) ‖ ct_X (32)                  1120 bytes
ss          = SHA3-256(ss_M ‖ ss_X ‖ ct_X ‖ pk_X ‖ "\./" "/^\")
```

- `PublicKey1216::from_bytes` refuses an encapsulation key whose ML-KEM part fails the
  FIPS 203 §7.2 check (`InvalidPublicKey`). Encapsulation only accepts a key that was
  checked this way.
- The ML-KEM seed and the intermediate shared secrets are zeroized after use.
- The implementation is checked against the three test vectors of the draft
  (Appendix C).

## Account signatures (ML-DSA-44)

An account's extrinsics are signed with ML-DSA-44 (FIPS 204), module `signing`. The
runtime verifies it in wasm, with no host function, so turning post-quantum accounts on is
a runtime upgrade.

```text
pk          1312 bytes          signature   2420 bytes          seed ξ   32 bytes
sign        ML-DSA.Sign(sk, M, ctx), rnd = the caller's 32 bytes (hedged; zero: deterministic)
address     SHAKE256(len(label) ‖ label ‖ scheme ‖ pk)[..20]
            label "orbinum/v1/pq-address", scheme 0x01 = ML-DSA-44
account     address ‖ 00×12
```

| Context | Signs |
|---|---|
| `orbinum/v1/extrinsic` | `account ‖ payload`: the 32-byte account the extrinsic is signed for, then its signing payload as the runtime's `Verify` receives it (its blake2_256 when longer than 256 bytes). Naming the account keeps a signature for one account from being replayed for another bound to the same key. |
| `orbinum/v1/bind-key` | `genesis_hash ‖ account`: the holder of the key binds it to that account |
| `orbinum/v1/rotate-key` | `genesis_hash ‖ account ‖ nonce ‖ new_public_key`: the key bound to the account consents to its replacement by `new_public_key` (1312 bytes). `nonce` is the little-endian u32 nonce of the extrinsic that rotates, so the consent is spent with it. |

- The context strings keep a signature for one kind of message from verifying as another.
- A post-quantum account is an EVM account. The runtime maps an `H160` to
  `[h160 ‖ 00×12]`, so a key's account carries its address in both views: it holds
  funds, signs extrinsics and calls the EVM (`evm.call`, `evm.create`) as that `0x…`.
- Nothing in the bytes tells a post-quantum account from one a secp256k1 key owns. A
  secp256k1 key signs for it only if its Ethereum address is this address: a second
  preimage of 160 bits, 2^160 classically or 2^80 with Grover, the margin of every
  Ethereum address. Once the account binds its key (pallet `account-keys`), only that
  key signs for it.
- The scheme byte is in the hash, so a key never signs for an account of another scheme. A
  new scheme takes a new byte, and a byte is never reused.
- A classical account (EVM, sr25519, ed25519) keeps its address and funds: it binds a
  post-quantum key with the `bind-key` proof, and from then on only that key signs for it.
  Replacing a bound key takes the new key's `bind-key` proof and the bound key's
  `rotate-key` consent, so a stolen classical key alone cannot take over an account that
  bound one. The node documents the binding (pallet `account-keys`).

## `orbpq1` addresses

An address commits to a bundle, the recipient's owner and X-Wing key:

```text
bundle  = version (1) ‖ owner (48) ‖ X-Wing public key (1216)    1265 bytes
hash    = SHA3-256(len(label) ‖ label ‖ bundle)                  label "orbinum/v1/address"
address = bech32m("orbpq", version ‖ hash)                       65 characters
```

The address carries only the hash. The bundle travels separately: in a payment request, a
contact book or the on-chain registry.

- A sender always checks the bundle against the address (`Address::matches`). That way no
  registry, indexer or relay can swap the key.
- `Address::decode` accepts only the address's canonical text and refuses anything else
  with an `AddressError`:

| Error | Cause |
|---|---|
| `Encoding` | not bech32m |
| `WrongPrefix` | another human-readable prefix |
| `UnknownVersion` | a version other than 1 |
| `WrongLength` | the wrong length |
| `NonCanonical` | padding bits set or an extra padding character (case is ignored) |
| `NonCanonicalOwner` | an owner that is not a canonical digest |
| `InvalidKemKey` | an X-Wing key that fails FIPS 203 §7.2 |
