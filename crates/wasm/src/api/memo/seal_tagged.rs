//! `seal_tagged`: a note (`NoteJson`) to `owner` sealed as message `n` of a channel,
//! under a key bound to the note's commitment, which the memo crate computes from the
//! note and the owner (the recipient's, or the account's own on its self channel).
//! Refuses `n` below `FIRST_TAGGED`: message 0 of a channel is its handshake's.

use orbinum_memo::{tagged, FIRST_TAGGED};

use super::channel::channel;
use super::note::note;
use crate::api::encoding::digest;
use crate::api::error::{Error, Result};
use crate::api::hash::hasher;

pub fn seal_tagged(channel_hex: &str, n: u32, owner: &str, note_str: &str) -> Result<Vec<u8>> {
    if n < FIRST_TAGGED {
        return Err(Error(format!(
            "message {n}: tagged memos start at message {FIRST_TAGGED}"
        )));
    }
    let plain = note(note_str)?;
    let owner = digest(owner, "owner")?;
    let memo = tagged::seal(hasher(), &channel(channel_hex)?.message(n), &owner, &plain)
        .ok_or_else(|| Error("note: it has no commitment".into()))?;
    Ok(memo.to_vec())
}
