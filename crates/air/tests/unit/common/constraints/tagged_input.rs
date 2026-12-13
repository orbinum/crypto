//! `tagged_input`: under its selector a row's input must be `tag ‖ R`: a wrong tag,
//! a nonzero in the tag block, or a right half that is not the registers fails;
//! on an unselected row the same input is free.

use orbinum_air::common::constraints::tagged_input;
use orbinum_air::common::{concat, tag_block, Window, WIDTH};
use orbinum_primitives::{tags, DIGEST_ELEMS as DIGEST, F};
use p3_air::AirBuilder;
use p3_field::PrimeCharacteristicRing;
use p3_matrix::dense::RowMajorMatrix;

use crate::support::digest;
use crate::unit_support::{holds, matrix, selector, Eval};

const REG: usize = WIDTH;

struct Owner;

impl Eval for Owner {
    fn eval<AB: AirBuilder<F = F>>(&self, b: &mut AB, w: &Window<AB::Expr>) {
        tagged_input(b, w, 0, tags::OWNER, REG);
    }
}

fn trace(input: [F; WIDTH]) -> RowMajorMatrix<F> {
    let sk = digest(1);
    matrix(4, REG + DIGEST, |row, col| match col {
        c if c < WIDTH && row == 0 => input[c],
        c if c < WIDTH => F::from_u32(99),
        c => sk[c - REG],
    })
}

fn honest() -> [F; WIDTH] {
    concat(&tag_block(tags::OWNER), &digest(1))
}

#[test]
fn tag_and_registers_pass() {
    assert!(holds(Owner, &trace(honest()), &[], vec![selector(4, &[0])]));
}

#[test]
fn each_tampering_fails_where_selected() {
    for k in [0, 1, DIGEST - 1, DIGEST, WIDTH - 1] {
        let mut input = honest();
        input[k] += F::ONE;
        assert!(
            !holds(Owner, &trace(input), &[], vec![selector(4, &[0])]),
            "{k}"
        );
        assert!(
            holds(Owner, &trace(input), &[], vec![selector(4, &[])]),
            "{k}"
        );
    }
}
