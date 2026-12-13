//! `entropy`: the prover's entropy, exactly `PROVER_ENTROPY_BYTES` bytes.

use orbinum_air::config::PROVER_ENTROPY_BYTES;

use crate::api::error::{Error, Result};

pub fn entropy(e: &[u8]) -> Result<&[u8; PROVER_ENTROPY_BYTES]> {
    e.try_into().map_err(|_| {
        Error(format!(
            "entropy: expected {PROVER_ENTROPY_BYTES} bytes, got {}",
            e.len()
        ))
    })
}
