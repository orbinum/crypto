//! `Message`: message `n` of a chain: its key `mk_n`, which seals the note, and its tag
//! `tag_n`, which a scanner looks up. Both are wiped on drop.

use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::layout::TAG_LEN;

#[derive(Clone, PartialEq, Eq, Zeroize, ZeroizeOnDrop)]
pub struct Message {
    pub key: [u8; 32],
    pub tag: [u8; TAG_LEN],
}
