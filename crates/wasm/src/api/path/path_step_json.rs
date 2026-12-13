//! `PathStepJson`: one step of a Merkle path, `{ "sibling": hex, "right": bool }`.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PathStepJson {
    pub sibling: String,
    pub right: bool,
}
