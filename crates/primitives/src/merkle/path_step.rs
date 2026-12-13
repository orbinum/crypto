//! `PathStep`: one level of an authentication path; `right` means the current
//! node is the right child, so the sibling goes on the left.

use crate::digest::Digest;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PathStep {
    pub sibling: Digest,
    pub right: bool,
}
