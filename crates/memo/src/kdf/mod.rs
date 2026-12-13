//! `kdf(label, parts) = SHAKE256(len(label) ‖ label ‖ parts…)`, the construction of
//! `orbinum-keys::derive`: a one-byte label length and fixed-width parts, so no two
//! inputs share an encoding.
//!
//! ```text
//! labels   the label of every key and tag a memo derives
//! shake    kdf, the SHAKE256 derivation
//! ```

pub mod labels;
mod shake;

pub use shake::kdf;
