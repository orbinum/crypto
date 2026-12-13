//! `right_half_is`: under its selector a row's right half must be the 12 registers;
//! one element off fails, and the left half is free.

use orbinum_air::common::constraints::right_half_is;
use orbinum_air::common::{Window, WIDTH};
use orbinum_primitives::{DIGEST_ELEMS as DIGEST, F};
use p3_air::AirBuilder;
use p3_field::PrimeCharacteristicRing;
use p3_matrix::dense::RowMajorMatrix;

use crate::support::digest;
use crate::unit_support::{holds, matrix, selector, Eval};

const REG: usize = WIDTH;

struct Right;

impl Eval for Right {
    fn eval<AB: AirBuilder<F = F>>(&self, b: &mut AB, w: &Window<AB::Expr>) {
        right_half_is(b, w, 0, REG);
    }
}

fn trace(right: [F; DIGEST]) -> RowMajorMatrix<F> {
    let reg = digest(2);
    matrix(2, REG + DIGEST, |row, col| match col {
        c if c >= REG => reg[c - REG],
        c if c >= DIGEST => right[c - DIGEST],
        _ => F::from_u32(row as u32 + 40),
    })
}

#[test]
fn the_registers_as_right_half_pass() {
    assert!(holds(
        Right,
        &trace(digest(2)),
        &[],
        vec![selector(2, &[0, 1])]
    ));
}

#[test]
fn one_element_off_fails_where_selected() {
    let mut off = digest(2);
    off[0] += F::ONE;
    assert!(!holds(Right, &trace(off), &[], vec![selector(2, &[0])]));
    assert!(holds(Right, &trace(off), &[], vec![selector(2, &[])]));
}
