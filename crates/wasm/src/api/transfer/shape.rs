//! `shape`: the shape of a transfer of `inputs` notes into `outputs`, refusing
//! anything but 2 → 2, 4 → 4 or 8 → 8.

use orbinum_air::transfer::Shape;

use crate::api::error::{Error, Result};

pub fn shape(inputs: usize, outputs: usize) -> Result<Shape> {
    Shape::of(inputs)
        .filter(|s| s.notes() == outputs)
        .ok_or_else(|| {
            Error(format!(
                "a transfer is 2 → 2, 4 → 4 or 8 → 8, not {inputs} → {outputs}"
            ))
        })
}
