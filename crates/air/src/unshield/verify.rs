//! `verify`: the runtime's check: oversized or non-canonical encodings and any
//! height other than `TRACE_ROWS` are refused before the STARK verifier runs. It
//! builds a `Verifier` for this one call; a node keeps one instead.

use super::unshield_public::UnshieldPublic;
use super::verifier::Verifier;
use super::verify_error::VerifyError;

pub fn verify(statement: &UnshieldPublic, proof: &[u8]) -> Result<(), VerifyError> {
    Verifier::new().verify(statement, proof)
}
