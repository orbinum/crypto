//! `call_digest`: the digest (hex) of call account `index` of a view key.

use orbinum_primitives::{call, Hasher};

use crate::api::encoding::{digest, hex_digest};
use crate::api::error::{err, Result};

pub fn call_digest(view: &str, index: u32) -> Result<String> {
    let d = call::call_digest(&Hasher::new(), &digest(view, "view")?, index)
        .map_err(|e| err("call index", e))?;
    Ok(hex_digest(&d))
}
