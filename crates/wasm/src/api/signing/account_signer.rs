//! `account_signer`: `{ publicKey, address, accountId }` of the account's ML-DSA-44
//! key, all hex: the key a signature carries or the chain stores, and the EVM address
//! and account it signs for when no other key is bound to it.

use crate::api::error::Result;
use crate::api::keys::root;

pub fn account_signer(root_bytes: &[u8], account: u32) -> Result<String> {
    let pk = root(root_bytes)?.signing_key(account).public_key();
    Ok(serde_json::json!({
        "publicKey": hex::encode(pk.as_bytes()),
        "address": hex::encode(pk.address()),
        "accountId": hex::encode(pk.account_id()),
    })
    .to_string())
}
