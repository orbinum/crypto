//! `format_of`: a memo's format, when its first byte names one and its length is the
//! one that format fixes; `None` for anything else.

use super::format::Format;
use super::format_bytes::{FORMAT_HANDSHAKE, FORMAT_TAGGED};
use super::lengths::{HANDSHAKE_LEN, TAGGED_LEN};

pub fn format_of(memo: &[u8]) -> Option<Format> {
    match (memo.first(), memo.len()) {
        (Some(&FORMAT_TAGGED), TAGGED_LEN) => Some(Format::Tagged),
        (Some(&FORMAT_HANDSHAKE), HANDSHAKE_LEN) => Some(Format::Handshake),
        _ => None,
    }
}
