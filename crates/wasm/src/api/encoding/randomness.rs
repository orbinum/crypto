//! `randomness`: a signature's randomness, exactly `RANDOMNESS_BYTES` bytes and not all
//! zero. The wallet passes fresh random bytes (the hedged variant of FIPS 204); all zero
//! is what a failing random source returns, and would turn every signature
//! deterministic without anyone noticing, so it is refused here.

use orbinum_keys::signing::RANDOMNESS_BYTES;

use crate::api::error::{Error, Result};

pub fn randomness(r: &[u8]) -> Result<&[u8; RANDOMNESS_BYTES]> {
    let r: &[u8; RANDOMNESS_BYTES] = r.try_into().map_err(|_| {
        Error(format!(
            "randomness: expected {RANDOMNESS_BYTES} bytes, got {}",
            r.len()
        ))
    })?;
    if r.iter().all(|&b| b == 0) {
        return Err(Error(
            "randomness: all zero, the random source failed".into(),
        ));
    }
    Ok(r)
}
