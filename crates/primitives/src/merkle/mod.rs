//! The pool's note tree: binary, depth 20, nodes `C(left, right)`.
//!
//! ```text
//! depth       TREE_DEPTH: the tree's depth, 20
//! path_step   PathStep: one level of an authentication path
//! step        one level up: the parent of a node and its sibling
//! root        the root a leaf reaches through a full-depth path
//! ```

mod depth;
mod path_step;
mod root;
mod step;

pub use depth::TREE_DEPTH;
pub use path_step::PathStep;
pub use root::root;
pub use step::step;
