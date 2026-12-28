//! `positions`: the column starts at zero, adds `weight·BIT'` on each transition and
//! drops what it held on a reset row.

use orbinum_air::common::positions;
use orbinum_primitives::F;
use p3_field::PrimeCharacteristicRing;

#[test]
fn it_follows_the_recurrence() {
    let bits = [0, 1, 0, 1, 1, 0];
    let mut values: Vec<F> = bits
        .iter()
        .flat_map(|&b| [F::ZERO, F::from_u32(b)])
        .collect();
    let f = |xs: [u32; 6]| xs.map(F::from_u32).to_vec();
    let reset = f([0, 0, 1, 0, 0, 0]);
    let weight = f([1, 2, 1, 2, 4, 0]);
    positions(&mut values, 2, 0, 1, &reset, &weight);
    let pos: Vec<F> = values.chunks(2).map(|r| r[0]).collect();
    assert_eq!(pos, f([0, 1, 1, 1, 3, 3]));
}
