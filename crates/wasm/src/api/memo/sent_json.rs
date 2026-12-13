//! `SentJson`: what `open_outgoing` returns, `{ channel, owner, note }`: the channel the
//! sender opened, the recipient's owner and the note it sent.

use serde::Serialize;

use super::note_json::NoteJson;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SentJson {
    pub channel: String,
    pub owner: String,
    pub note: NoteJson,
}
