//! `memo_tag`: the tag of a tagged memo in hex; `None` for anything else.

use orbinum_memo::tagged;

pub fn memo_tag(memo: &[u8]) -> Option<String> {
    tagged::tag_of(memo).map(hex::encode)
}
