//! `encode`: a proof's postcard bytes; a proof that does not serialize is
//! `ProveError::Prover`.

use alloc::vec::Vec;

use super::prove_error::ProveError;
use crate::config::Proof;

pub fn encode<W>(proof: &Proof) -> Result<Vec<u8>, ProveError<W>> {
    postcard::to_allocvec(proof).map_err(|_| ProveError::Prover)
}
