//! `Shape`: a transfer size, N inputs and N outputs; the three sizes are N → N for
//! N ∈ {2, 4, 8}, each its own AIR with its own `air_id`, height and carry width.
//! `Shape::of`: the shape of N notes, if N is one. `Shape::notes`: N.
//! `Shape::fitting`: the smallest shape with room for `inputs` and `outputs`.
//! `Shape::index`: position in `ALL`. `Shape::air_id`: names this statement and its
//! parameters; the node stores it next to the version it activates.
//! `Shape::carry_bits`: bits per carry: a carry lies in [−(N + 1), N + 1].
//! `Shape::carry_offset`: what a stored carry adds, so that it is never negative.
//! `Shape::bit`, `sib`, `rb`, `pos`, `num_cols`: the columns after the carry bits, whose
//! place depends on the carry width. `Shape::perm_in`, `perm_out`: the first
//! permutation of input i's and output j's segment.
//! `Shape::final_row`: the row conservation is checked on, after every segment.
//! `Shape::rows`: the height of every proof of this shape: the schedule, and at
//! least the ZK budget of `PARAMS`. `Shape::pv_*`, `num_pv`: where each public
//! value starts (`layout`). `Shape::p_nf0`, `p_out_cm0`, `p_nf_in0`, `num_periodic`:
//! where each group of per-note periodic selectors starts, and how many periodic columns
//! there are (`selectors`). `Shape::segments`: the rows of each note's
//! segment, inputs then outputs.

use core::ops::Range;

use orbinum_primitives::value::{LIMBS, LIMB_BITS};
use orbinum_primitives::DIGEST_ELEMS as DIGEST;

use super::layout::{CB, INPUT_PERMS, OUTPUT_PERMS};
use super::row_in::row_in;
use super::selectors::P_ROOT0;
use crate::config::{rows_for_zk, PARAMS};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Shape(usize);

impl Shape {
    pub const N2: Shape = Shape(2);
    pub const N4: Shape = Shape(4);
    pub const N8: Shape = Shape(8);
    pub const ALL: [Shape; 3] = [Shape::N2, Shape::N4, Shape::N8];

    pub const fn of(notes: usize) -> Option<Shape> {
        match notes {
            2 | 4 | 8 => Some(Shape(notes)),
            _ => None,
        }
    }

    pub const fn fitting(inputs: usize, outputs: usize) -> Option<Shape> {
        let n = if inputs > outputs { inputs } else { outputs };
        if n <= 2 {
            Some(Shape::N2)
        } else if n <= 4 {
            Some(Shape::N4)
        } else if n <= 8 {
            Some(Shape::N8)
        } else {
            None
        }
    }

    pub const fn notes(self) -> usize {
        self.0
    }

    pub const fn index(self) -> usize {
        match self.0 {
            2 => 0,
            4 => 1,
            _ => 2,
        }
    }

    pub const fn air_id(self) -> &'static str {
        match self.0 {
            2 => "orbinum/transfer/v2-n2",
            4 => "orbinum/transfer/v2-n4",
            _ => "orbinum/transfer/v2-n8",
        }
    }

    pub const fn carry_bits(self) -> usize {
        let mut b = 1;
        while (1usize << (b - 1)) < self.0 + 2 {
            b += 1;
        }
        b
    }

    pub const fn carry_offset(self) -> u32 {
        1 << (self.carry_bits() - 1)
    }

    pub const fn bit(self) -> usize {
        CB + (LIMBS - 1) * self.carry_bits()
    }

    pub const fn sib(self) -> usize {
        self.bit() + 1
    }

    pub const fn rb(self) -> usize {
        self.sib() + DIGEST
    }

    pub const fn pos(self) -> usize {
        self.rb() + LIMB_BITS
    }

    pub const fn num_cols(self) -> usize {
        self.pos() + 1
    }

    pub const fn perm_in(self, i: usize) -> usize {
        INPUT_PERMS * i
    }

    pub const fn perm_out(self, j: usize) -> usize {
        INPUT_PERMS * self.0 + OUTPUT_PERMS * j
    }

    pub const fn final_row(self) -> usize {
        row_in(self.perm_out(self.0))
    }

    pub const fn rows(self) -> usize {
        let need = (self.final_row() + 1).next_power_of_two();
        let zk = rows_for_zk(PARAMS.num_queries);
        if need > zk {
            need
        } else {
            zk
        }
    }

    pub const fn pv_root(self, i: usize) -> usize {
        DIGEST * i
    }

    pub const fn pv_nf(self, i: usize) -> usize {
        DIGEST * (self.0 + i)
    }

    pub const fn pv_cm(self, j: usize) -> usize {
        DIGEST * (2 * self.0 + j)
    }

    pub const fn pv_asset(self) -> usize {
        DIGEST * 3 * self.0
    }

    pub const fn pv_fee(self) -> usize {
        self.pv_asset() + 1
    }

    pub const fn pv_memo(self) -> usize {
        self.pv_fee() + LIMBS
    }

    pub const fn pv_tree(self, i: usize) -> usize {
        self.pv_memo() + 16 + i
    }

    pub const fn num_pv(self) -> usize {
        self.pv_tree(self.0)
    }

    pub(super) const fn p_nf0(self) -> usize {
        P_ROOT0 + self.0
    }

    pub(super) const fn p_out_cm0(self) -> usize {
        self.p_nf0() + self.0
    }

    pub(super) const fn p_nf_in0(self) -> usize {
        self.p_out_cm0() + self.0
    }

    pub(super) const fn num_periodic(self) -> usize {
        self.p_nf_in0() + self.0
    }

    pub fn segments(self) -> impl Iterator<Item = Range<usize>> {
        let n = self.0;
        (0..n)
            .map(move |i| row_in(self.perm_in(i))..row_in(self.perm_in(i) + INPUT_PERMS))
            .chain(
                (0..n).map(move |j| {
                    row_in(self.perm_out(j))..row_in(self.perm_out(j) + OUTPUT_PERMS)
                }),
            )
    }
}
