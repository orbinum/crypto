//! `chaining`: under `right` the next row's right half is this row's output,
//! under `left` its left half.

use orbinum_primitives::{DIGEST_ELEMS as DIGEST, F};
use p3_air::AirBuilder;

use crate::common::window::Window;

pub fn chaining<AB: AirBuilder<F = F>>(
    b: &mut AB,
    w: &Window<AB::Expr>,
    right: usize,
    left: usize,
) {
    for k in 0..DIGEST {
        b.when(w.per[right].clone())
            .assert_eq(Window::input(&w.next, DIGEST + k), w.output(k));
        b.when(w.per[left].clone())
            .assert_eq(Window::input(&w.next, k), w.output(k));
    }
}
