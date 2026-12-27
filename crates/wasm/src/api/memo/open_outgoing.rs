//! `open_outgoing`: the account's `index`-th handshake recovered by its sender, as
//! `SentJson`, `commitment` the commitment of the leaf it came with; `None` for a memo
//! that is not that handshake, not that commitment's, or whose note does not commit to
//! that leaf under the recorded recipient owner. The outgoing secret is wiped when it
//! returns.

use orbinum_memo::{account, handshake};
use orbinum_primitives::{digest_from_bytes, DIGEST_BYTES};
use zeroize::Zeroizing;

use super::from_plaintext::note_json;
use super::note_cm::note_cm;
use super::sent_json::SentJson;
use super::to_json::to_json;
use crate::api::encoding::bytes;
use crate::api::error::Result;
use crate::api::keys::root;

pub fn open_outgoing(
    root_bytes: &[u8],
    account_index: u32,
    index: u64,
    commitment: &str,
    memo: &[u8],
) -> Result<Option<String>> {
    let cm = bytes::<DIGEST_BYTES>(commitment, "commitment")?;
    let out = Zeroizing::new(account::outgoing_secret(
        &root(root_bytes)?,
        account_index,
        index,
    ));
    let Some(sent) = handshake::open_outgoing(&out, &cm, memo) else {
        return Ok(None);
    };
    let Some(n) = handshake::open_sent_note(&sent, &cm, memo) else {
        return Ok(None);
    };
    let Ok(owner) = digest_from_bytes(&sent.owner) else {
        return Ok(None);
    };
    if note_cm(&n, &owner).ok() != Some(cm) {
        return Ok(None);
    }
    Ok(Some(to_json(&SentJson {
        channel: hex::encode(&sent.channel.0),
        owner: hex::encode(sent.owner),
        note: note_json(&n),
    })))
}
