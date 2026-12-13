//! `Sha3_256`: the Fiat–Shamir transcript (`SerializingChallenger32` takes a
//! 32-byte hash).

use p3_symmetric::CryptographicHasher;
use tiny_keccak::{Hasher, Sha3};

#[derive(Clone, Copy, Debug, Default)]
pub struct Sha3_256;

impl CryptographicHasher<u8, [u8; 32]> for Sha3_256 {
    fn hash_iter<I>(&self, input: I) -> [u8; 32]
    where
        I: IntoIterator<Item = u8>,
    {
        let mut hasher = Sha3::v256();
        let mut buf = [0u8; 512];
        let mut len = 0;
        for byte in input {
            buf[len] = byte;
            len += 1;
            if len == buf.len() {
                hasher.update(&buf);
                len = 0;
            }
        }
        hasher.update(&buf[..len]);
        let mut out = [0u8; 32];
        hasher.finalize(&mut out);
        out
    }

    fn hash_iter_slices<'a, I>(&self, input: I) -> [u8; 32]
    where
        I: IntoIterator<Item = &'a [u8]>,
    {
        let mut hasher = Sha3::v256();
        for chunk in input {
            hasher.update(chunk);
        }
        let mut out = [0u8; 32];
        hasher.finalize(&mut out);
        out
    }
}
