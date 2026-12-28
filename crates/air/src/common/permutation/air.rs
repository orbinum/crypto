//! `P2Air`: the permutation constraints, with the round constants they hold. The
//! file is `air` because `p2_air.rs` holds the constructor `p2_air`.
//!
//! `C_*`: column offsets inside the full `P2_FULL` layout (no S-box registers).
//!
//! `P2Air::eval`: the permutation constraints of the pair (`local` even, `next`
//! odd), gated by `even`. The last full round binds only the digest's lanes: the
//! others are not columns (`UNREAD`).

use alloc::vec::Vec;

use orbinum_primitives::{F, HALF_FULL_ROUNDS, PARTIAL_ROUNDS};
use p3_air::AirBuilder;
use p3_field::PrimeCharacteristicRing;
use p3_poseidon1::external::mds_multiply;
use p3_poseidon1_air::{FullRoundConstants, PartialRoundConstants};

use orbinum_primitives::DIGEST_ELEMS as DIGEST;

use super::layout::{P2, P2_FULL, WIDTH};

const C_IN: usize = 0;
const C_BEGIN: usize = WIDTH;
const C_PARTIAL: usize = C_BEGIN + HALF_FULL_ROUNDS * WIDTH;
const C_END: usize = C_PARTIAL + PARTIAL_ROUNDS;
const _: () = assert!(C_END + HALF_FULL_ROUNDS * WIDTH == P2_FULL);

pub struct P2Air {
    pub(super) full: FullRoundConstants<F, WIDTH>,
    pub(super) partial: PartialRoundConstants<F, WIDTH>,
}

impl P2Air {
    pub fn eval<AB: AirBuilder<F = F>>(
        &self,
        b: &mut AB,
        local: &[AB::Expr],
        next: &[AB::Expr],
        even: AB::Expr,
    ) {
        let col = |i: usize| -> AB::Expr {
            if i < P2 {
                local[i].clone()
            } else {
                next[i - P2].clone()
            }
        };
        let mut eqs: Vec<(AB::Expr, AB::Expr)> = Vec::new();
        let mut state: [AB::Expr; WIDTH] = core::array::from_fn(|i| col(C_IN + i));

        let full_round = |eqs: &mut Vec<(AB::Expr, AB::Expr)>,
                          state: &mut [AB::Expr; WIDTH],
                          rc: &[F; WIDTH],
                          base: usize,
                          lanes: usize| {
            for (s, r) in state.iter_mut().zip(rc) {
                *s += *r;
                *s = s.cube();
            }
            mds_multiply(state, &self.full.dense_mds);
            for (i, s) in state.iter_mut().enumerate().take(lanes) {
                let post = col(base + i);
                eqs.push((s.clone(), post.clone()));
                *s = post;
            }
        };

        for r in 0..HALF_FULL_ROUNDS {
            full_round(
                &mut eqs,
                &mut state,
                &self.full.initial[r],
                C_BEGIN + r * WIDTH,
                WIDTH,
            );
        }

        for (s, c) in state
            .iter_mut()
            .zip(self.partial.first_round_constants.iter())
        {
            *s += *c;
        }
        mds_multiply(&mut state, &self.partial.m_i);

        for r in 0..PARTIAL_ROUNDS {
            let x = state[0].cube();
            let post = col(C_PARTIAL + r);
            eqs.push((x, post.clone()));
            state[0] = post;
            if r < PARTIAL_ROUNDS - 1 {
                state[0] += self.partial.round_constants[r];
            }
            let old = state[0].clone();
            let first = &self.partial.sparse_first_row[r];
            state[0] = state
                .iter()
                .zip(first)
                .fold(AB::Expr::ZERO, |acc, (s, f)| acc + s.clone() * *f);
            let v = &self.partial.v[r];
            for i in 1..WIDTH {
                state[i] += old.clone() * v[i - 1];
            }
        }

        for r in 0..HALF_FULL_ROUNDS {
            full_round(
                &mut eqs,
                &mut state,
                &self.full.terminal[r],
                C_END + r * WIDTH,
                if r + 1 == HALF_FULL_ROUNDS {
                    DIGEST
                } else {
                    WIDTH
                },
            );
        }
        let mut b = b.when(even);
        for (l, r) in eqs {
            b.assert_eq(l, r);
        }
    }
}
