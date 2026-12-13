//! `spending_key`: the account's spending key, a digest in hex.

use super::root::root;
use crate::api::encoding::hex_digest;
use crate::api::error::Result;

pub fn spending_key(root_bytes: &[u8], account: u32) -> Result<String> {
    Ok(hex_digest(&root(root_bytes)?.spending_key(account)))
}
