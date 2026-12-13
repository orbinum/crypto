//! `even_column`: the period-2 column, `[1, 0]`: 1 on every even row.

use alloc::vec::Vec;

use orbinum_primitives::F;
use p3_field::PrimeCharacteristicRing;

pub fn even_column() -> Vec<F> {
    alloc::vec![F::ONE, F::ZERO]
}
