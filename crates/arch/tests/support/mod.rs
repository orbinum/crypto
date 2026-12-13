//! Fixtures shared by the tests.
//!
//! ```text
//! sl          the two slashes of a line comment, for fixtures that hold one
//! temp_tree   a fresh temporary directory holding the given files
//! ```

mod sl;
mod temp_tree;

pub use sl::SL;
pub use temp_tree::temp_tree;
