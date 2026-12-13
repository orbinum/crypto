//! `open_tagged`: the note (`NoteJson`) of a memo sealed as message `n` of a channel;
//! `None` for a memo that is not that message.

use orbinum_memo::tagged;

use super::channel::channel;
use super::from_plaintext::note_json;
use super::to_json::to_json;
use crate::api::error::Result;

pub fn open_tagged(channel_hex: &str, n: u32, memo: &[u8]) -> Result<Option<String>> {
    Ok(tagged::open(&channel(channel_hex)?.message(n), memo).map(|n| to_json(&note_json(&n))))
}
