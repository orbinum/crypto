//! `constants` gives 8 full and 40 partial rounds, Plonky3's width-24 circulant MDS
//! column and 48 rows of 24 round constants, whose first and last words are pinned;
//! a permutation built from them is the `Hasher`'s.

use orbinum_primitives::{constants, Hasher, Perm, F, HALF_FULL_ROUNDS, PARTIAL_ROUNDS, WIDTH};
use p3_field::{PrimeCharacteristicRing, PrimeField32};
use p3_koala_bear::MDSKoalaBearData;
use p3_monty_31::MDSUtils;
use p3_poseidon1::Poseidon1;
use p3_symmetric::Permutation;

#[test]
fn the_round_counts() {
    assert_eq!(WIDTH, 24);
    assert_eq!(HALF_FULL_ROUNDS, 4);
    assert_eq!(PARTIAL_ROUNDS, 40);
    let c = constants();
    assert_eq!(c.rounds_f, 2 * HALF_FULL_ROUNDS);
    assert_eq!(c.rounds_p, PARTIAL_ROUNDS);
}

#[test]
fn the_mds_column_is_plonky3s_width_24_one() {
    assert_eq!(
        constants().mds_circ_col,
        MDSKoalaBearData::MATRIX_CIRC_MDS_24_COL
    );
}

#[test]
fn one_row_of_constants_per_round() {
    let rc = constants().round_constants;
    assert_eq!(rc.len(), 2 * HALF_FULL_ROUNDS + PARTIAL_ROUNDS);
    assert!(rc.iter().all(|row| row.len() == WIDTH));
    assert_eq!(rc[0][0].as_canonical_u32(), 0x5b8c_bf6e);
    assert_eq!(rc[0][WIDTH - 1].as_canonical_u32(), 0x3ae5_ac23);
    assert_eq!(rc[rc.len() - 1][WIDTH - 1].as_canonical_u32(), 0x643a_4acf);
}

#[test]
fn a_permutation_built_from_them_is_the_hashers() {
    let perm: Perm = Poseidon1::new(&constants());
    let state: [F; WIDTH] = core::array::from_fn(|i| F::from_u32(i as u32));
    assert_eq!(perm.permute(state), Hasher::new().permute(state));
}
