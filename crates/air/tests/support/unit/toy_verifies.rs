//! `toy_verifies`: `proof` verifies against the steady AIR under `TEST_FRI`, with the
//! verifier's zero entropy.

use orbinum_air::config::{config, Proof, PROVER_ENTROPY_BYTES};

use super::steady::steady;
use crate::support::TEST_FRI;

pub fn toy_verifies(proof: &Proof) -> bool {
    p3_uni_stark::verify(
        &config(&TEST_FRI, &[0; PROVER_ENTROPY_BYTES]),
        &steady(),
        proof,
        &[],
    )
    .is_ok()
}
