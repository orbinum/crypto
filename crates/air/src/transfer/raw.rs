//! `RawTransfer`: the field form, with free limbs, carries and inverses: soundness
//! tests use it to build consistent malicious traces.
//!
//! `out_hidden`: `C(owner_j, blinding_j)` of each output. `carries`: signed, as
//! field elements.
//!
//! `input_commitment`, `output_commitment`: input i's and output j's commitment.
//! `is_real`: input i has a nonzero limb.
//!
//! `public_values`: the public values these inputs imply, with each dummy's own
//! root and a zero nullifier, for soundness tests. It skips the statement's
//! checks.

use alloc::vec::Vec;

use orbinum_primitives::merkle::{self, PathStep};
use orbinum_primitives::value::LIMBS;
use orbinum_primitives::{note, Digest, Hasher, DIGEST_ELEMS as DIGEST, F};
use p3_field::{Field, PrimeCharacteristicRing};

use super::shape::Shape;
use crate::common::{bytes_to_limbs16, header};

#[derive(Clone, Debug)]
pub struct RawTransfer {
    pub shape: Shape,
    pub sk: Vec<Digest>,
    pub blinding: Vec<Digest>,
    pub path: Vec<Vec<PathStep>>,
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

    fn is_real(&self, i: usize) -> bool {
        self.input[i].iter().any(|x| !x.is_zero())
    }

    pub fn public_values(&self) -> Vec<F> {
        let h = Hasher::new();
        let n = self.shape.notes();
        let mut pv = Vec::with_capacity(self.shape.num_pv());
        let cms: Vec<Digest> = (0..n).map(|i| self.input_commitment(&h, i)).collect();
        for (cm, path) in cms.iter().zip(&self.path) {
            pv.extend(path.iter().fold(*cm, |cur, s| merkle::step(&h, &cur, s)));
        }
        for (i, (cm, sk)) in cms.iter().zip(&self.sk).enumerate() {
            pv.extend(if self.is_real(i) {
                note::nullifier(&h, cm, sk)
            } else {
                [F::ZERO; DIGEST]
            });
        }
        for j in 0..n {
            pv.extend(self.output_commitment(&h, j));
        }
        pv.push(self.asset);
        pv.extend(self.fee);
        pv.extend(bytes_to_limbs16(&self.memo_hash));
        pv
    }
}
