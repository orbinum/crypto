//! `memo_format`: `"tagged"` or `"handshake"`, by a memo's format byte and length;
//! `None` for anything else.

use orbinum_memo::layout::{format_of, Format};

pub fn memo_format(memo: &[u8]) -> Option<String> {
    format_of(memo).map(|f| match f {
        Format::Tagged => "tagged".into(),
        Format::Handshake => "handshake".into(),
    })
}
