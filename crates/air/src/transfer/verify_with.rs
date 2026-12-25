//! `verify_with`: the check `verify` and `Verifier::verify` share, against an AIR
//! already built: a chain id of zeros (`Chain`), the statement's public values, then its shape and the AIR's
//! height (`WrongShape` when either is not the statement's), then `decode`'s
//! checks, then the STARK verifier under the AIR's name and `chain`.

use super::air::TransferAir;
use super::layout::MAX_PROOF_BYTES;
use super::statement_error::StatementError;
use super::transfer_public::TransferPublic;
use super::verify_error::VerifyError;
use crate::common::proof::decode;
use crate::config::{config, CHAIN_ID_BYTES, PARAMS, PROVER_ENTROPY_BYTES};

pub(super) fn verify_with(
    air: &TransferAir,
    statement: &TransferPublic,
    chain: &[u8; CHAIN_ID_BYTES],
    proof: &[u8],
) -> Result<(), VerifyError> {
    if *chain == [0; CHAIN_ID_BYTES] {
        return Err(VerifyError::Chain);
    }
    let pv = statement.public_values().map_err(VerifyError::Statement)?;
    let shape = air.shape();
    if statement.shape() != Ok(shape) || air.rows() != shape.rows() {
        return Err(VerifyError::Statement(StatementError::WrongShape));
    }
    let proof = decode(proof, MAX_PROOF_BYTES, shape.rows())?;
    p3_uni_stark::verify(
        &config(&PARAMS, shape.air_id(), chain, &[0; PROVER_ENTROPY_BYTES]),
        air,
        &proof,
        &pv,
    )
    .map_err(|_| VerifyError::Invalid)
}
