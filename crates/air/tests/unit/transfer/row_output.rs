//! `row_output`: the common `row_output` at the shape's width.

use orbinum_air::transfer::{row_output, Shape};

use crate::support::transfer::full;

#[test]
fn it_reads_at_the_shapes_width() {
    for shape in Shape::ALL {
        let t = full(shape).raw().unwrap().trace(shape.rows());
        for p in [0, shape.perm_out(0), shape.rows() / 2 - 1] {
            assert_eq!(
                row_output(&t, shape, p),
                orbinum_air::common::row_output(&t, shape.num_cols(), p)
            );
        }
    }
}
