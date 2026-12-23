//! `bound_output`: `{ blinding, hidden }` of the account's `index`-th bound output, the
//! note the chain mints for an action.

use orbinum_primitives::note;

use super::root::root;
use crate::api::encoding::hex_digest;
use crate::api::error::Result;
use crate::api::hash::hasher;

pub fn bound_output(root_bytes: &[u8], account: u32, index: u64) -> Result<String> {
    let r = root(root_bytes)?;
    let h = hasher();
    let owner = note::owner(h, &r.spending_key(account));
    let blinding = r.bound_blinding(account, index);
    Ok(serde_json::json!({
        "blinding": hex_digest(&blinding),
        "hidden": hex_digest(&note::hidden_owner(h, &owner, &blinding)),
    })
    .to_string())
}
