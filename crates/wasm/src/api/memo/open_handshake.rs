//! `open_handshake`: a handshake opened with the account's key, as `OpenedJson`;
//! `None` for a handshake to anyone else.

use orbinum_memo::handshake;

use super::from_plaintext::note_json;
use super::opened_json::OpenedJson;
use super::to_json::to_json;
use crate::api::error::Result;
use crate::api::keys::root;

pub fn open_handshake(
    root_bytes: &[u8],
    account_index: u32,
    memo: &[u8],
) -> Result<Option<String>> {
    let sk = root(root_bytes)?.kem_key(account_index);
    Ok(handshake::open(&sk, memo).map(|o| {
        to_json(&OpenedJson {
            channel: hex::encode(&o.channel.0),
            note: note_json(&o.note),
        })
    }))
}
