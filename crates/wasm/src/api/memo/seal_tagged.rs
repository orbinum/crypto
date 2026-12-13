//! `seal_tagged`: a note (`NoteJson`) sealed as message `n` of a channel. Refuses `n`
//! below `FIRST_TAGGED`: message 0 of a channel is its handshake's, and sealing it again
//! would reuse that key under the zero nonce.

use orbinum_memo::{tagged, FIRST_TAGGED};

use super::channel::channel;
use super::note::note;
use crate::api::error::{Error, Result};

pub fn seal_tagged(channel_hex: &str, n: u32, note_str: &str) -> Result<Vec<u8>> {
    if n < FIRST_TAGGED {
        return Err(Error(format!(
            "message {n}: tagged memos start at message {FIRST_TAGGED}"
        )));
    }
    Ok(tagged::seal(&channel(channel_hex)?.message(n), &note(note_str)?).to_vec())
}
