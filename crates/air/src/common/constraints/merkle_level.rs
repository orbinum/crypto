//! `merkle_level`: the next input is `(cur, SIB)` when `BIT = 0` and `(SIB, cur)`
//! when `BIT = 1`, `cur` this row's output; `BIT` is boolean on every row.

use orbinum_primitives::{DIGEST_ELEMS as DIGEST, F};
use p3_air::AirBuilder;

use crate::common::window::Window;

pub fn merkle_level<AB: AirBuilder<F = F>>(
    b: &mut AB,
    w: &Window<AB::Expr>,
    sel: usize,
    bit: usize,
    sib: usize,
) {
    {
        let next_bit = w.next[bit].clone();
        let mut b = b.when(w.per[sel].clone());
        for k in 0..DIGEST {
            let cur = w.output(k);
            let s = w.next[sib + k].clone();
            let left = cur.clone() + next_bit.clone() * (s.clone() - cur.clone());
            b.assert_eq(Window::input(&w.next, k), left.clone());
            b.assert_eq(Window::input(&w.next, DIGEST + k), cur + s - left);
        }
    }
    b.assert_bool(w.local[bit].clone());
}
