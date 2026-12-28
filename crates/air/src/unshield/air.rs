//! `UnshieldAir`: the unshield constraints, in order:
//!
//! 1. every permutation (two rows) is a valid Poseidon1 permutation;
//! 2. the registers are constant;
//! 3. the owner row hashes `tag(OWNER) ‖ SK`;
//! 4. chaining carries owner, hidden owner and Merkle nodes from row to row;
//! 5. the spent note's and the change's headers are `[NOTE, limbs, asset, 0]`;
//! 6. the spent note's commitment is CM;
//! 7. the Merkle levels fold CM to the public root;
//! 8. the nullifier key row hashes `tag(NK) ‖ SK` to NK; POS rebuilds the leaf's
//!    position from the Merkle bits, and the nullifier is `C(C([NF, POS, TREE, 0…], CM), NK)`
//!    and public;
//! 9. NZ = 1 iff there is change; with change the public change commitment is
//!    the computed one, without it is zero;
//! 10. conservation, limb by limb: `AMOUNT + FEE + CHANGE + carry_in = NOTE +
//!     carry·2^26`, with limbs < 2^26 and carries ≤ 2 so no side reaches p;
//! 11. on range row k the 26 bits rebuild limb k of NOTE ‖ CHANGE, and zero
//!     elsewhere;
//! 12. `Kind::Call` only: the view row hashes `tag(VIEW) ‖ SK`, its output is the
//!     next row's left half, whose right half is `[CALL, index, 0…]` (the index
//!     free), and that row's output is the public call digest.
//!
//! `new`, `call`: the plain and the call AIR at `TRACE_ROWS`; `of`: either kind at
//! any height, `with_rows` a plain one.
//!
//! `with_rows`: the schedule sits on the first rows and every later row is
//! padding; periodic columns span the whole height so the schedule does not
//! repeat. `main_next_row_columns`: exactly the columns read through `next`.

use alloc::borrow::Cow;
use alloc::vec;
use alloc::vec::Vec;

use orbinum_primitives::value::{LIMBS, LIMB_BITS};
use orbinum_primitives::{tags, DIGEST_ELEMS as DIGEST, F};
use p3_air::{Air, AirBuilder, BaseAir};
use p3_field::PrimeCharacteristicRing;

use super::kind::Kind;
use super::layout::*;
use super::row_in::row_in;
use super::row_out::row_out;
use crate::common::constraints::{
    chaining, constant, merkle_level, nonzero_flag, note_header, nullifier_input, output_is,
    position, range, right_half_is, tagged_input, Source,
};
use crate::common::{even_column, level_weights, p2_air, P2Air, Window, P2};

pub struct UnshieldAir {
    kind: Kind,
    p2: P2Air,
    periodic: Vec<Vec<F>>,
}

impl Default for UnshieldAir {
    fn default() -> Self {
        Self::new()
    }
}

impl UnshieldAir {
    pub fn new() -> Self {
        Self::of(Kind::Plain, TRACE_ROWS)
    }

    pub fn call() -> Self {
        Self::of(Kind::Call, TRACE_ROWS)
    }

    pub fn with_rows(rows: usize) -> Self {
        Self::of(Kind::Plain, rows)
    }

    pub fn of(kind: Kind, rows: usize) -> Self {
        assert!(rows.is_power_of_two() && rows >= MIN_ROWS);
        let mut periodic = vec![vec![F::ZERO; rows]; kind.num_periodic()];
        let mut set = |col: usize, row: usize| periodic[col][row] = F::ONE;
        set(P_OWNER_IN, row_in(R_OWNER));
        set(P_CHAIN_LEFT, row_out(R_OWNER));
        set(P_CHAIN_RIGHT, row_out(R_HIDDEN));
        set(P_NOTE_HDR, row_in(R_CM));
        set(P_CM_OUT, row_out(R_CM));
        for p in R_CM..R_ROOT {
            set(P_MERKLE_NEXT, row_out(p));
        }
        set(P_ROOT_OUT, row_out(R_ROOT));
        set(P_NK_IN, row_in(R_NK));
        set(P_NK_OUT, row_out(R_NK));
        set(P_NF_IN, row_in(R_NF_IN));
        set(P_CHAIN_LEFT, row_out(R_NF_IN));
        set(P_NF_RH, row_in(R_NF_OUT));
        set(P_NF_OUT, row_out(R_NF_OUT));
        set(P_CHANGE_HDR, row_in(R_CHANGE_OUT));
        set(P_CHANGE_OUT, row_out(R_CHANGE_OUT));
        for k in 0..2 * LIMBS {
            set(P_LIMB0 + k, k);
        }
        set(P_TOP, LIMBS - 1);
        set(P_TOP, 2 * LIMBS - 1);
        if kind == Kind::Call {
            set(P_VIEW_IN, row_in(R_VIEW));
            set(P_CHAIN_LEFT, row_out(R_VIEW));
            set(P_CALL_HDR, row_in(R_CALL));
            set(P_CALL_OUT, row_out(R_CALL));
        }
        for (row, weight) in level_weights(R_CM) {
            periodic[P_POW][row] = weight;
        }
        periodic[P_EVEN] = even_column();
        Self {
            kind,
            p2: p2_air(),
            periodic,
        }
    }
}

impl BaseAir<F> for UnshieldAir {
    fn width(&self) -> usize {
        NUM_COLS
    }

    fn num_public_values(&self) -> usize {
        self.kind.num_pv()
    }

    fn num_periodic_columns(&self) -> usize {
        self.kind.num_periodic()
    }

    fn periodic_columns(&self) -> Cow<'_, [Vec<F>]> {
        Cow::Borrowed(&self.periodic)
    }

    fn main_next_row_columns(&self) -> Vec<usize> {
        (0..P2)
            .chain(CONST_REGS)
            .chain(BIT..RB)
            .chain([POS])
            .collect()
    }

    fn max_constraint_degree(&self) -> Option<usize> {
        Some(4)
    }
}

impl<AB: AirBuilder<F = F>> Air<AB> for UnshieldAir {
    fn eval(&self, builder: &mut AB) {
        let w = Window::of(builder);
        self.p2
            .eval(builder, &w.local, &w.next, w.per[P_EVEN].clone());

        constant(builder, &w, CONST_REGS);
        tagged_input(builder, &w, P_OWNER_IN, tags::OWNER, SK);
        chaining(builder, &w, P_CHAIN_RIGHT, P_CHAIN_LEFT);
        note_header(builder, &w, P_NOTE_HDR, NOTE, PV_ASSET);
        note_header(builder, &w, P_CHANGE_HDR, CHANGE, PV_ASSET);
        output_is(builder, &w, P_CM_OUT, Source::Register(CM));
        merkle_level(builder, &w, P_MERKLE_NEXT, BIT, SIB);
        output_is(builder, &w, P_ROOT_OUT, Source::Public(PV_ROOT));
        tagged_input(builder, &w, P_NK_IN, tags::NULLIFIER_KEY, SK);
        output_is(builder, &w, P_NK_OUT, Source::Register(NK));
        position(builder, &w, P_CM_OUT, P_POW, BIT, POS);
        nullifier_input(builder, &w, P_NF_IN, POS, w.pv[PV_TREE].clone(), CM);
        right_half_is(builder, &w, P_NF_RH, NK);
        output_is(builder, &w, P_NF_OUT, Source::Public(PV_NF));

        nonzero_flag(builder, &w, CHANGE, INV, NZ);
        let nz = w.local[NZ].clone();
        for k in 0..DIGEST {
            let change_cm = w.pv[PV_CHANGE_CM + k].clone();
            builder
                .when(w.per[P_CHANGE_OUT].clone())
                .assert_zero(nz.clone() * (w.output(k) - change_cm.clone()));
            builder.assert_zero((AB::Expr::ONE - nz.clone()) * change_cm);
        }

        let radix = AB::Expr::from_u32(1 << LIMB_BITS);
        for k in 0..LIMBS {
            let carry_in = if k == 0 {
                AB::Expr::ZERO
            } else {
                w.local[CARRY + k - 1].clone()
            };
            let carry_out = if k == LIMBS - 1 {
                AB::Expr::ZERO
            } else {
                w.local[CARRY + k].clone() * radix.clone()
            };
            builder.assert_eq(
                w.pv[PV_AMOUNT + k].clone()
                    + w.pv[PV_FEE + k].clone()
                    + w.local[CHANGE + k].clone()
                    + carry_in,
                w.local[NOTE + k].clone() + carry_out,
            );
        }
        for k in 0..LIMBS - 1 {
            let cy = w.local[CARRY + k].clone();
            builder.assert_zero(cy.clone() * (cy.clone() - AB::Expr::ONE) * (cy - AB::Expr::TWO));
        }

        let target = (0..2 * LIMBS).fold(AB::Expr::ZERO, |acc, k| {
            let reg = if k < LIMBS {
                NOTE + k
            } else {
                CHANGE + k - LIMBS
            };
            acc + w.per[P_LIMB0 + k].clone() * w.local[reg].clone()
        });
        range(builder, &w, RB, target, P_TOP);

        if self.kind == Kind::Call {
            tagged_input(builder, &w, P_VIEW_IN, tags::VIEW, SK);
            let mut b = builder.when(w.per[P_CALL_HDR].clone());
            b.assert_eq(
                Window::input(&w.local, DIGEST),
                AB::Expr::from_u32(tags::CALL),
            );
            for k in DIGEST + 2..2 * DIGEST {
                b.assert_zero(Window::input(&w.local, k));
            }
            output_is(builder, &w, P_CALL_OUT, Source::Public(PV_CALL));
        }
    }
}
