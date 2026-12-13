//! `Verifier`: both AIRs (`Kind`), built once; building one costs more than
//! verifying a proof, so a node keeps them (as for the transfer). The statement's
//! kind picks the AIR, so a plain proof never verifies as a call one.
//!
//! `Verifier::verify`: the runtime's check: oversized or non-canonical encodings and
//! any height other than `TRACE_ROWS` are refused before the STARK verifier runs.

use super::air::UnshieldAir;
use super::kind::Kind;
use super::layout::{MAX_PROOF_BYTES, TRACE_ROWS};
use super::unshield_public::UnshieldPublic;
use super::verify_error::VerifyError;
use crate::common::proof::decode;
use crate::config::{config, PARAMS, PROVER_ENTROPY_BYTES};

pub struct Verifier {
    plain: UnshieldAir,
    call: UnshieldAir,
}

impl Default for Verifier {
    fn default() -> Self {
        Self::new()
    }
}

impl Verifier {
    pub fn new() -> Self {
        Self {
            plain: UnshieldAir::new(),
            call: UnshieldAir::call(),
        }
    }

    pub fn verify(&self, statement: &UnshieldPublic, proof: &[u8]) -> Result<(), VerifyError> {
        let pv = statement.public_values().map_err(VerifyError::Statement)?;
        let proof = decode(proof, MAX_PROOF_BYTES, TRACE_ROWS)?;
        p3_uni_stark::verify(
            &config(&PARAMS, &[0; PROVER_ENTROPY_BYTES]),
            match statement.kind() {
                Kind::Plain => &self.plain,
                Kind::Call => &self.call,
            },
            &proof,
            &pv,
        )
        .map_err(|_| VerifyError::Invalid)
    }
}
