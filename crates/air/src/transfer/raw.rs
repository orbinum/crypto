//! `RawTransfer`: the field form, with free limbs, carries and inverses: soundness
//! tests use it to build consistent malicious traces.
//!
//! `out_hidden`: `C(owner_j, blinding_j)` of each output. `carries`: signed, as
//! field elements. `tree`: the index of the tree each input's path climbs, which its
//! nullifier hashes and the public values carry.
//!
//! `input_commitment`, `output_commitment`: input i's and output j's commitment.
//!
//! `public_values`: the public values these inputs imply, with each dummy's own
//! root, for soundness tests. It skips the statement's checks.

use alloc::vec::Vec;

use orbinum_primitives::merkle::{self, PathStep};
use orbinum_primitives::value::LIMBS;
use orbinum_primitives::{note, Digest, Hasher, F};
use p3_field::PrimeCharacteristicRing;

use super::shape::Shape;
use crate::common::{bytes_to_limbs16, header};

#[derive(Clone, Debug)]
pub struct RawTransfer {
    pub shape: Shape,
    pub sk: Vec<Digest>,
    pub blinding: Vec<Digest>,
    pub path: Vec<Vec<PathStep>>,
    pub tree: Vec<u32>,
    pub input: Vec<[F; LIMBS]>,
    pub output: Vec<[F; LIMBS]>,
    pub out_hidden: Vec<Digest>,
    pub asset: F,
    pub fee: [F; LIMBS],
    pub carries: [F; LIMBS - 1],
    pub memo_hash: [u8; 32],
}

impl RawTransfer {
    pub fn input_commitment(&self, h: &Hasher, i: usize) -> Digest {
        let owner = note::owner(h, &self.sk[i]);
        h.compress(
            &header(&self.input[i], self.asset),
            &note::hidden_owner(h, &owner, &self.blinding[i]),
        )
    }

    pub fn output_commitment(&self, h: &Hasher, j: usize) -> Digest {
        h.compress(&header(&self.output[j], self.asset), &self.out_hidden[j])
    }

    pub fn public_values(&self) -> Vec<F> {
        let h = Hasher::new();
        let n = self.shape.notes();
        let mut pv = Vec::with_capacity(self.shape.num_pv());
        let cms: Vec<Digest> = (0..n).map(|i| self.input_commitment(&h, i)).collect();
        for (cm, path) in cms.iter().zip(&self.path) {
            pv.extend(path.iter().fold(*cm, |cur, s| merkle::step(&h, &cur, s)));
        }
        for (((cm, sk), path), tree) in cms.iter().zip(&self.sk).zip(&self.path).zip(&self.tree) {
            pv.extend(note::nullifier(
                &h,
                cm,
                *tree,
                merkle::position(path),
                &note::nullifier_key(&h, sk),
            ));
        }
        for j in 0..n {
            pv.extend(self.output_commitment(&h, j));
        }
        pv.push(self.asset);
        pv.extend(self.fee);
        pv.extend(bytes_to_limbs16(&self.memo_hash));
        pv.extend(self.tree.iter().map(|&t| F::from_u32(t)));
        pv
    }
}
