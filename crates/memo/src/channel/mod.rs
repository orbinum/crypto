//! A hash-ratchet chain: message `n`'s key and tag are
//! `mk_n = kdf(MESSAGE_KEY, ck_n)`, `tag_n = kdf(MESSAGE_TAG, ck_n)[..16]`, and the chain
//! steps as `ck_{n+1} = kdf(CHAIN, ck_n)`. Knowing `ck_n` gives nothing about earlier
//! messages.
//!
//! ```text
//! message        Message: one message's key and tag
//! chain_key      ChainKey: the chain's start, and the messages it walks to
//! first_tagged   the first message a tagged memo may use: 0 is the handshake's
//! ```

mod chain_key;
mod first_tagged;
mod message;

pub use chain_key::ChainKey;
pub use first_tagged::FIRST_TAGGED;
pub use message::Message;
