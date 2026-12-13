//! `open_outgoing`: the account's `index`-th handshake recovered by its sender, as
//! `SentJson`; `None` for a memo that is not that handshake.

use orbinum_memo::{account, handshake};

use super::from_plaintext::note_json;
use super::sent_json::SentJson;
use super::to_json::to_json;
use crate::api::error::Result;
use crate::api::keys::root;

pub fn open_outgoing(
    root_bytes: &[u8],
    account_index: u32,
    index: u64,
    memo: &[u8],
) -> Result<Option<String>> {
    let out = account::outgoing_secret(&root(root_bytes)?, account_index, index);
    let Some(sent) = handshake::open_outgoing(&out, memo) else {
        return Ok(None);
    };
    let Some(n) = handshake::open_sent_note(&sent, memo) else {
        return Ok(None);
    };
    Ok(Some(to_json(&SentJson {
        channel: hex::encode(&sent.channel.0),
        owner: hex::encode(sent.owner),
        note: note_json(&n),
    })))
}
