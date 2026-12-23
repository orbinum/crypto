//! `view_key`: the account's view key in hex, from which its call accounts derive
//! (`call`).

use orbinum_primitives::call;

use super::root::root;
use crate::api::encoding::hex_digest;
use crate::api::error::Result;
use crate::api::hash::hasher;

pub fn view_key(root_bytes: &[u8], account: u32) -> Result<String> {
    let sk = root(root_bytes)?.spending_key(account);
    Ok(hex_digest(&call::view_key(hasher(), &sk)))
}
