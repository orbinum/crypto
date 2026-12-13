//! A transfer witness against its AIR, at the shape's height.
//!
//! ```text
//! radix           R: 2^26, one limb
//! check           every constraint over a field-form witness and public values
//! assert_ok       an honest witness, and its statement, satisfy the AIR
//! assert_rejected a malicious witness breaks a constraint
//! ```

mod assert_ok;
mod assert_rejected;
mod check;
mod radix;

pub use assert_ok::assert_ok;
pub use assert_rejected::assert_rejected;
pub use check::check;
pub use radix::R;
