//! `open_handshake`: a handshake opened with the account's key, as `OpenedJson`,
//! `commitment` the commitment of the leaf it came with; `None` for a handshake to
//! anyone else, not to that commitment, or whose note does not commit to that leaf under
//! the account's owner: the plaintext is only what its sealer wrote, so a note the leaf
//! does not hold is never returned as the account's.

use orbinum_memo::handshake;
use orbinum_primitives::{note, DIGEST_BYTES};

use super::from_plaintext::note_json;
use super::note_cm::note_cm;
use super::opened_json::OpenedJson;
use super::to_json::to_json;
use crate::api::encoding::bytes;
use crate::api::error::Result;
use crate::api::hash::hasher;
use crate::api::keys::root;

pub fn open_handshake(
    root_bytes: &[u8],
    account_index: u32,
    commitment: &str,
    memo: &[u8],
) -> Result<Option<String>> {
    let cm = bytes::<DIGEST_BYTES>(commitment, "commitment")?;
    let r = root(root_bytes)?;
    let owner = note::owner(hasher(), &r.spending_key(account_index));
    let Some(o) = handshake::open(&r.kem_key(account_index), &cm, memo) else {
        return Ok(None);
    };
    if note_cm(&o.note, &owner).ok() != Some(cm) {
        return Ok(None);
    }
    Ok(Some(to_json(&OpenedJson {
        channel: hex::encode(&o.channel.0),
        note: note_json(&o.note),
    })))
}
