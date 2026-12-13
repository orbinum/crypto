//! `channel`: a channel from its `ck_0`, 32 bytes in hex.

use orbinum_memo::ChainKey;

use crate::api::encoding::bytes32;
use crate::api::error::Result;

pub fn channel(hex_ck: &str) -> Result<ChainKey> {
    Ok(ChainKey(bytes32(hex_ck, "channel")?))
}
