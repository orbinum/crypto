//! `bytes_to_limbs16`: 32 bytes as 16 limbs of 16 bits: canonical by construction,
//! so a recipient or a memo hash becomes public values with exactly one encoding.

use orbinum_primitives::F;
use p3_field::PrimeCharacteristicRing;

pub fn bytes_to_limbs16(bytes: &[u8; 32]) -> [F; 16] {
    core::array::from_fn(|i| {
        F::from_u32(u16::from_le_bytes([bytes[2 * i], bytes[2 * i + 1]]) as u32)
    })
}
