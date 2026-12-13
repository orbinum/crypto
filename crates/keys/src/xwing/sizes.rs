//! The byte lengths of X-Wing's keys, ciphertexts and seeds. One encapsulation's
//! randomness (`ENCAPSULATION_SEED_BYTES`) is ML-KEM's message ‖ the X25519
//! ephemeral secret. `PK_M` and `CT_M`: the ML-KEM parts of a public key and a
//! ciphertext.

pub const SECRET_KEY_BYTES: usize = 32;
pub const PUBLIC_KEY_BYTES: usize = 1216;
pub const CIPHERTEXT_BYTES: usize = 1120;
pub const SHARED_SECRET_BYTES: usize = 32;
pub const ENCAPSULATION_SEED_BYTES: usize = 64;

pub(super) const PK_M: usize = 1184;
pub(super) const CT_M: usize = 1088;
