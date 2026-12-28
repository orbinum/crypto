//! X-Wing, exactly as `draft-connolly-cfrg-xwing-kem-11`: ML-KEM-768 + X25519,
//! combined with SHA3-256. Secure if either component is.
//!
//! ```text
//! expand(sk)  = SHAKE256(sk, 96 bytes) → d ‖ z ‖ sk_X
//! pk          = pk_M (1184) ‖ pk_X (32)                  1216 bytes
//! ct          = ct_M (1088) ‖ ct_X (32)                  1120 bytes
//! ss          = SHA3-256(ss_M ‖ ss_X ‖ ct_X ‖ pk_X ‖ "\./" "/^\")
//! ```
//!
//! ```text
//! sizes                the byte lengths of keys, ciphertexts and seeds
//! expand               a seed into the ML-KEM decapsulation key and the X25519 key pair
//! expanded             what expand returns
//! combine              the SHA3-256 combiner with X-Wing's label
//! secret_key           the decapsulation key and decapsulation
//! invalid_public_key   why an encapsulation key was refused
//! public_key           the checked encapsulation key and encapsulation
//! ```

mod combine;
mod expand;
mod expanded;
mod invalid_public_key;
mod public_key;
mod secret_key;
mod sizes;

pub use invalid_public_key::InvalidPublicKey;
pub use public_key::PublicKey1216;
pub use secret_key::SecretKey;
pub use sizes::{
    CIPHERTEXT_BYTES, ENCAPSULATION_SEED_BYTES, PUBLIC_KEY_BYTES, SECRET_KEY_BYTES,
    SHARED_SECRET_BYTES,
};
