//! `RawUnshield::trace`: the trace of a field-form witness, built without checking
//! anything: the permutation inputs row by row, then the registers on every row, the
//! Merkle bit and sibling on the tree's rows, the range bits on the first ten, and the
//! position column the AIR's recurrence rebuilds from the bits.
//!
//! A call witness (`call_index`) also hashes `tag(VIEW) ‖ SK` and
//! `view ‖ [CALL, index, 0…]` on `R_VIEW` and `R_CALL`.

use alloc::vec;

use orbinum_primitives::merkle::{self, TREE_DEPTH};
use orbinum_primitives::value::LIMBS;
use orbinum_primitives::{call, note, tags, Hasher, DIGEST_ELEMS as DIGEST, F};
use p3_field::{Field, PrimeCharacteristicRing};
use p3_matrix::dense::RowMajorMatrix;

use super::layout::*;
use super::raw::RawUnshield;
use super::row_in::row_in;
use super::row_out::row_out;
use crate::common::{
    call_block, concat, header, level_weights, limb_bits, merkle_input, nullifier_block, p2_trace,
    positions, tag_block, P2, WIDTH,
};

impl RawUnshield {
    pub fn trace(&self, rows: usize) -> RowMajorMatrix<F> {
        assert!(rows.is_power_of_two() && rows >= MIN_ROWS);
        assert_eq!(self.path.len(), TREE_DEPTH);
        let h = Hasher::new();
        let owner = note::owner(&h, &self.sk);
        let note_hdr = header(&self.note, self.asset);
        let hidden = note::hidden_owner(&h, &owner, &self.blinding);
        let cm = h.compress(&note_hdr, &hidden);
        let nk = note::nullifier_key(&h, &self.sk);

        let mut inputs = vec![[F::ZERO; WIDTH]; rows / 2];
        inputs[R_OWNER] = concat(&tag_block(tags::OWNER), &self.sk);
        inputs[R_HIDDEN] = concat(&owner, &self.blinding);
        inputs[R_CM] = concat(&note_hdr, &hidden);
        let mut cur = cm;
        for (level, s) in self.path.iter().enumerate() {
            inputs[R_MERKLE0 + level] = merkle_input(&cur, s);
            cur = merkle::step(&h, &cur, s);
        }
        inputs[R_NK] = concat(&tag_block(tags::NULLIFIER_KEY), &self.sk);
        let nf_block = nullifier_block(merkle::position(&self.path), self.tree);
        inputs[R_NF_IN] = concat(&nf_block, &cm);
        inputs[R_NF_OUT] = concat(&h.compress(&nf_block, &cm), &nk);
        inputs[R_CHANGE_OUT] = concat(&header(&self.change, self.asset), &self.change_hidden);
        if let Some(index) = self.call_index {
            inputs[R_VIEW] = concat(&tag_block(tags::VIEW), &self.sk);
            inputs[R_CALL] = concat(&call::view_key(&h, &self.sk), &call_block(index));
        }
        let p2 = p2_trace(inputs);

        let z: F = self.change.iter().copied().sum();
        let (inv, nz) = if z.is_zero() {
            (F::ZERO, F::ZERO)
        } else {
            (z.inverse(), F::ONE)
        };

        let mut values = vec![F::ZERO; rows * NUM_COLS];
        for row in 0..rows {
            let r = &mut values[row * NUM_COLS..(row + 1) * NUM_COLS];
            r[..P2].copy_from_slice(&p2.values[row * P2..(row + 1) * P2]);
            r[SK..SK + DIGEST].copy_from_slice(&self.sk);
            r[NK..NK + DIGEST].copy_from_slice(&nk);
            r[CM..CM + DIGEST].copy_from_slice(&cm);
            r[NOTE..NOTE + LIMBS].copy_from_slice(&self.note);
            r[CHANGE..CHANGE + LIMBS].copy_from_slice(&self.change);
            r[CARRY..CARRY + LIMBS - 1].copy_from_slice(&self.carries);
            r[INV] = inv;
            r[NZ] = nz;
            let p = row / 2;
            if row == row_in(p) && (R_MERKLE0..=R_ROOT).contains(&p) {
                let s = &self.path[p - R_MERKLE0];
                r[BIT] = F::from_bool(s.right);
                r[SIB..SIB + DIGEST].copy_from_slice(&s.sibling);
            }
            if row < 2 * LIMBS {
                let limb = if row < LIMBS {
                    self.note[row]
                } else {
                    self.change[row - LIMBS]
                };
                r[RB..POS].copy_from_slice(&limb_bits(limb));
            }
        }
        let mut reset = vec![F::ZERO; rows];
        reset[row_out(R_CM)] = F::ONE;
        let mut weight = vec![F::ZERO; rows];
        for (row, w) in level_weights(R_CM) {
            weight[row] = w;
        }
        positions(&mut values, NUM_COLS, POS, BIT, &reset, &weight);
        RowMajorMatrix::new(values, NUM_COLS)
    }
}
