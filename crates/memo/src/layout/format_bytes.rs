//! The first byte of a memo, its format: `FORMAT_TAGGED` (`0x11`) for the memo of an
//! open channel, `FORMAT_HANDSHAKE` (`0x12`) for the memo that opens one.

pub const FORMAT_TAGGED: u8 = 0x11;
pub const FORMAT_HANDSHAKE: u8 = 0x12;
