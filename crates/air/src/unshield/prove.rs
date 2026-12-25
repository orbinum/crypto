//! `prove`: the wallet's entry point, for the chain whose genesis hash is `chain`
//! (the proof verifies on no other). It takes `entropy` from the operating
//! system's CSPRNG, which `prover_seeds` hedges with the statement and the witness
//! into the zero-knowledge masking; entropy of zeros is refused
//! (`ProveError::Entropy`), and so is a chain id of zeros (`ProveError::Chain`). The statement's kind picks the AIR.

use alloc::vec::Vec;

use super::air::UnshieldAir;
use super::layout::TRACE_ROWS;
use super::prove_error::ProveError;
use super::unshield_public::UnshieldPublic;
use super::unshield_witness::UnshieldWitness;
use super::witness_error::WitnessError;
use crate::common::proof::encode;
use crate::config::{config, prover_seeds, CHAIN_ID_BYTES, PARAMS, PROVER_ENTROPY_BYTES};

pub fn prove(
    w: &UnshieldWitness,
    chain: &[u8; CHAIN_ID_BYTES],
    entropy: &[u8; PROVER_ENTROPY_BYTES],
) -> Result<(UnshieldPublic, Vec<u8>), ProveError> {
    if *chain == [0; CHAIN_ID_BYTES] {
        return Err(ProveError::Chain);
    }
    let statement = w.statement().map_err(ProveError::Witness)?;
    let raw = w.raw().map_err(ProveError::Witness)?;
    let pv = statement
        .public_values()
        .map_err(|_| ProveError::Witness(WitnessError::AssetOutOfRange))?;
    let trace = raw.trace(TRACE_ROWS);
    let air_id = statement.kind().air_id();
    let seeds = prover_seeds(air_id, chain, &pv, &trace, entropy).ok_or(ProveError::Entropy)?;
    let proof = p3_uni_stark::prove(
        &config(&PARAMS, air_id, chain, &seeds),
        &UnshieldAir::of(statement.kind(), TRACE_ROWS),
        trace,
        &pv,
    )
    .map_err(|_| ProveError::Prover)?;
    Ok((statement, encode(&proof)?))
}
