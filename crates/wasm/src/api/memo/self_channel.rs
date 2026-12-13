//! `self_channel`: the account's own channel (shields, change), as its `ck_0` in hex.

use orbinum_memo::account;

use crate::api::error::Result;
use crate::api::keys::root;

pub fn self_channel(root_bytes: &[u8], account_index: u32) -> Result<String> {
    Ok(hex::encode(
        account::self_channel(&root(root_bytes)?, account_index).0,
    ))
}
