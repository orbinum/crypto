//! `OutputNote`: a note created, to `owner`; value 0 pads a shape.

use orbinum_primitives::Digest;

#[derive(Clone, Debug)]
pub struct OutputNote {
    pub value: u128,
    pub owner: Digest,
    pub blinding: Digest,
}
