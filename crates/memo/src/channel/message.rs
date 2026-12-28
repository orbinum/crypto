//! `Message`: message `index` of a chain: its key `mk_n`, which seals the note, and its
//! tag `tag_n`, which a scanner looks up. `ChainKey::message` and `ChainKey::messages`
//! set the index, which the tagged sealer and opener check against `FIRST_TAGGED`. All
//! three are wiped on drop.

use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::layout::TAG_LEN;

#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct Message {
    pub index: u32,
    pub key: [u8; 32],
    pub tag: [u8; TAG_LEN],
}
