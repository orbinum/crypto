//! `call_account`: the 20-byte EVM address (hex) of a call digest.

use orbinum_primitives::call;

use crate::api::encoding::digest;
use crate::api::error::Result;

pub fn call_account(call_hex: &str) -> Result<String> {
    Ok(hex::encode(call::call_account(&digest(call_hex, "call")?)))
}
