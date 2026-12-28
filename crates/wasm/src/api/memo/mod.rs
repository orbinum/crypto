//! Memos across the boundary (D6). A channel travels as its `ck_0`, 32 bytes hex; a
//! note as `{ value, asset, blinding }`, value a decimal string and blinding a 48-byte
//! digest in hex. Every key that seals a note is bound to the note's commitment: a
//! sealer has the memo crate compute it from the note and its owner, an opener takes
//! the commitment of the leaf the memo came with. Opening returns `None` for a memo that
//! is not the caller's, the common case while scanning.
//!
//! ```text
//! note_json        NoteJson: a note as JSON
//! sealed           Sealed: a sealed handshake and the channel it opens
//! opened_json      OpenedJson: what the recipient of a handshake gets
//! sent_json        SentJson: what the sender of a handshake recovers
//! channel          a channel from its hex
//! note             a note plaintext from its JSON
//! note_cm          the commitment a note's keys are bound to
//! from_plaintext   a note plaintext as `NoteJson`
//! to_json          a value as JSON
//! memo_format      a memo's format
//! memo_tag         a tagged memo's tag
//! self_channel     the account's own channel
//! channel_tags     the tags of a window of a channel's messages
//! seal_tagged      a note sealed as message `n` of a channel
//! open_tagged      the note of message `n` of a channel
//! outgoing_tag     the tag of the account's `index`-th handshake
//! seal_handshake   a note sealed in a handshake to an `orbpq1` address
//! open_handshake   a handshake opened by its recipient
//! open_outgoing    a handshake recovered by its sender
//! ```

mod channel;
mod channel_tags;
mod from_plaintext;
mod memo_format;
mod memo_tag;
mod note;
mod note_cm;
mod note_json;
mod open_handshake;
mod open_outgoing;
mod open_tagged;
mod opened_json;
mod outgoing_tag;
mod seal_handshake;
mod seal_tagged;
mod sealed;
mod self_channel;
mod sent_json;
mod to_json;

pub use channel_tags::channel_tags;
pub use memo_format::memo_format;
pub use memo_tag::memo_tag;
pub use note_json::NoteJson;
pub use open_handshake::open_handshake;
pub use open_outgoing::open_outgoing;
pub use open_tagged::open_tagged;
pub use outgoing_tag::outgoing_tag;
pub use seal_handshake::seal_handshake;
pub use seal_tagged::seal_tagged;
pub use self_channel::self_channel;
