//! `tag_of` reads bytes 1..17 of a tagged memo, and nothing of a memo of another format
//! or length.

use orbinum_memo::layout::*;
use orbinum_memo::{tagged, ChainKey};

use crate::support::{bundle, hasher, note_of, root};

#[test]
fn it_reads_the_tag_of_a_tagged_memo() {
    let message = ChainKey::open(&[4u8; 32]).message(1);
    let owner = bundle(&root(1), 0).owner;
    let memo = tagged::seal(hasher(), &message, &owner, &note_of(1)).unwrap();
    assert_eq!(tagged::tag_of(&memo), Some(message.tag));
}

#[test]
fn anything_else_has_no_tag() {
    let message = ChainKey::open(&[4u8; 32]).message(1);
    let owner = bundle(&root(1), 0).owner;
    let memo = tagged::seal(hasher(), &message, &owner, &note_of(1)).unwrap();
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
