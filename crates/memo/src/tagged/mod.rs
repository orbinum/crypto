//! The memo of an open channel: `0x11 ‖ tag_n ‖ AEAD(note_key(mk_n, cm), plaintext)`,
//! the format byte and the tag as additional data, the key bound to the note's
//! commitment. Both the sealer and the opener refuse a message below `FIRST_TAGGED`:
//! message 0 of every channel is its handshake's.
//!
//! ```text
//! seal     a note to an owner into message n's memo, under the commitment it computes
//! tag_of   the tag a scanner looks up
//! open     a memo back into its note, when it is this message's and this leaf's
//! ```

mod open;
mod seal;
mod tag_of;

pub use open::open;
pub use seal::seal;
pub use tag_of::tag_of;
