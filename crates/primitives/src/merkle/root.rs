//! `root`: the root a leaf reaches through a full-depth path, refusing a path
//! without `TREE_DEPTH` levels (`Error::WrongPathLength`).

use super::depth::TREE_DEPTH;
use super::path_step::PathStep;
use super::step::step;
use crate::digest::Digest;
use crate::error::Error;
use crate::hasher::Hasher;

pub fn root(h: &Hasher, leaf: &Digest, path: &[PathStep]) -> Result<Digest, Error> {
    if path.len() != TREE_DEPTH {
        return Err(Error::WrongPathLength);
    }
    Ok(path.iter().fold(*leaf, |cur, s| step(h, &cur, s)))
}
