//! `toy_verifies`: `proof` verifies against the steady AIR under `TEST_FRI`, the AIR
//! name `air_id` and the chain `chain`, with the verifier's configuration.

use orbinum_air::config::{verifier_config, Proof, CHAIN_ID_BYTES};

use super::steady::steady;
use crate::support::TEST_FRI;

pub fn toy_verifies(air_id: &str, chain: &[u8; CHAIN_ID_BYTES], proof: &Proof) -> bool {
    p3_uni_stark::verify(
        &verifier_config(&TEST_FRI, air_id, chain),
        &steady(),
        proof,
        &[],
    )
    .is_ok()
}
