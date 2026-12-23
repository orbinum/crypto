//! `merkle_root`: the root a leaf reaches through a path given as JSON (`path`).

use orbinum_primitives::merkle;

use crate::api::encoding::{digest, hex_digest, json};
use crate::api::error::{err, Result};
use crate::api::hash::hasher;
use crate::api::path::{path, PathStepJson};

pub fn merkle_root(leaf: &str, path_json: &str) -> Result<String> {
    let steps: Vec<PathStepJson> = json(path_json, "path")?;
    let r = merkle::root(hasher(), &digest(leaf, "leaf")?, &path(&steps)?)
        .map_err(|e| err("path", e))?;
    Ok(hex_digest(&r))
}
