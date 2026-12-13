//! `verify`: the runtime's check, as for the unshield: it refuses a bad statement,
//! oversized or non-canonical encodings and any other height before the STARK
//! verifier runs. It builds the AIR it needs each time; a node keeps a `Verifier`.

use super::air::TransferAir;
use super::transfer_public::TransferPublic;
use super::verify_error::VerifyError;
use super::verify_with::verify_with;

pub fn verify(statement: &TransferPublic, proof: &[u8]) -> Result<(), VerifyError> {
    let shape = statement.shape().map_err(VerifyError::Statement)?;
    verify_with(&TransferAir::new(shape), statement, proof)
}
