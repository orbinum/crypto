//! `toy_proof`: a proof of the steady AIR over `TOY_ROWS` rows of 7s, under
//! `TEST_FRI`, the AIR name `air_id` and the chain `chain`, masked by the seeds
//! `prover_seeds` hedges from the caller's `entropy`.

use orbinum_air::config::{
    prover_config, prover_seeds, Proof, CHAIN_ID_BYTES, PROVER_ENTROPY_BYTES,
};
use orbinum_primitives::F;
use p3_field::PrimeCharacteristicRing;
use p3_matrix::dense::RowMajorMatrix;

use super::steady::TOY_ROWS;
use super::toy_proof_with::toy_proof_with;
use crate::support::TEST_FRI;

pub fn toy_proof(
    air_id: &str,
    chain: &[u8; CHAIN_ID_BYTES],
    entropy: &[u8; PROVER_ENTROPY_BYTES],
) -> Proof {
    let trace = RowMajorMatrix::new(vec![F::from_u32(7); 2 * TOY_ROWS], 2);
    let seeds = prover_seeds(air_id, chain, &[], &trace, entropy).unwrap();
    toy_proof_with(&prover_config(&TEST_FRI, air_id, chain, &seeds))
}
