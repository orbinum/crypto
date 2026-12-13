//! A proof's bytes reshaped the way a prover could: decoded, one part changed, encoded
//! again, so the bytes keep their size and height and only the shape is wrong.
//!
//! ```text
//! reshaped        the bytes of a proof with one change applied
//! shape_change    ShapeChange: one change of a proof's shape, by name
//! shape_changes   every change of shape a prover controls
//! ```

mod reshaped;
mod shape_change;
mod shape_changes;

pub use reshaped::reshaped;
pub use shape_changes::shape_changes;
