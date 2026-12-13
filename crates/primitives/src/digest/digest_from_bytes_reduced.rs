//! `digest_from_bytes_reduced`: decodes reducing a non-canonical word mod p
//! instead of failing. Only for bytes already validated or produced by the
//! hasher (stored tree nodes), where a failure would halt block import. Never
//! for untrusted input: it maps two encodings to one digest, which is exactly
//! what `digest_from_bytes` exists to prevent.

use p3_field::{PrimeCharacteristicRing, PrimeField32};

use super::elements::{Digest, DIGEST_BYTES};
use crate::field::F;

pub fn digest_from_bytes_reduced(bytes: &[u8; DIGEST_BYTES]) -> Digest {
    core::array::from_fn(|i| {
        let w = u32::from_le_bytes(bytes[4 * i..4 * i + 4].try_into().unwrap());
        F::from_u32(w % F::ORDER_U32)
    })
}
