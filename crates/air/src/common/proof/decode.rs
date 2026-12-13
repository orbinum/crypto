//! `decode`: the runtime's checks before any STARK work. Plonky3 takes the trace
//! height from the proof, but the parameters' soundness and the periodic schedule
//! hold for exactly `rows`; under ZK the committed trace is one bit taller.

use super::verify_error::VerifyError;
use crate::config::Proof;

pub fn decode<S>(bytes: &[u8], max: usize, rows: usize) -> Result<Proof, VerifyError<S>> {
    if bytes.len() > max {
        return Err(VerifyError::TooLarge);
    }
    let (proof, rest): (Proof, &[u8]) =
        postcard::take_from_bytes(bytes).map_err(|_| VerifyError::Malformed)?;
    if !rest.is_empty() {
        return Err(VerifyError::Malformed);
    }
    if proof.degree_bits != rows.trailing_zeros() as usize + 1 {
        return Err(VerifyError::WrongHeight);
    }
    Ok(proof)
}
