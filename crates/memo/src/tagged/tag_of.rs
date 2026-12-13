//! `tag_of`: the tag of a tagged memo, the one a scanner looks up; `None` for anything
//! that is not a tagged memo.

use crate::layout::{FORMAT_TAGGED, TAGGED_LEN, TAG_LEN};

pub fn tag_of(memo: &[u8]) -> Option<[u8; TAG_LEN]> {
    if memo.len() != TAGGED_LEN || memo[0] != FORMAT_TAGGED {
        return None;
    }
    memo[1..1 + TAG_LEN].try_into().ok()
}
