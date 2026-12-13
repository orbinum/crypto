//! `view_key`: the account's view key in hex, from which its call accounts derive
//! (`call`).

use super::root::root;
use crate::api::encoding::hex_digest;
use crate::api::error::Result;

pub fn view_key(root_bytes: &[u8], account: u32) -> Result<String> {
    Ok(hex_digest(&root(root_bytes)?.view_key(account)))
}
