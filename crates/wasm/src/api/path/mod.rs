//! A Merkle path as JSON: `[{ "sibling": hex, "right": bool }, …]`, leaf first.
//!
//! ```text
//! path_step_json   PathStepJson: one step of the path
//! steps            path: the steps as the primitives take them
//! ```

mod path_step_json;
mod steps;

pub use path_step_json::PathStepJson;
pub use steps::path;
