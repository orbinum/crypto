//! `outgoing_tag`: the tag (hex) the account's `index`-th handshake carries for its
//! sender. The outgoing secret is wiped when it returns.

use orbinum_memo::{account, handshake};
use zeroize::Zeroizing;

use crate::api::error::Result;
use crate::api::keys::root;

pub fn outgoing_tag(root_bytes: &[u8], account_index: u32, index: u64) -> Result<String> {
    let out = Zeroizing::new(account::outgoing_secret(
        &root(root_bytes)?,
        account_index,
        index,
    ));
    Ok(hex::encode(handshake::outgoing_tag(&out)))
}
