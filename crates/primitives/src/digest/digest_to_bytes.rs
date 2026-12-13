//! `digest_to_bytes`: a digest's one byte encoding, 48 bytes, its 12 canonical
//! elements as little-endian `u32` words.

use p3_field::PrimeField32;

use super::elements::{Digest, DIGEST_BYTES};

pub fn digest_to_bytes(d: &Digest) -> [u8; DIGEST_BYTES] {
    let mut out = [0u8; DIGEST_BYTES];
    for (chunk, x) in out.chunks_exact_mut(4).zip(d) {
        chunk.copy_from_slice(&x.as_canonical_u32().to_le_bytes());
    }
    out
}
