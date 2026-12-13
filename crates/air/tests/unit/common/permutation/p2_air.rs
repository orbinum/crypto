//! `p2_air`: the protocol's `P2Air` accepts the protocol's permutation of any input,
//! and refuses a pair whose odd row is another input's.

use orbinum_air::common::{even_column, p2_air, p2_trace, P2Air, Window, P2, WIDTH};
use orbinum_primitives::F;
use p3_air::AirBuilder;
use p3_field::PrimeCharacteristicRing;

use crate::support::digest;
use crate::unit_support::{holds, Eval};

struct Perm(P2Air);

impl Eval for Perm {
    fn eval<AB: AirBuilder<F = F>>(&self, b: &mut AB, w: &Window<AB::Expr>) {
        self.0.eval(b, &w.local, &w.next, w.per[0].clone());
    }
}

fn input(seed: u32) -> [F; WIDTH] {
    let (l, r) = (digest(seed), digest(seed + 1));
    core::array::from_fn(|i| if i < 12 { l[i] } else { r[i - 12] })
}

#[test]
fn it_accepts_the_permutation_of_any_input() {
    let inputs = vec![[F::ZERO; WIDTH], input(1), input(3), [F::NEG_ONE; WIDTH]];
    assert!(holds(
        Perm(p2_air()),
        &p2_trace(inputs),
        &[],
        vec![even_column()]
    ));
}

#[test]
fn it_refuses_another_inputs_odd_row() {
    let mut t = p2_trace(vec![input(1), input(3)]);
    let other = t.values[3 * P2..4 * P2].to_vec();
    t.values[P2..2 * P2].copy_from_slice(&other);
    assert!(!holds(Perm(p2_air()), &t, &[], vec![even_column()]));
}
