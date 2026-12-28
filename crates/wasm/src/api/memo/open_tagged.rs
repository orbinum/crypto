//! `open_tagged`: the note (`NoteJson`) of a memo sealed as message `n` of a channel,
//! `commitment` the commitment of the leaf the memo came with; `None` for message 0 (a
//! handshake's), and for a memo that is not that message's, or not that commitment's. A channel key names no owner, so the
//! note is only what its sealer wrote: the caller recomputes the commitment from it and
//! the owner it expects (`noteCommitment`) before it counts the note as paid or held.

use orbinum_memo::tagged;
use orbinum_primitives::DIGEST_BYTES;

use super::channel::channel;
use super::from_plaintext::note_json;
use super::to_json::to_json;
use crate::api::encoding::bytes;
use crate::api::error::Result;

pub fn open_tagged(
    channel_hex: &str,
    n: u32,
    commitment: &str,
    memo: &[u8],
) -> Result<Option<String>> {
    let cm = bytes::<DIGEST_BYTES>(commitment, "commitment")?;
    Ok(tagged::open(&channel(channel_hex)?.message(n), &cm, memo).map(|n| to_json(&note_json(&n))))
}
