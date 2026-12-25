//! `TransferWitness`: an honest transfer, in integer form.
//!
//! `shape`: the witness's `Shape`, refused (`WrongShape`) when it has none. `sums`:
//! the inputs' total and the outputs' plus the fee, `None` past u128.
//!
//! `raw`: the field form, with the signed carries an honest prover computes. The
//! shape is the number of inputs, which must equal the number of outputs.
//!
//! `statement`: the statement as the pallet will see it: every input's nullifier,
//! a dummy's too, and a dummy's root and tree repeating the first real input's (`raw`
//! gives a dummy that tree, so its nullifier hashes it). Refuses a
//! transfer with no real input (`NoRealInput`: an honest one spends a note) and
//! two inputs with one nullifier (`SameNoteTwice`).

use alloc::vec::Vec;

use orbinum_primitives::merkle::{self, TREE_DEPTH};
use orbinum_primitives::value::{limbs, LIMBS, LIMB_BITS};
use orbinum_primitives::{note, Hasher, F};
use p3_field::{PrimeCharacteristicRing, PrimeField32};

use super::input_note::InputNote;
use super::output_note::OutputNote;
use super::raw::RawTransfer;
use super::shape::Shape;
use super::statement_error::StatementError;
use super::transfer_public::TransferPublic;
use super::witness_error::WitnessError;

#[derive(Clone, Debug)]
pub struct TransferWitness {
    pub inputs: Vec<InputNote>,
    pub outputs: Vec<OutputNote>,
    pub asset: u32,
    pub fee: u128,
    pub memo_hash: [u8; 32],
}

impl TransferWitness {
    pub fn shape(&self) -> Result<Shape, WitnessError> {
        let shape = Shape::of(self.inputs.len()).ok_or(WitnessError::WrongShape)?;
        if self.outputs.len() != shape.notes() {
            return Err(WitnessError::WrongShape);
        }
        Ok(shape)
    }

    fn sums(&self) -> Option<(u128, u128)> {
        let ins = self
            .inputs
            .iter()
            .try_fold(0u128, |a, x| a.checked_add(x.value))?;
        let outs = self
            .outputs
            .iter()
            .try_fold(self.fee, |a, x| a.checked_add(x.value))?;
        Some((ins, outs))
    }

    pub fn raw(&self) -> Result<RawTransfer, WitnessError> {
        let shape = self.shape()?;
        match self.sums() {
            Some((a, b)) if a == b => {}
            _ => return Err(WitnessError::ValueNotConserved),
        }
        if self.asset >= F::ORDER_U32 {
            return Err(WitnessError::AssetOutOfRange);
        }
        if self.inputs.iter().any(|n| n.path.len() != TREE_DEPTH) {
            return Err(WitnessError::WrongPathLength);
        }
        if self.inputs.iter().any(|n| n.tree >= F::ORDER_U32) {
            return Err(WitnessError::TreeOutOfRange);
        }
        let first_tree = self.inputs.iter().find(|x| x.value != 0).map(|x| x.tree);
        let u = |v: u128| limbs(v).map(|f| f.as_canonical_u32() as i64);
        let mut d = u(self.fee);
        for o in &self.outputs {
            d.iter_mut().zip(u(o.value)).for_each(|(a, b)| *a += b);
        }
        for i in &self.inputs {
            d.iter_mut().zip(u(i.value)).for_each(|(a, b)| *a -= b);
        }
        let mut carries = [F::ZERO; LIMBS - 1];
        let mut carry = 0i64;
        for k in 0..LIMBS - 1 {
            let t = d[k] + carry;
            debug_assert_eq!(t % (1 << LIMB_BITS), 0);
            carry = t >> LIMB_BITS;
            carries[k] = F::from_i64(carry);
        }
        let h = Hasher::new();
        Ok(RawTransfer {
            shape,
            sk: self.inputs.iter().map(|x| x.sk).collect(),
            blinding: self.inputs.iter().map(|x| x.blinding).collect(),
            path: self.inputs.iter().map(|x| x.path.clone()).collect(),
            tree: self
                .inputs
                .iter()
                .map(|x| match first_tree {
                    Some(t) if x.value == 0 => t,
                    _ => x.tree,
                })
                .collect(),
            input: self.inputs.iter().map(|x| limbs(x.value)).collect(),
            output: self.outputs.iter().map(|o| limbs(o.value)).collect(),
            out_hidden: self
                .outputs
                .iter()
                .map(|o| note::hidden_owner(&h, &o.owner, &o.blinding))
                .collect(),
            asset: F::from_u32(self.asset),
            fee: limbs(self.fee),
            carries,
            memo_hash: self.memo_hash,
        })
    }

    pub fn statement(&self) -> Result<TransferPublic, WitnessError> {
        let raw = self.raw()?;
        let n = raw.shape.notes();
        let real: Vec<bool> = self.inputs.iter().map(|x| x.value != 0).collect();
        let first = real
            .iter()
            .position(|&r| r)
            .ok_or(WitnessError::NoRealInput)?;
        let h = Hasher::new();
        let mut roots = Vec::with_capacity(n);
        let mut nullifiers = Vec::with_capacity(n);
        for i in 0..n {
            let cm = raw.input_commitment(&h, i);
            roots.push(
                merkle::root(&h, &cm, &raw.path[i]).map_err(|_| WitnessError::WrongPathLength)?,
            );
            nullifiers.push(note::nullifier(
                &h,
                &cm,
                raw.tree[i],
                merkle::position(&raw.path[i]),
                &note::nullifier_key(&h, &raw.sk[i]),
            ));
        }
        let first_root = roots[first];
        for (root, _) in roots.iter_mut().zip(&real).filter(|(_, &r)| !r) {
            *root = first_root;
        }
        let statement = TransferPublic {
            roots,
            trees: raw.tree.clone(),
            nullifiers,
            commitments: (0..n).map(|j| raw.output_commitment(&h, j)).collect(),
            asset: self.asset,
            fee: self.fee,
            memo_hash: self.memo_hash,
        };
        match statement.public_values() {
            Ok(_) => Ok(statement),
            Err(StatementError::SameNoteTwice) => Err(WitnessError::SameNoteTwice),
            Err(StatementError::AssetOutOfRange) => Err(WitnessError::AssetOutOfRange),
            Err(StatementError::TreeOutOfRange) => Err(WitnessError::TreeOutOfRange),
            Err(StatementError::WrongShape) => Err(WitnessError::WrongShape),
        }
    }
}
