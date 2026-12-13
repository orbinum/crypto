//! `limb_bits`: the low 26 bits of a limb's canonical value, as the range check
//! reads them. A non-canonical limb cannot be rebuilt from them, which is what
//! the range check is for.

use orbinum_primitives::value::LIMB_BITS;
use orbinum_primitives::F;
use p3_field::{PrimeCharacteristicRing, PrimeField32};

pub fn limb_bits(limb: F) -> [F; LIMB_BITS] {
    let v = limb.as_canonical_u32();
    core::array::from_fn(|j| F::from_u32((v >> j) & 1))
}
