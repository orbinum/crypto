//! Unit tests of `tagged`.
//!
//! ```text
//! seal     the format byte, the tag, the note under its commitment; not message 0
//! tag_of   the tag of a tagged memo, nothing for anything else
//! open     the note of its own message, nothing for another or for message 0
//! ```

mod open;
mod seal;
mod tag_of;
