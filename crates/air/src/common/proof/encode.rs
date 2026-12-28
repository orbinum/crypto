//! `encode`: a proof's bytes (`wire`); a proof that does not serialize is
//! `ProveError::Prover`.

use alloc::vec::Vec;

use super::prove_error::ProveError;
use super::wire::to_bytes;
use crate::config::Proof;

pub fn encode<W>(proof: &Proof) -> Result<Vec<u8>, ProveError<W>> {
    to_bytes(proof).map_err(|_| ProveError::Prover)
}
