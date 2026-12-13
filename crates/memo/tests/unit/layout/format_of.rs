//! `format_of` names a format only for its byte at its length: any other length, any
//! other first byte, and the empty memo are no format.

use orbinum_memo::layout::*;

#[test]
fn a_format_byte_at_its_length_is_that_format() {
    let mut tagged = [0u8; TAGGED_LEN];
    tagged[0] = FORMAT_TAGGED;
    assert_eq!(format_of(&tagged), Some(Format::Tagged));
    let mut handshake = [0u8; HANDSHAKE_LEN];
    handshake[0] = FORMAT_HANDSHAKE;
    assert_eq!(format_of(&handshake), Some(Format::Handshake));
}

#[test]
fn any_other_byte_or_length_is_no_format() {
    assert_eq!(format_of(&[]), None);
    assert_eq!(format_of(&[FORMAT_TAGGED; TAGGED_LEN + 1]), None);
    assert_eq!(format_of(&[FORMAT_TAGGED; TAGGED_LEN - 1]), None);
    assert_eq!(format_of(&[FORMAT_HANDSHAKE; HANDSHAKE_LEN - 1]), None);
    assert_eq!(format_of(&[FORMAT_HANDSHAKE; HANDSHAKE_LEN + 1]), None);
    assert_eq!(format_of(&[FORMAT_TAGGED; HANDSHAKE_LEN]), None);
    assert_eq!(format_of(&[FORMAT_HANDSHAKE; TAGGED_LEN]), None);
    for byte in [0x00, 0x10, 0x13, 0xff] {
        assert_eq!(format_of(&[byte; TAGGED_LEN]), None);
        assert_eq!(format_of(&[byte; HANDSHAKE_LEN]), None);
    }
}
