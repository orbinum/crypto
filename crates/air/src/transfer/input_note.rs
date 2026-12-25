//! `InputNote`: a note being spent; value 0 makes it a dummy, whose other fields
//! are free. A dummy's nullifier comes from its key and blinding as a real
//! input's does: a wallet draws both at random. `tree`: the index of the pool's tree
//! `path` climbs; a dummy takes the first real input's, since its root is that input's.

use alloc::vec::Vec;

use orbinum_primitives::merkle::PathStep;
use orbinum_primitives::Digest;

#[derive(Clone, Debug)]
pub struct InputNote {
    pub value: u128,
    pub sk: Digest,
    pub blinding: Digest,
    pub path: Vec<PathStep>,
    pub tree: u32,
}
