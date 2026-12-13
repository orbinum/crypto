//! `OutputNoteJson`: a note the transfer creates, `{ value, owner, blinding }`.

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OutputNoteJson {
    pub value: String,
    pub owner: String,
    pub blinding: String,
}
