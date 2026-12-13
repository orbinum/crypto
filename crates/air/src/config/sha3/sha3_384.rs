//! `Sha3_384`: Merkle leaves and nodes. The digest is 48 bytes, held as six
//! little-endian `u64` words: serde, which proofs go through, has no `[u8; 48]`.
//! Input words are fed as 8 little-endian bytes each, so a leaf hashes the field
//! elements' canonical little-endian bytes (two per word, a trailing odd element
//! padded with four zero bytes: rows have a fixed width, so no two leaves differ by
//! that padding alone). A node hashes its two children's 96 bytes.
//!
//! `SHA3_384_WORDS`: digest words of `Sha3_384`.

use p3_symmetric::CryptographicHasher;
use tiny_keccak::{Hasher, Sha3};

pub const SHA3_384_WORDS: usize = 6;

#[derive(Clone, Copy, Debug, Default)]
pub struct Sha3_384;

impl CryptographicHasher<u64, [u64; SHA3_384_WORDS]> for Sha3_384 {
    fn hash_iter<I>(&self, input: I) -> [u64; SHA3_384_WORDS]
    where
        I: IntoIterator<Item = u64>,
    {
        let mut hasher = Sha3::v384();
        let mut buf = [0u8; 512];
        let mut len = 0;
        for word in input {
            buf[len..len + 8].copy_from_slice(&word.to_le_bytes());
            len += 8;
            if len == buf.len() {
                hasher.update(&buf);
                len = 0;
            }
        }
        hasher.update(&buf[..len]);
        let mut out = [0u8; 8 * SHA3_384_WORDS];
        hasher.finalize(&mut out);
        core::array::from_fn(|i| {
            let mut word = [0u8; 8];
            word.copy_from_slice(&out[8 * i..8 * i + 8]);
            u64::from_le_bytes(word)
        })
    }
}
