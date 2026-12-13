//! `even_column`: the period-2 column `[1, 0]`.

use orbinum_air::common::even_column;
use orbinum_primitives::F;
use p3_field::PrimeCharacteristicRing;

#[test]
fn it_is_one_on_even_rows() {
    assert_eq!(even_column(), vec![F::ONE, F::ZERO]);
}
