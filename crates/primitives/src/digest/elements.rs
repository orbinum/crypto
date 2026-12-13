//! `Digest`: 12 field elements (~372 bits), the output of the compression and the
//! value of every note, nullifier, key and tree node.
//!
//! `DIGEST_ELEMS`: its length in field elements. `DIGEST_BYTES`: its length in its
//! byte encoding, 12 canonical elements as little-endian `u32` words.

use crate::field::F;

pub const DIGEST_ELEMS: usize = 12;
pub const DIGEST_BYTES: usize = 4 * DIGEST_ELEMS;
pub type Digest = [F; DIGEST_ELEMS];
