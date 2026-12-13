//! Unit tests of `tagged`.
//!
//! ```text
//! seal     the format byte, the tag, then the note sealed with both as aad
//! tag_of   the tag of a tagged memo, nothing for anything else
//! open     the note of its own message, nothing for another
//! ```

mod open;
mod seal;
mod tag_of;
