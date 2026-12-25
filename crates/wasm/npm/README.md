# @orbinum/crypto

Orbinum's post-quantum cryptography, compiled to WebAssembly for wallets: the browser
extension, the mobile app's WebView, and Node.

- **Keys** derived from a 32-byte wallet root, by account.
- **`orbpq1` addresses** and **`orbpay1:` payment requests** (X-Wing: ML-KEM-768 + X25519).
- **Encrypted memos**: X-Wing handshakes and hash-ratchet channels.
- **STARK proofs** of the shielded pool's unshield and transfer (Plonky3 over KoalaBear,
  at least 132 proven bits, SHA3 commitments).
- **Account signatures** with ML-DSA-44 (FIPS 204), the post-quantum keys of public accounts.

Nothing on these paths uses an elliptic curve alone: the KEM is hybrid, the proofs are
hash-based, and the account signatures are lattice-based.

## Install

```sh
npm install @orbinum/crypto
```

The package is ESM and built with `wasm-bindgen --target web`. Load the WebAssembly once
before calling anything.

### Browser

```js
import init, { accountAddress } from '@orbinum/crypto';

await init();
```

### Node

```js
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import init, { accountAddress } from '@orbinum/crypto';

const require = createRequire(import.meta.url);
await init({
  module_or_path: readFileSync(require.resolve('@orbinum/crypto/orbinum_crypto_bg.wasm')),
});
```

## Examples

```js
import { accountAddress, accountSigner, signExtrinsic, verifyExtrinsic } from '@orbinum/crypto';

const root = new Uint8Array(32); // the wallet root: 32 secret bytes, never this constant

// The account's private address and the bundle a payer checks against it.
const { address, bundle } = JSON.parse(accountAddress(root, 0));

// The account's post-quantum signing key, its EVM address and its account.
const { publicKey, accountId } = JSON.parse(accountSigner(root, 0));

// Sign a signing payload (at most 256 bytes; hash a longer one with blake2_256 first).
const payload = new Uint8Array([1, 2, 3]);
const randomness = crypto.getRandomValues(new Uint8Array(32));
const signature = signExtrinsic(root, 0, accountId, payload, randomness);
verifyExtrinsic(publicKey, accountId, payload, signature); // true
```

## Conventions

| Value | Form |
|---|---|
| Digests (keys, owners, commitments, nullifiers, roots, blindings) | 96 hex characters: 12 little-endian `u32` words |
| `u128` amounts | decimal strings (JS numbers stop at 2^53) |
| 32-byte values (accounts, hashes, channels) | hex, with or without `0x` |
| Wallet root, memos, proofs, entropy, randomness | `Uint8Array` |
| Structured results | JSON strings with camelCase keys |

Every function throws a JS `Error` naming the input it refused. The full list of functions
and their inputs is in
[the package documentation](https://github.com/orbinum/crypto/blob/main/docs/integration/wasm-package.md).

## Security

- **Secrets stay with the caller.** The module has no random source and no storage of its
  own: entropy and randomness come from the caller (`crypto.getRandomValues`), and the
  wallet root is passed in on each call. Copies the module makes of secrets are zeroed.
- **Inputs are checked before they are used.** Hex is refused by its length before it is
  decoded; keys, signatures and digests must have their exact size; non-canonical field
  elements are refused.
- **Account keys sign nothing arbitrary.** `signExtrinsic` refuses a payload longer than
  the 256 bytes the chain verifies, and all-zero randomness, which is what a failing
  random source returns.
- ML-DSA-44 comes from RustCrypto's `ml-dsa`, which has no independent audit yet.

Report vulnerabilities privately, through
[a GitHub security advisory](https://github.com/orbinum/crypto/security/advisories/new),
not in a public issue.

## Versioning

The package and the Rust crates of [orbinum/crypto](https://github.com/orbinum/crypto)
share one version. Until 1.0 a minor version may break: pin the exact version. Releases
are published from CI with npm provenance, so `npm audit signatures` checks where each
one was built.

## License

Apache-2.0
