//! `R`: 2^26, one limb's radix.

use orbinum_primitives::value::LIMB_BITS;

pub const R: u128 = 1 << LIMB_BITS;
