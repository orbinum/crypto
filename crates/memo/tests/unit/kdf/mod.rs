//! Unit tests of `kdf`.
//!
//! ```text
//! labels     every label is distinct, versioned and fits its length byte
//! shake      the derivation is SHAKE256 of the length-prefixed label and the parts
//! note_key   a key bound to a commitment: every part of both changes it
//! ```

mod labels;
mod note_key;
mod shake;
