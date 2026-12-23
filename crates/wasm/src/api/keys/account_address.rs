//! `account_address`: `{ owner, address, bundle }` of the account, `bundle` being the
//! hex a payer checks against `address`.

use orbinum_keys::address::Bundle;
use orbinum_primitives::note;

use super::root::root;
use crate::api::encoding::hex_digest;
use crate::api::error::Result;
use crate::api::hash::hasher;

pub fn account_address(root_bytes: &[u8], account: u32) -> Result<String> {
    let r = root(root_bytes)?;
    let owner = note::owner(hasher(), &r.spending_key(account));
    let bundle = Bundle {
        owner,
        kem: r.kem_key(account).public_key(),
    };
    Ok(serde_json::json!({
        "owner": hex_digest(&owner),
        "address": bundle.address().encode(),
        "bundle": hex::encode(bundle.to_bytes()),
    })
    .to_string())
}
