//! `prove`: the wallet's entry point, as for the unshield: for the chain whose
//! genesis hash is `chain`, it takes `entropy` from
//! the operating system's CSPRNG, which `prover_seeds` hedges with the statement
//! and the witness into the zero-knowledge masking; entropy of zeros is refused
//! (`ProveError::Entropy`), and so is a chain id of zeros (`ProveError::Chain`). The witness's shape picks the AIR.

use alloc::vec::Vec;

use super::air::TransferAir;
use super::prove_error::ProveError;
use super::transfer_public::TransferPublic;
use super::transfer_witness::TransferWitness;
use super::witness_error::WitnessError;
use crate::common::proof::encode;
use crate::config::{config, prover_seeds, CHAIN_ID_BYTES, PARAMS, PROVER_ENTROPY_BYTES};

pub fn prove(
    w: &TransferWitness,
    chain: &[u8; CHAIN_ID_BYTES],
    entropy: &[u8; PROVER_ENTROPY_BYTES],
) -> Result<(TransferPublic, Vec<u8>), ProveError> {
    if *chain == [0; CHAIN_ID_BYTES] {
        return Err(ProveError::Chain);
    }
    let statement = w.statement().map_err(ProveError::Witness)?;
    let raw = w.raw().map_err(ProveError::Witness)?;
    let pv = statement
        .public_values()
        .map_err(|_| ProveError::Witness(WitnessError::AssetOutOfRange))?;
    let shape = raw.shape;
    let trace = raw.trace(shape.rows());
    let seeds =
        prover_seeds(shape.air_id(), chain, &pv, &trace, entropy).ok_or(ProveError::Entropy)?;
    let proof = p3_uni_stark::prove(
        &config(&PARAMS, shape.air_id(), chain, &seeds),
        &TransferAir::new(shape),
        trace,
        &pv,
    )
    .map_err(|_| ProveError::Prover)?;
    Ok((statement, encode(&proof)?))
}
