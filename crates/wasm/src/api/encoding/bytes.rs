//! `bytes`: `N` bytes from hex, with or without `0x`, refusing any other length. The
//! length is checked on the text before it is decoded, so a caller cannot make the
//! decoder allocate for an input far longer than `N` bytes.

use crate::api::error::{err, Error, Result};

pub fn bytes<const N: usize>(s: &str, what: &str) -> Result<[u8; N]> {
    let hex = s.strip_prefix("0x").unwrap_or(s);
    if hex.len() > 2 * N {
        return Err(Error(format!(
            "{what}: expected {N} bytes, got {}",
            hex.len() / 2
        )));
    }
    let v = hex::decode(hex).map_err(|e| err(what, e))?;
    v.try_into()
        .map_err(|v: Vec<u8>| Error(format!("{what}: expected {N} bytes, got {}", v.len())))
}
