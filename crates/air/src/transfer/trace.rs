//! `RawTransfer::trace`: the trace of a field-form witness, built without checking
//! anything: the permutation inputs pair by pair, the segment registers on each
//! note's rows, the running accumulators, the carry bits on every row, the Merkle
//! bit and sibling on the tree's input rows, the range bits on each note's range
//! rows, and the position column the AIR's recurrence rebuilds from each input's bits.
//! A carry outside its range has no encoding, so its bits rebuild another value.
//!
//! `Segment`: what a segment's rows hold in the registers.

use alloc::vec;
use alloc::vec::Vec;

use orbinum_primitives::value::LIMBS;
use orbinum_primitives::{tags, Hasher, DIGEST_ELEMS as DIGEST, F};
use p3_field::{Field, PrimeCharacteristicRing, PrimeField32};
use p3_matrix::dense::RowMajorMatrix;

use super::layout::*;
use super::raw::RawTransfer;
use super::row_in::row_in;
use super::row_out::row_out;
use crate::common::{
    concat, header, level_weights, limb_bits, merkle_input, nullifier_block, p2_trace, positions,
    tag_block, P2, WIDTH,
};

struct Segment {
    rows: core::ops::Range<usize>,
    sk: [F; DIGEST],
    nk: [F; DIGEST],
    cm: [F; DIGEST],
    limbs: [F; LIMBS],
}

impl RawTransfer {
    pub fn trace(&self, rows: usize) -> RowMajorMatrix<F> {
        let s = self.shape;
        let n = s.notes();
        assert!(rows.is_power_of_two() && rows > s.final_row());
        let h = Hasher::new();
        let width = s.num_cols();
        let mut inputs = vec![[F::ZERO; WIDTH]; rows / 2];
        let mut segments = Vec::with_capacity(2 * n);
        let mut merkle_rows = Vec::new();
        let mut range_rows = Vec::new();
        for i in 0..n {
            let b = s.perm_in(i);
            let owner = orbinum_primitives::note::owner(&h, &self.sk[i]);
            let hdr = header(&self.input[i], self.asset);
            let hidden = orbinum_primitives::note::hidden_owner(&h, &owner, &self.blinding[i]);
            let cm = h.compress(&hdr, &hidden);
            inputs[b + R_OWNER] = concat(&tag_block(tags::OWNER), &self.sk[i]);
            inputs[b + R_HIDDEN] = concat(&owner, &self.blinding[i]);
            inputs[b + R_CM] = concat(&hdr, &hidden);
            let mut cur = cm;
            for (level, step) in self.path[i].iter().enumerate() {
                inputs[b + R_MERKLE0 + level] = merkle_input(&cur, step);
                merkle_rows.push((row_in(b + R_MERKLE0 + level), *step));
                cur = orbinum_primitives::merkle::step(&h, &cur, step);
            }
            let nk = orbinum_primitives::note::nullifier_key(&h, &self.sk[i]);
            let nf_block = nullifier_block(
                orbinum_primitives::merkle::position(&self.path[i]),
                self.tree[i],
            );
            let u = h.compress(&nf_block, &cm);
            inputs[b + R_NK] = concat(&tag_block(tags::NULLIFIER_KEY), &self.sk[i]);
            inputs[b + R_NF_IN] = concat(&nf_block, &cm);
            inputs[b + R_NF_OUT] = concat(&u, &nk);
            let start = row_in(b);
            for k in 0..LIMBS {
                range_rows.push((start + RANGE_OFFSET_IN + k, self.input[i][k]));
            }
            segments.push(Segment {
                rows: start..row_in(b + INPUT_PERMS),
                sk: self.sk[i],
                nk,
                cm,
                limbs: self.input[i],
            });
        }
        for j in 0..n {
            let b = s.perm_out(j);
            inputs[b] = concat(&header(&self.output[j], self.asset), &self.out_hidden[j]);
            let start = row_in(b);
            for k in 0..LIMBS {
                range_rows.push((start + RANGE_OFFSET_OUT + k, self.output[j][k]));
            }
            segments.push(Segment {
                rows: start..row_in(b + OUTPUT_PERMS),
                sk: [F::ZERO; DIGEST],
                nk: [F::ZERO; DIGEST],
                cm: [F::ZERO; DIGEST],
                limbs: self.output[j],
            });
        }
        let p2 = p2_trace(inputs);

        let cbits = s.carry_bits();
        let carry_bits: Vec<F> = self
            .carries
            .iter()
            .flat_map(|c| {
                let v = (*c + F::from_u32(s.carry_offset())).as_canonical_u32();
                (0..cbits).map(move |b| F::from_u32((v >> b) & 1))
            })
            .collect();
        let add_in: Vec<usize> = (0..n).map(|i| row_in(s.perm_in(i))).collect();
        let add_out: Vec<usize> = (0..n).map(|j| row_in(s.perm_out(j))).collect();

        let mut values = vec![F::ZERO; rows * width];
        let mut acc_in = [F::ZERO; LIMBS];
        let mut acc_out = [F::ZERO; LIMBS];
        for row in 0..rows {
            let r = &mut values[row * width..(row + 1) * width];
            r[..P2].copy_from_slice(&p2.values[row * P2..(row + 1) * P2]);
            if let Some(seg) = segments.iter().find(|g| g.rows.contains(&row)) {
                r[SK..SK + DIGEST].copy_from_slice(&seg.sk);
                r[NK..NK + DIGEST].copy_from_slice(&seg.nk);
                r[CM..CM + DIGEST].copy_from_slice(&seg.cm);
                r[LIMB..LIMB + LIMBS].copy_from_slice(&seg.limbs);
                let z: F = seg.limbs.iter().copied().sum();
                if !z.is_zero() {
                    r[INV] = z.inverse();
                    r[NZ] = F::ONE;
                }
            }
            r[ACC_IN..ACC_IN + LIMBS].copy_from_slice(&acc_in);
            r[ACC_OUT..ACC_OUT + LIMBS].copy_from_slice(&acc_out);
            if add_in.contains(&row) {
                acc_in
                    .iter_mut()
                    .zip(&r[LIMB..LIMB + LIMBS])
                    .for_each(|(a, l)| *a += *l);
            }
            if add_out.contains(&row) {
                acc_out
                    .iter_mut()
                    .zip(&r[LIMB..LIMB + LIMBS])
                    .for_each(|(a, l)| *a += *l);
            }
            r[CB..s.bit()].copy_from_slice(&carry_bits);
            if let Some((_, step)) = merkle_rows.iter().find(|m| m.0 == row) {
                r[s.bit()] = F::from_bool(step.right);
                r[s.sib()..s.sib() + DIGEST].copy_from_slice(&step.sibling);
            }
            if let Some(&(_, limb)) = range_rows.iter().find(|m| m.0 == row) {
                r[s.rb()..s.pos()].copy_from_slice(&limb_bits(limb));
            }
        }
        let mut reset = vec![F::ZERO; rows];
        let mut weight = vec![F::ZERO; rows];
        for i in 0..n {
            reset[row_out(s.perm_in(i) + R_CM)] = F::ONE;
            for (row, w) in level_weights(s.perm_in(i) + R_CM) {
                weight[row] = w;
            }
        }
        positions(&mut values, width, s.pos(), s.bit(), &reset, &weight);
        RowMajorMatrix::new(values, width)
    }
}
