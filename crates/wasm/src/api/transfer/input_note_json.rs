//! `InputNoteJson`: a note the transfer spends, `{ value, sk, blinding, path, tree }`,
//! `tree` the pool's tree its path climbs.

use serde::Deserialize;

use crate::api::path::PathStepJson;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InputNoteJson {
    pub value: String,
    pub sk: String,
    pub blinding: String,
    pub path: Vec<PathStepJson>,
    pub tree: u32,
}
