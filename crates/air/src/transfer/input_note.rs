//! `InputNote`: a note being spent; value 0 makes it a dummy, whose other fields
//! are free.

use alloc::vec::Vec;

use orbinum_primitives::merkle::PathStep;
use orbinum_primitives::Digest;

#[derive(Clone, Debug)]
pub struct InputNote {
    pub value: u128,
    pub sk: Digest,
    pub blinding: Digest,
    pub path: Vec<PathStep>,
}
