//! The memo of an open channel: `0x11 ‖ tag_n ‖ AEAD(mk_n, plaintext)`, the format byte
//! and the tag as additional data.
//!
//! ```text
//! seal     a note into message n's memo
//! tag_of   the tag a scanner looks up
//! open     a memo back into its note, when it is this message's
//! ```

mod open;
mod seal;
mod tag_of;

pub use open::open;
pub use seal::seal;
pub use tag_of::tag_of;
