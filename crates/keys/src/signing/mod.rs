//! Account signatures: ML-DSA-44 (FIPS 204), the post-quantum key that signs an
//! account's extrinsics on Orbinum.
//!
//! ```text
//! pk        1312 bytes      signature   2420 bytes      seed (ξ)   32 bytes
//! sign      ML-DSA.Sign(sk, M, ctx) with the caller's 32 bytes of randomness
//! address   SHAKE256(len ‖ "orbinum/v1/pq-address" ‖ scheme ‖ pk)[..20]
//! account   address ‖ 0x00×12
//! ```
//!
//! A post-quantum account is an EVM account: the runtime maps an `H160` to
//! `[h160 ‖ 0x00×12]`, so a key's account has the `0x…` of its address in both views
//! and calls the EVM as that address. No byte tells it apart from an account a
//! secp256k1 key owns; which key signs for it is what the chain binds to it.
//!
//! ```text
//! sizes        the byte lengths of seeds, keys, signatures, addresses, accounts and
//!              the longest payload `Verify` hands a signature
//! scheme       the scheme byte each account and signature names
//! contexts     the ML-DSA context string of each kind of signed message
//! address      the EVM address of a public key
//! account_id   the account of a public key: its address and the EVM suffix
//! public_key   the verifying key and verification
//! secret_key   the signing key and signing
//! ```

mod account_id;
mod address;
mod contexts;
mod public_key;
mod scheme;
mod secret_key;
mod sizes;

pub use account_id::{account_id, ACCOUNT_SUFFIX};
pub use address::{address, ADDRESS_LABEL};
pub use contexts::{BIND_KEY_CONTEXT, EXTRINSIC_CONTEXT, ROTATE_KEY_CONTEXT};
pub use public_key::PublicKey1312;
pub use scheme::ML_DSA_44;
pub use secret_key::SecretKey;
pub use sizes::{
    ACCOUNT_ID_BYTES, ADDRESS_BYTES, MAX_PAYLOAD_BYTES, PUBLIC_KEY_BYTES, RANDOMNESS_BYTES,
    SEED_BYTES, SIGNATURE_BYTES,
};
