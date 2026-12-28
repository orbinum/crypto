//! ChaCha20-Poly1305 under a key used for exactly one plaintext, so the nonce is fixed
//! at zero: every key here is a fresh ratchet or recovery key bound to the commitment
//! of the note it seals (`kdf::note_key`), and a key that seals the same plaintext again
//! does so under the same additional data, giving the same bytes. `aad` binds the memo's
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
