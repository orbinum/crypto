//! A tagged memo of an account's own channel: the node accepts its layout, and it opens
//! only as its own message, of its own channel, under its note's commitment, with every
//! byte intact.

use orbinum_memo::layout::*;
use orbinum_memo::{account, tagged};

use crate::support::{bundle, cm, hasher, note_of, root};

#[test]
fn a_tagged_memo_opens_only_as_its_own_message() {
    let channel = account::self_channel(&root(1), 0);
    let owner = bundle(&root(1), 0).owner;
    let leaf = cm(&owner, &note_of(42));
    let memo = tagged::seal(hasher(), &channel.message(3), &owner, &note_of(42)).unwrap();
    assert_eq!(memo.len(), TAGGED_LEN);
    assert_eq!(format_of(&memo), Some(Format::Tagged));
    assert_eq!(tagged::tag_of(&memo), Some(channel.message(3).tag));
    assert_eq!(
        tagged::open(&channel.message(3), &leaf, &memo),
        Some(note_of(42))
    );
    assert_eq!(tagged::open(&channel.message(4), &leaf, &memo), None);
    assert_eq!(
        tagged::open(&account::self_channel(&root(2), 0).message(3), &leaf, &memo),
        None
    );
    for i in 0..memo.len() {
        let mut bad = memo;
        bad[i] ^= 1;
        assert_eq!(
            tagged::open(&channel.message(3), &leaf, &bad),
            None,
            "byte {i}"
        );
    }
    assert_eq!(
        tagged::open(&channel.message(3), &leaf, &memo[..TAGGED_LEN - 1]),
        None
    );
}
