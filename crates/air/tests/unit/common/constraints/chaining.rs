//! `chaining`: under `right` the next row's right half is this row's output, under
//! `left` its left half; either half different from the output fails, and the other
//! half is left free.

use orbinum_air::common::constraints::chaining;
use orbinum_air::common::{Window, OUT};
use orbinum_primitives::{DIGEST_ELEMS as DIGEST, F};
use p3_air::AirBuilder;
use p3_field::PrimeCharacteristicRing;
use p3_matrix::dense::RowMajorMatrix;

use crate::support::digest;
use crate::unit_support::{holds, matrix, selector, Eval};

struct Chain;

impl Eval for Chain {
    fn eval<AB: AirBuilder<F = F>>(&self, b: &mut AB, w: &Window<AB::Expr>) {
        chaining(b, w, 0, 1);
    }
}

fn trace(left: [F; DIGEST], right: [F; DIGEST]) -> RowMajorMatrix<F> {
    let out = digest(9);
    matrix(2, OUT + DIGEST, |row, col| match (row, col) {
        (0, c) if c >= OUT => out[c - OUT],
        (1, c) if c < DIGEST => left[c],
        (1, c) if c < 2 * DIGEST => right[c - DIGEST],
        _ => F::ZERO,
    })
}

#[test]
fn the_output_carries_into_the_half_selected() {
    let (out, other) = (digest(9), digest(1));
    let into_right = vec![selector(2, &[0]), selector(2, &[])];
    let into_left = vec![selector(2, &[]), selector(2, &[0])];
    assert!(holds(Chain, &trace(other, out), &[], into_right.clone()));
    assert!(holds(Chain, &trace(out, other), &[], into_left.clone()));
    assert!(!holds(Chain, &trace(out, other), &[], into_right));
    assert!(!holds(Chain, &trace(other, out), &[], into_left));
}

#[test]
fn one_element_off_fails() {
    let mut off = digest(9);
    off[DIGEST - 1] += F::ONE;
    assert!(!holds(
        Chain,
        &trace(digest(1), off),
        &[],
        vec![selector(2, &[0]), selector(2, &[])]
    ));
}
