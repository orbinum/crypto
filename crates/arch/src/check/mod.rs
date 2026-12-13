//! Every rule over one crate.
//!
//! ```text
//! check_crate   the violations of a crate directory, by every rule and its policy
//! ```

mod check_crate;

pub use check_crate::check_crate;
