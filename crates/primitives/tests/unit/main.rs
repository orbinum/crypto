//! The unit tests of `orbinum-primitives`, one file per source file.
//!
//! ```text
//! digest    the byte encoding, strict and reduced
//! value     limbs and back
//! hasher    the parameters, the permutation and compression, the tag block
//! note      owner, header, hidden owner, commitments, nullifier
//! call      view key, call block, call digest, call account
//! merkle    one step and a full path
//! support   fixtures (`../support`)
//! ```

#[path = "../support/mod.rs"]
mod support;

mod call;
mod digest;
mod hasher;
mod merkle;
mod note;
mod value;
