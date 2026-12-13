//! An unshield witness against the plain AIR, at `MIN_ROWS`.
//!
//! ```text
//! check            every constraint over a field-form witness and public values
//! assert_ok        an honest witness satisfies the AIR, its statement and field form agree
//! assert_rejected  a malicious witness breaks a constraint
//! ```

mod assert_ok;
mod assert_rejected;
mod check;

pub use assert_ok::assert_ok;
pub use assert_rejected::assert_rejected;
pub use check::check;
