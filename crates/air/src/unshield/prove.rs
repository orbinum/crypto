//! `prove`: the wallet's entry point. It takes `entropy` from the operating
//! system's CSPRNG: it is the zero-knowledge masking. The statement's kind picks
//! the AIR.

use alloc::vec::Vec;

use super::air::UnshieldAir;
use super::layout::TRACE_ROWS;
use super::prove_error::ProveError;
use super::unshield_public::UnshieldPublic;
use super::unshield_witness::UnshieldWitness;
use super::witness_error::WitnessError;
use crate::common::proof::encode;
use crate::config::{config, PARAMS, PROVER_ENTROPY_BYTES};

pub fn prove(
    w: &UnshieldWitness,
    entropy: &[u8; PROVER_ENTROPY_BYTES],
) -> Result<(UnshieldPublic, Vec<u8>), ProveError> {
    let statement = w.statement().map_err(ProveError::Witness)?;
    let raw = w.raw().map_err(ProveError::Witness)?;
    let pv = statement
        .public_values()
        .map_err(|_| ProveError::Witness(WitnessError::AssetOutOfRange))?;
    let proof = p3_uni_stark::prove(
        &config(&PARAMS, entropy),
        &UnshieldAir::of(statement.kind(), TRACE_ROWS),
        raw.trace(TRACE_ROWS),
        &pv,
    )
    .map_err(|_| ProveError::Prover)?;
    Ok((statement, encode(&proof)?))
}
