//! Unit tests of `kdf`.
//!
//! ```text
//! labels   every label is distinct, versioned and fits its length byte
//! shake    the derivation is SHAKE256 of the length-prefixed label and the parts
//! ```

mod labels;
mod shake;
