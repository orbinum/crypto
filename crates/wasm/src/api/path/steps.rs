//! `path`: the steps of a Merkle path, leaf first, each sibling a digest. The file is
//! `steps` because a `path` inside `path` is clippy's `module_inception`.

use orbinum_primitives::merkle::PathStep;

use super::path_step_json::PathStepJson;
use crate::api::encoding::digest;
use crate::api::error::Result;

pub fn path(steps: &[PathStepJson]) -> Result<Vec<PathStep>> {
    steps
        .iter()
        .map(|s| {
            Ok(PathStep {
                sibling: digest(&s.sibling, "path sibling")?,
                right: s.right,
            })
        })
        .collect()
}
