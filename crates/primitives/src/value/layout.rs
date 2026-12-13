//! The limb layout of a u128 value: `LIMBS` limbs of `LIMB_BITS` bits, the top one
//! holding `TOP_LIMB_BITS` (128 − 4 · 26 = 24), so every limb is below 2^26 and far
//! below p.

pub const LIMBS: usize = 5;
pub const LIMB_BITS: usize = 26;
pub const TOP_LIMB_BITS: usize = 128 - LIMB_BITS * (LIMBS - 1);
