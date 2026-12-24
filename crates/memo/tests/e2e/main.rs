//! The end-to-end tests of `orbinum-memo`: whole flows across layers.
//!
//! ```text
//! payment          a payment: the handshake the recipient opens, the tagged memos that
//!                  follow along the channel, the sender's recovery from its root
//! repeated_index   a repeated message index or encapsulation seed reuses no key
//! tagged           a tagged memo of an account's own channel opens only as its own message
//! tampering        a handshake with any byte changed is refused by both sides
//! vectors          `vectors/memo.json` still holds: every output the TypeScript side pins
//! support          fixtures (`../support`)
//! ```

#[path = "../support/mod.rs"]
mod support;

mod payment;
mod repeated_index;
mod tagged;
mod tampering;
mod vectors;
