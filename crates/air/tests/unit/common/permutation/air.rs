//! `P2Air::eval`: on a trace of permutations, two rows each, the constraints gated
//! by the even selector pass; any changed cell of an even or an odd row fails; with
//! the selector off nothing is checked.

use orbinum_air::common::{even_column, p2_air, p2_trace, P2Air, Window, P2, WIDTH};
use orbinum_primitives::F;
use p3_air::AirBuilder;
use p3_field::PrimeCharacteristicRing;

use crate::unit_support::{holds, selector, Eval};

struct Perm(P2Air);

impl Eval for Perm {
    fn eval<AB: AirBuilder<F = F>>(&self, b: &mut AB, w: &Window<AB::Expr>) {
        self.0.eval(b, &w.local, &w.next, w.per[0].clone());
    }
}

fn inputs() -> Vec<[F; WIDTH]> {
    (0..4u32)
        .map(|p| core::array::from_fn(|i| F::from_u32(1000 * p + i as u32)))
        .collect()
}

#[test]
fn honest_pairs_pass() {
    assert!(holds(
        Perm(p2_air()),
        &p2_trace(inputs()),
        &[],
        vec![even_column()]
    ));
}

#[test]
fn any_changed_cell_fails() {
    for (row, col) in [
        (0, 0),
        (0, WIDTH),
        (0, P2 - 1),
        (3, 0),
        (5, P2 / 2),
        (7, P2 - 1),
    ] {
        let mut t = p2_trace(inputs());
        t.values[row * P2 + col] += F::ONE;
        assert!(
            !holds(Perm(p2_air()), &t, &[], vec![even_column()]),
            "{row} {col}"
        );
        assert!(holds(Perm(p2_air()), &t, &[], vec![selector(2, &[])]));
    }
}
