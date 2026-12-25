//! `nullifier_input`: under its selector a row's input must be `[NF, POS, 0…] ‖ CM`:
//! a wrong tag, a position other than POS, a nonzero after it, or a right half that is
//! not the registers fails; on an unselected row the same input is free.

use orbinum_air::common::constraints::nullifier_input;
use orbinum_air::common::{concat, nullifier_block, Window, WIDTH};
use orbinum_primitives::{DIGEST_ELEMS as DIGEST, F};
use p3_air::AirBuilder;
use p3_field::PrimeCharacteristicRing;
use p3_matrix::dense::RowMajorMatrix;

use crate::support::digest;
use crate::unit_support::{holds, matrix, selector, Eval};

const POS: usize = WIDTH;
const CM: usize = POS + 1;

struct NullifierInput;

impl Eval for NullifierInput {
    fn eval<AB: AirBuilder<F = F>>(&self, b: &mut AB, w: &Window<AB::Expr>) {
        nullifier_input(b, w, 0, POS, CM);
    }
}

fn trace(input: [F; WIDTH], pos: u32) -> RowMajorMatrix<F> {
    let cm = digest(2);
    matrix(4, CM + DIGEST, |row, col| match col {
        c if c < WIDTH && row == 0 => input[c],
        c if c < WIDTH => F::from_u32(99),
        POS => F::from_u32(pos),
        c => cm[c - CM],
    })
}

fn honest() -> [F; WIDTH] {
    concat(&nullifier_block(6), &digest(2))
}

#[test]
fn tag_position_and_registers_pass() {
    assert!(holds(
        NullifierInput,
        &trace(honest(), 6),
        &[],
        vec![selector(4, &[0])]
    ));
}

#[test]
fn another_position_fails_where_selected() {
    let on = || vec![selector(4, &[0])];
    assert!(!holds(NullifierInput, &trace(honest(), 7), &[], on()));
    assert!(holds(
        NullifierInput,
        &trace(honest(), 7),
        &[],
        vec![selector(4, &[])]
    ));
}

#[test]
fn each_tampering_fails_where_selected() {
    for k in [0, 1, 2, DIGEST - 1, DIGEST, WIDTH - 1] {
        let mut input = honest();
        input[k] += F::ONE;
        assert!(
            !holds(
                NullifierInput,
                &trace(input, 6),
                &[],
                vec![selector(4, &[0])]
            ),
            "{k}"
        );
        assert!(
            holds(
                NullifierInput,
                &trace(input, 6),
                &[],
                vec![selector(4, &[])]
            ),
            "{k}"
        );
    }
}
