//! `prove`: the wallet's entry point, as for the unshield: it takes `entropy` from
//! the operating system's CSPRNG, the zero-knowledge masking. The witness's shape
//! picks the AIR.

use alloc::vec::Vec;

use super::air::TransferAir;
use super::prove_error::ProveError;
use super::transfer_public::TransferPublic;
use super::transfer_witness::TransferWitness;
use super::witness_error::WitnessError;
use crate::common::proof::encode;
use crate::config::{config, PARAMS, PROVER_ENTROPY_BYTES};

pub fn prove(
    w: &TransferWitness,
    entropy: &[u8; PROVER_ENTROPY_BYTES],
) -> Result<(TransferPublic, Vec<u8>), ProveError> {
    let statement = w.statement().map_err(ProveError::Witness)?;
    let raw = w.raw().map_err(ProveError::Witness)?;
    let pv = statement
        .public_values()
        .map_err(|_| ProveError::Witness(WitnessError::AssetOutOfRange))?;
    let shape = raw.shape;
    let proof = p3_uni_stark::prove(
        &config(&PARAMS, entropy),
        &TransferAir::new(shape),
        raw.trace(shape.rows()),
        &pv,
    )
    .map_err(|_| ProveError::Prover)?;
    Ok((statement, encode(&proof)?))
}
