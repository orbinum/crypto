//! `toy_proof_with`: a proof of the steady AIR over `TOY_ROWS` rows of 7s, made with
//! `config`.

use orbinum_air::config::{Config, Proof};
use orbinum_primitives::F;
use p3_field::PrimeCharacteristicRing;
use p3_matrix::dense::RowMajorMatrix;

use super::steady::{steady, TOY_ROWS};

pub fn toy_proof_with(config: &Config) -> Proof {
    p3_uni_stark::prove(config, &steady(), toy_trace(), &[]).unwrap()
}

fn toy_trace() -> RowMajorMatrix<F> {
    RowMajorMatrix::new(vec![F::from_u32(7); 2 * TOY_ROWS], 2)
}
