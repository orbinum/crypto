//! `ProverSeeds`: equal seeds compare equal and others do not, and its `Debug` shows none
//! of its bytes.

use orbinum_air::config::prover_seeds;
use orbinum_primitives::F;
use p3_field::PrimeCharacteristicRing;
use p3_matrix::dense::RowMajorMatrix;

use crate::support::CHAIN;

const AIR: &str = "orbinum/test/steady";

fn trace() -> RowMajorMatrix<F> {
    RowMajorMatrix::new(vec![F::from_u32(7); 16], 2)
}

#[test]
fn equal_seeds_compare_equal() {
    let a = prover_seeds(AIR, &CHAIN, &[], &trace(), &[1; 64]).unwrap();
    assert_eq!(
        a,
        prover_seeds(AIR, &CHAIN, &[], &trace(), &[1; 64]).unwrap()
    );
    assert_ne!(
        a,
        prover_seeds(AIR, &CHAIN, &[], &trace(), &[2; 64]).unwrap()
    );
}

#[test]
fn debug_shows_no_byte() {
    let a = prover_seeds(AIR, &CHAIN, &[], &trace(), &[1; 64]).unwrap();
    assert_eq!(format!("{a:?}"), "ProverSeeds(..)");
}
