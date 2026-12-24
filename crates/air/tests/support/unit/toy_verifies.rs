//! `toy_verifies`: `proof` verifies against the steady AIR under `TEST_FRI`, the AIR
//! name `air_id` and the chain `chain`, with the verifier's zero entropy.

use orbinum_air::config::{config, Proof, CHAIN_ID_BYTES, PROVER_ENTROPY_BYTES};

use super::steady::steady;
use crate::support::TEST_FRI;

pub fn toy_verifies(air_id: &str, chain: &[u8; CHAIN_ID_BYTES], proof: &Proof) -> bool {
    p3_uni_stark::verify(
        &config(&TEST_FRI, air_id, chain, &[0; PROVER_ENTROPY_BYTES]),
        &steady(),
        proof,
        &[],
    )
    .is_ok()
}
