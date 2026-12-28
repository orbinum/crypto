//! `TransferAir`: the transfer constraints, in order:
//!
//! 1. every row pair is a valid Poseidon1 permutation;
//! 2. the segment registers are constant within each note's segment;
//! 3. the accumulators start at zero and add each note's limbs once;
//! 4. chaining carries owner, hidden owner, Merkle nodes and the nullifier's
//!    first half from permutation to permutation;
//! 5. per input: the owner permutation hashes `tag(OWNER) ‖ SK`; the header is
//!    `[NOTE, LIMB, asset, 0]` and its commitment is CM; a real input's tree folds
//!    to ROOT_i; the nullifier key permutation hashes `tag(NK) ‖ SK` to NK; POS
//!    rebuilds the leaf's position from the input's Merkle bits; the nullifier
//!    `C(C([NF, POS, TREE, 0…], CM), NK)` is public for every input, a dummy's too;
//!    NZ = 1 iff LIMB ≠ 0;
//! 6. per output: `C(hdr(LIMB), hidden_j) == CM_j`, `hidden_j` free;
//! 7. Merkle levels;
//! 8. on the final row, conservation limb by limb with signed carries;
//! 9. on a note's range rows the 26 bits rebuild one of its limbs, and zero
//!    elsewhere.
//!
//! `new`: the AIR of a shape at `Shape::rows`. `shape`: the shape it was built for.
//!
//! `with_rows`: the schedule sits on the first rows and every later row is
//! padding; periodic columns span the whole height so the schedule does not
//! repeat. `main_next_row_columns`: exactly the columns read through `next`.
//! `max_constraint_degree`: 4, the gated permutation's 3.5 (tested against the
//! symbolic walk); with zero knowledge 3 and 4 take the same four quotient chunks.
//! `rows`: the height this AIR's schedule was built for.

use alloc::borrow::Cow;
use alloc::vec;
use alloc::vec::Vec;

use orbinum_primitives::value::{LIMBS, LIMB_BITS};
use orbinum_primitives::{tags, DIGEST_ELEMS as DIGEST, F};
use p3_air::{Air, AirBuilder, BaseAir};
use p3_field::PrimeCharacteristicRing;

use super::layout::*;
use super::row_in::row_in;
use super::row_out::row_out;
use super::selectors::*;
use super::shape::Shape;
use crate::common::constraints::{
    chaining, merkle_level, nonzero_flag, note_header, nullifier_input, output_is, position, range,
    right_half_is, tagged_input, Source,
};
use crate::common::{even_column, level_weights, p2_air, P2Air, Window, P2};

pub struct TransferAir {
    shape: Shape,
    p2: P2Air,
    periodic: Vec<Vec<F>>,
}

impl TransferAir {
    pub fn new(shape: Shape) -> Self {
        Self::with_rows(shape, shape.rows())
    }

    pub fn with_rows(shape: Shape, rows: usize) -> Self {
        let n = shape.notes();
        assert!(rows.is_power_of_two() && rows > shape.final_row());
        let mut periodic = vec![vec![F::ZERO; rows]; shape.num_periodic()];
        for i in 0..n {
            for (row, weight) in level_weights(shape.perm_in(i) + R_CM) {
                periodic[P_POW][row] = weight;
            }
        }
        let mut set = |col: usize, row: usize| periodic[col][row] = F::ONE;
        for i in 0..n {
            let b = shape.perm_in(i);
            let start = row_in(b);
            set(P_OWNER_IN, row_in(b + R_OWNER));
            set(P_CHAIN_LEFT, row_out(b + R_OWNER));
            set(P_CHAIN_RIGHT, row_out(b + R_HIDDEN));
            set(P_IN_HDR, row_in(b + R_CM));
            set(P_CM_REG, row_out(b + R_CM));
            for p in b + R_CM..b + R_ROOT {
                set(P_MERKLE_NEXT, row_out(p));
            }
            set(P_ROOT0 + i, row_out(b + R_ROOT));
            set(P_NK_IN, row_in(b + R_NK));
            set(P_NK_OUT, row_out(b + R_NK));
            set(P_NF_IN, row_in(b + R_NF_IN));
            set(shape.p_nf_in0() + i, row_in(b + R_NF_IN));
            set(P_CHAIN_LEFT, row_out(b + R_NF_IN));
            set(P_NF_RH, row_in(b + R_NF_OUT));
            set(shape.p_nf0() + i, row_out(b + R_NF_OUT));
            set(P_ADD_IN, start);
            for k in 0..LIMBS {
                set(P_LIMB0 + k, start + RANGE_OFFSET_IN + k);
            }
            set(P_TOP, start + RANGE_OFFSET_IN + LIMBS - 1);
        }
        for j in 0..n {
            let start = row_in(shape.perm_out(j));
            set(P_OUT_HDR, start);
            set(shape.p_out_cm0() + j, row_out(shape.perm_out(j)));
            set(P_ADD_OUT, start);
            for k in 0..LIMBS {
                set(P_LIMB0 + k, start + RANGE_OFFSET_OUT + k);
            }
            set(P_TOP, start + RANGE_OFFSET_OUT + LIMBS - 1);
        }
        for seg in shape.segments() {
            for r in seg.start..seg.end - 1 {
                set(P_SEG, r);
            }
        }
        set(P_FINAL, shape.final_row());
        periodic[P_EVEN] = even_column();
        Self {
            shape,
            p2: p2_air(),
            periodic,
        }
    }

    pub fn shape(&self) -> Shape {
        self.shape
    }

    pub fn rows(&self) -> usize {
        self.periodic[P_FINAL].len()
    }
}

impl BaseAir<F> for TransferAir {
    fn width(&self) -> usize {
        self.shape.num_cols()
    }

    fn num_public_values(&self) -> usize {
        self.shape.num_pv()
    }

    fn num_periodic_columns(&self) -> usize {
        self.periodic.len()
    }

    fn periodic_columns(&self) -> Cow<'_, [Vec<F>]> {
        Cow::Borrowed(&self.periodic)
    }

    fn main_next_row_columns(&self) -> Vec<usize> {
        (0..P2)
            .chain(SEG_REGS)
            .chain(ACC_IN..ACC_OUT + LIMBS)
            .chain(self.shape.bit()..self.shape.rb())
            .chain([self.shape.pos()])
            .collect()
    }

    fn max_constraint_degree(&self) -> Option<usize> {
        Some(4)
    }
}

impl<AB: AirBuilder<F = F>> Air<AB> for TransferAir {
    fn eval(&self, builder: &mut AB) {
        let s = self.shape;
        let n = s.notes();
        let w = Window::of(builder);
        let c = |x: u32| AB::Expr::from_u32(x);
        self.p2
            .eval(builder, &w.local, &w.next, w.per[P_EVEN].clone());

        for col in SEG_REGS {
            builder
                .when(w.per[P_SEG].clone())
                .assert_eq(w.next[col].clone(), w.local[col].clone());
        }
        for k in 0..LIMBS {
            builder
                .when_first_row()
                .assert_zero(w.local[ACC_IN + k].clone());
            builder
                .when_first_row()
                .assert_zero(w.local[ACC_OUT + k].clone());
            builder.when_transition().assert_eq(
                w.next[ACC_IN + k].clone(),
                w.local[ACC_IN + k].clone() + w.per[P_ADD_IN].clone() * w.local[LIMB + k].clone(),
            );
            builder.when_transition().assert_eq(
                w.next[ACC_OUT + k].clone(),
                w.local[ACC_OUT + k].clone() + w.per[P_ADD_OUT].clone() * w.local[LIMB + k].clone(),
            );
        }

        chaining(builder, &w, P_CHAIN_RIGHT, P_CHAIN_LEFT);
        tagged_input(builder, &w, P_OWNER_IN, tags::OWNER, SK);
        note_header(builder, &w, P_IN_HDR, LIMB, s.pv_asset());
        note_header(builder, &w, P_OUT_HDR, LIMB, s.pv_asset());
        output_is(builder, &w, P_CM_REG, Source::Register(CM));
        merkle_level(builder, &w, P_MERKLE_NEXT, s.bit(), s.sib());
        tagged_input(builder, &w, P_NK_IN, tags::NULLIFIER_KEY, SK);
        output_is(builder, &w, P_NK_OUT, Source::Register(NK));
        position(builder, &w, P_CM_REG, P_POW, s.bit(), s.pos());
        let tree = (0..n).fold(AB::Expr::ZERO, |acc, i| {
            acc + w.per[s.p_nf_in0() + i].clone() * w.pv[s.pv_tree(i)].clone()
        });
        nullifier_input(builder, &w, P_NF_IN, s.pos(), tree, CM);
        right_half_is(builder, &w, P_NF_RH, NK);

        let nz = w.local[NZ].clone();
        for i in 0..n {
            for k in 0..DIGEST {
                let root = w.pv[s.pv_root(i) + k].clone();
                builder.assert_zero(w.per[P_ROOT0 + i].clone() * nz.clone() * (w.output(k) - root));
                let nf = w.pv[s.pv_nf(i) + k].clone();
                builder.assert_zero(w.per[s.p_nf0() + i].clone() * (w.output(k) - nf));
            }
        }
        for j in 0..n {
            output_is(builder, &w, s.p_out_cm0() + j, Source::Public(s.pv_cm(j)));
        }
        nonzero_flag(builder, &w, LIMB, INV, NZ);

        let cbits = s.carry_bits();
        let carry = |k: usize| -> AB::Expr {
            (0..cbits).fold(AB::Expr::ZERO, |acc, b| {
                acc + w.local[CB + cbits * k + b].clone() * c(1 << b)
            }) - c(s.carry_offset())
        };
        for k in 0..LIMBS - 1 {
            for b in 0..cbits {
                builder.assert_bool(w.local[CB + cbits * k + b].clone());
            }
        }
        let radix = c(1 << LIMB_BITS);
        for k in 0..LIMBS {
            let carry_in = if k == 0 { AB::Expr::ZERO } else { carry(k - 1) };
            let carry_out = if k == LIMBS - 1 {
                AB::Expr::ZERO
            } else {
                carry(k) * radix.clone()
            };
            builder.when(w.per[P_FINAL].clone()).assert_eq(
                w.local[ACC_OUT + k].clone() + w.pv[s.pv_fee() + k].clone() + carry_in,
                w.local[ACC_IN + k].clone() + carry_out,
            );
        }

        let target = (0..LIMBS).fold(AB::Expr::ZERO, |acc, k| {
            acc + w.per[P_LIMB0 + k].clone() * w.local[LIMB + k].clone()
        });
        range(builder, &w, s.rb(), target, P_TOP);
    }
}
