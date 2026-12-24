//! `tag_of` reads bytes 1..17 of a tagged memo, and nothing of a memo of another format
//! or length.

use orbinum_memo::layout::*;
use orbinum_memo::{tagged, ChainKey};

use crate::support::{note_of, CM};

#[test]
fn it_reads_the_tag_of_a_tagged_memo() {
    let message = ChainKey::open(&[4u8; 32]).message(0);
    let memo = tagged::seal(&message, &CM, &note_of(1));
    assert_eq!(tagged::tag_of(&memo), Some(message.tag));
}

#[test]
fn anything_else_has_no_tag() {
    let memo = tagged::seal(&ChainKey::open(&[4u8; 32]).message(0), &CM, &note_of(1));
    let mut other = memo;
    other[0] = FORMAT_HANDSHAKE;
    assert_eq!(tagged::tag_of(&other), None);
    assert_eq!(tagged::tag_of(&memo[..TAGGED_LEN - 1]), None);
    let mut longer = memo.to_vec();
    longer.push(0);
    assert_eq!(tagged::tag_of(&longer), None);
    assert_eq!(tagged::tag_of(&[]), None);
    assert_eq!(tagged::tag_of(&[FORMAT_TAGGED; HANDSHAKE_LEN]), None);
}
