//! `positions`: fills the position column `pos` of a row-major trace `width` wide by
//! the recurrence the AIR checks, `POS' = (1 − reset)·POS + weight·BIT'`, starting
//! from zero; `reset` and `weight` are the two periodic columns.

use alloc::vec::Vec;

use orbinum_primitives::F;
use p3_field::PrimeCharacteristicRing;

pub fn positions(
    values: &mut [F],
    width: usize,
    pos: usize,
    bit: usize,
    reset: &[F],
    weight: &[F],
) {
    let rows = values.len() / width;
    let mut cur = F::ZERO;
    let mut out: Vec<F> = Vec::with_capacity(rows);
    out.push(cur);
    for r in 0..rows - 1 {
        cur = (F::ONE - reset[r]) * cur + weight[r] * values[(r + 1) * width + bit];
        out.push(cur);
    }
    for (r, v) in out.into_iter().enumerate() {
        values[r * width + pos] = v;
    }
}
