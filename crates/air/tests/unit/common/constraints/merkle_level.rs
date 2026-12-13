//! `merkle_level`: under its selector the next row's input is `(cur, SIB)` when the
//! next `BIT` is 0 and `(SIB, cur)` when it is 1, `merkle_input` of the blocks; the
//! halves in the other order fail; and `BIT` is boolean on every row, selected or
//! not.

use orbinum_air::common::constraints::merkle_level;
use orbinum_air::common::{merkle_input, Window, OUT, WIDTH};
use orbinum_primitives::merkle::PathStep;
use orbinum_primitives::{DIGEST_ELEMS as DIGEST, F};
use p3_air::AirBuilder;
use p3_field::PrimeCharacteristicRing;
use p3_matrix::dense::RowMajorMatrix;

use crate::support::digest;
use crate::unit_support::{holds, matrix, selector, Eval};

const BIT: usize = OUT + DIGEST;
const SIB: usize = BIT + 1;

struct Level;

impl Eval for Level {
    fn eval<AB: AirBuilder<F = F>>(&self, b: &mut AB, w: &Window<AB::Expr>) {
        merkle_level(b, w, 0, BIT, SIB);
    }
}

fn trace(bit: F, input: [F; WIDTH]) -> RowMajorMatrix<F> {
    let (cur, sib) = (digest(1), digest(2));
    matrix(2, SIB + DIGEST, |row, col| match (row, col) {
        (0, c) if (OUT..BIT).contains(&c) => cur[c - OUT],
        (1, c) if c < WIDTH => input[c],
        (1, BIT) => bit,
        (1, c) if c >= SIB => sib[c - SIB],
        _ => F::ZERO,
    })
}

fn step(right: bool) -> PathStep {
    PathStep {
        sibling: digest(2),
        right,
    }
}

#[test]
fn the_bit_orders_the_next_level() {
    let cur = digest(1);
    for right in [false, true] {
        let honest = trace(F::from_bool(right), merkle_input(&cur, &step(right)));
        assert!(
            holds(Level, &honest, &[], vec![selector(2, &[0])]),
            "{right}"
        );
        let swapped = trace(F::from_bool(right), merkle_input(&cur, &step(!right)));
        assert!(
            !holds(Level, &swapped, &[], vec![selector(2, &[0])]),
            "{right}"
        );
        assert!(
            holds(Level, &swapped, &[], vec![selector(2, &[])]),
            "{right}"
        );
    }
}

#[test]
fn the_bit_is_boolean_everywhere() {
    let input = merkle_input(&digest(1), &step(false));
    assert!(!holds(
        Level,
        &trace(F::TWO, input),
        &[],
        vec![selector(2, &[])]
    ));
}
