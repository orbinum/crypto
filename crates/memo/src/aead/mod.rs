//! ChaCha20-Poly1305 under a key used for exactly one message, so the nonce is fixed
//! at zero: every key here is a fresh ratchet or recovery key bound to the commitment
//! of the note it seals (`kdf::note_key`). `aad` binds the memo's
//! public bytes.
//!
//! ```text
//! seal   a plaintext into its ciphertext ‖ MAC
//! open   a ciphertext ‖ MAC back into its plaintext
//! ```

mod open;
mod seal;

pub use open::open;
pub use seal::seal;
