//! A tagged memo of an account's own channel: the node accepts its layout, and it opens
//! only as its own message, of its own channel, with every byte intact.

use orbinum_memo::layout::*;
use orbinum_memo::{account, tagged};

use crate::support::{note_of, root, CM};

#[test]
fn a_tagged_memo_opens_only_as_its_own_message() {
    let channel = account::self_channel(&root(1), 0);
    let memo = tagged::seal(&channel.message(3), &CM, &note_of(42));
    assert_eq!(memo.len(), TAGGED_LEN);
    assert_eq!(format_of(&memo), Some(Format::Tagged));
    assert_eq!(tagged::tag_of(&memo), Some(channel.message(3).tag));
    assert_eq!(
        tagged::open(&channel.message(3), &CM, &memo),
        Some(note_of(42))
    );
    assert_eq!(tagged::open(&channel.message(4), &CM, &memo), None);
    assert_eq!(
        tagged::open(&account::self_channel(&root(2), 0).message(3), &CM, &memo),
        None
    );
    for i in 0..memo.len() {
        let mut bad = memo;
        bad[i] ^= 1;
        assert_eq!(
            tagged::open(&channel.message(3), &CM, &bad),
            None,
            "byte {i}"
        );
    }
    assert_eq!(
        tagged::open(&channel.message(3), &CM, &memo[..TAGGED_LEN - 1]),
        None
    );
}
