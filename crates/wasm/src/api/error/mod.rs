//! An error crossing to JS as its message.
//!
//! ```text
//! message   Error: the message a JS `Error` carries
//! result    Result: a result whose error is `Error`
//! err       the constructor every conversion uses
//! ```

mod err;
mod message;
mod result;

pub use err::err;
pub use message::Error;
pub use result::Result;
