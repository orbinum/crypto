//! `FIRST_TAGGED`: the first message of a channel a tagged memo may use. Message 0
//! belongs to the handshake that opens a channel, so a tagged memo sealed as message 0
//! would reuse its key under the zero nonce with other additional data; `tagged::seal`
//! and `tagged::open` refuse a message below it. The self channel has no handshake but
//! keeps the rule, so every channel numbers its tagged memos alike.

pub const FIRST_TAGGED: u32 = 1;
