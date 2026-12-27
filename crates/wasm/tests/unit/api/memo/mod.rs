//! Unit tests of `memo`.
//!
//! ```text
//! note_json        a note's JSON: `value`, `asset`, `blinding`, nothing else
//! channel          a channel as its `ck_0`, and one of the wrong length refused
//! note             a note's fields refused by name, and one the pool could not hold
//! note_cm          the commitment a sealed memo is bound to: the note's, to its owner
//! from_plaintext   an opened note as decimal value, asset and hex blinding
//! to_json          compact JSON, its fields in order
//! memo_format      tagged, handshake, or nothing
//! memo_tag         a tagged memo's tag, nothing for anything else
//! self_channel     the account's own channel, from its root
//! channel_tags     the channel's tags, at most 4096 at a time
//! seal_tagged      the memo crate's tagged memo
//! open_tagged      its note at its own index only
//! outgoing_tag     the tag a handshake carries for its sender
//! seal_handshake   the memo crate's handshake, and a bundle or address refused
//! open_handshake   the recipient's opening, nothing for anyone else
//! open_outgoing    the sender's recovery, nothing at another index
//! forged_handshake a handshake whose note does not commit to its leaf, for both openers
//! ```

mod channel;
mod channel_tags;
mod forged_handshake;
mod from_plaintext;
mod memo_format;
mod memo_tag;
mod note;
mod note_cm;
mod note_json;
mod open_handshake;
mod open_outgoing;
mod open_tagged;
mod outgoing_tag;
mod seal_handshake;
mod seal_tagged;
mod self_channel;
mod to_json;
