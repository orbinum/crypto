//! `selector`: a periodic column of `rows` values, 1 on the rows in `on` and 0
//! elsewhere.

use orbinum_primitives::F;
use p3_field::PrimeCharacteristicRing;

pub fn selector(rows: usize, on: &[usize]) -> Vec<F> {
    (0..rows)
        .map(|row| F::from_bool(on.contains(&row)))
        .collect()
}
