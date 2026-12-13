//! `digest_from_bytes`: the inverse of `digest_to_bytes`. It refuses any word not
//! below the modulus, so every digest has exactly one byte encoding: the pallet
//! must not accept two encodings of one nullifier.

use p3_field::{PrimeCharacteristicRing, PrimeField32};

use super::elements::{Digest, DIGEST_BYTES, DIGEST_ELEMS};
use crate::error::Error;
use crate::field::F;

pub fn digest_from_bytes(bytes: &[u8; DIGEST_BYTES]) -> Result<Digest, Error> {
    let mut d = [F::ZERO; DIGEST_ELEMS];
    for (x, chunk) in d.iter_mut().zip(bytes.chunks_exact(4)) {
        let w = u32::from_le_bytes(chunk.try_into().unwrap());
        if w >= F::ORDER_U32 {
            return Err(Error::NonCanonicalElement);
        }
        *x = F::from_u32(w);
    }
    Ok(d)
}
