//! `OpenedJson`: what `open_handshake` returns, `{ channel, note }`: the channel the
//! handshake opened and its note.

use serde::Serialize;

use super::note_json::NoteJson;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenedJson {
    pub channel: String,
    pub note: NoteJson,
}
