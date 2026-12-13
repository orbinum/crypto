//! The sizes of the STARK configuration.
//!
//! `EXT_DEGREE`: the degree of the extension FRI's challenges live in.
//!
//! `DIGEST_WORDS`: a commitment digest: SHA3-384's 48 bytes as six `u64` words.
//!
//! `SALT_ELEMS`: the field elements salting each hidden Merkle leaf.
//!
//! `CAP_HEIGHT`: levels of each Merkle tree published as its commitment
//! (2^CAP_HEIGHT nodes): every opening path is that many levels shorter.
//!
//! `NUM_RANDOM_CODEWORDS`: `HidingFriPcs` needs one per coordinate of the
//! extension.
//!
//! `MODULUS_BITS`: the bits of the extension field's order, as the soundness
//! bound reads it.
//!
//! `COLLISION_BITS`: generic collision resistance of a 384-bit digest. Above 140,
//! so the conjectured soundness is the FRI parameters', not the hash's.

use crate::config::sha3::SHA3_384_WORDS;

pub const EXT_DEGREE: usize = 5;

pub const DIGEST_WORDS: usize = SHA3_384_WORDS;
pub const SALT_ELEMS: usize = 5;
pub const CAP_HEIGHT: usize = 0;

pub const NUM_RANDOM_CODEWORDS: usize = EXT_DEGREE;
pub const MODULUS_BITS: usize = 31 * EXT_DEGREE;
pub const COLLISION_BITS: usize = 64 * DIGEST_WORDS / 2;
