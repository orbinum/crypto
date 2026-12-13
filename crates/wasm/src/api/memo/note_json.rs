//! `NoteJson`: a note as JSON, `{ value, asset, blinding }`, value a decimal string and
//! blinding a 48-byte digest in hex.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NoteJson {
    pub value: String,
    pub asset: u32,
    pub blinding: String,
}
