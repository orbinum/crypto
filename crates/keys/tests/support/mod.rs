//! Fixtures shared by the unit and the end-to-end tests.
//!
//! ```text
//! bundle    the bundle of a root's account
//! draft11   the X-Wing draft-11 test vectors
//! join      hex lines decoded into their bytes
//! ```

mod bundle;
mod draft11;
mod join;

pub use bundle::bundle;
pub use draft11::VECTORS;
pub use join::join;
