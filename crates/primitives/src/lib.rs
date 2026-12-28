//! Orbinum post-quantum primitives.
//!
//! Everything here is built from one primitive: Poseidon1 over KoalaBear
//! (p = 2^31 − 2^24 + 1), width 24, used as the 2-to-1 compression
//! `C(l, r) = Poseidon1([l ‖ r])[0..12]`. A digest is 12 field elements (48 bytes).
//!
//! ```text
//! owner  = C(tag(OWNER), sk)
//! hidden = C(owner, blinding)
//! cm     = C(hdr(value, asset), hidden)   hdr = [NOTE, v0..v4, asset, 0…]
//! nk     = C(tag(NK), sk)
//! nf     = C(C([NF, pos, tree, 0…], cm), nk) the leaf's position and tree
//! node   = C(left, right)                 depth 20
//! view   = C(tag(VIEW), sk)
//! call   = C(view, [CALL, index, 0…])     a call account: its first 20 bytes
//! ```
//!
//! ```text
//! field             the field: KoalaBear
//! tags              the domain tags
//! error             why an input was refused
//! round_constants   the permutation's round constants
//! digest            a digest and its one byte encoding
//! value             u128 amounts as five limbs
//! hasher            the permutation and the compression C
//! note              owner, hidden owner, commitment, nullifier key, nullifier
//! call              view key, call digest and call account
//! merkle            the pool's note tree
//! ```
//!
//! There is no elliptic curve anywhere: ownership is a hash preimage, so it
//! survives Shor's algorithm. These functions are the specification the AIRs
//! prove; `vectors/primitives.json` pins their outputs for every other
//! implementation (wallet SDK, indexer, node).

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod call;
mod digest;
mod error;
mod field;
mod hasher;
pub mod merkle;
pub mod note;
mod round_constants;
pub mod tags;
pub mod value;

pub use digest::{
    digest_from_bytes, digest_from_bytes_reduced, digest_to_bytes, Digest, DIGEST_BYTES,
    DIGEST_ELEMS,
};
pub use error::Error;
pub use field::F;
pub use hasher::{constants, Hasher, Perm, HALF_FULL_ROUNDS, PARTIAL_ROUNDS, WIDTH};
