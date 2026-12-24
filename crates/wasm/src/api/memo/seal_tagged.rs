//! `seal_tagged`: a note (`NoteJson`) to `owner` sealed as message `n` of a channel,
//! under a key bound to the note's commitment, computed here from the note and the
//! owner (the recipient's, or the account's own on its self channel). Refuses `n` below
//! `FIRST_TAGGED`: message 0 of a channel is its handshake's.

use orbinum_memo::{tagged, FIRST_TAGGED};

use super::channel::channel;
use super::note::note;
use super::note_cm::note_cm;
use crate::api::encoding::digest;
use crate::api::error::{Error, Result};

pub fn seal_tagged(channel_hex: &str, n: u32, owner: &str, note_str: &str) -> Result<Vec<u8>> {
    if n < FIRST_TAGGED {
        return Err(Error(format!(
            "message {n}: tagged memos start at message {FIRST_TAGGED}"
        )));
    }
    let plain = note(note_str)?;
    let cm = note_cm(&plain, &digest(owner, "owner")?)?;
    Ok(tagged::seal(&channel(channel_hex)?.message(n), &cm, &plain).to_vec())
}
