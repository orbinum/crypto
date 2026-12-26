//! `bytes`: `N` bytes from hex, with or without `0x`, refusing any other length. The
//! length is checked on the text before it is decoded, and the bytes are decoded in place,
//! so no copy of a secret is left in a freed buffer. An error never echoes the input: a
//! malformed secret does not reach a log.

use crate::api::error::{Error, Result};

pub fn bytes<const N: usize>(s: &str, what: &str) -> Result<[u8; N]> {
    let hex = s.strip_prefix("0x").unwrap_or(s);
    if hex.len() != 2 * N {
        return Err(Error(format!(
            "{what}: expected {N} bytes, got {}",
            hex.len() / 2
        )));
    }
    let mut out = [0u8; N];
    hex::decode_to_slice(hex, &mut out).map_err(|_| Error(format!("{what}: not hex")))?;
    Ok(out)
}
