//! `open_handshake`: a handshake opened with the account's key, as `OpenedJson`,
//! `commitment` the commitment of the leaf it came with; `None` for a handshake to
//! anyone else, or not to that commitment.

use orbinum_memo::handshake;
use orbinum_primitives::DIGEST_BYTES;

use super::from_plaintext::note_json;
use super::opened_json::OpenedJson;
use super::to_json::to_json;
use crate::api::encoding::bytes;
use crate::api::error::Result;
use crate::api::keys::root;

pub fn open_handshake(
    root_bytes: &[u8],
    account_index: u32,
    commitment: &str,
    memo: &[u8],
) -> Result<Option<String>> {
    let cm = bytes::<DIGEST_BYTES>(commitment, "commitment")?;
    let sk = root(root_bytes)?.kem_key(account_index);
    Ok(handshake::open(&sk, &cm, memo).map(|o| {
        to_json(&OpenedJson {
            channel: hex::encode(&o.channel.0),
            note: note_json(&o.note),
        })
    }))
}
