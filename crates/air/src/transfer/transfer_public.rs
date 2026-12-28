//! `TransferPublic`: what the pallet knows and checks. Nothing in it tells a dummy
//! input from a real one.
//!
//! `shape`: the shape of its lists, `WrongShape` unless all three have N entries
//! of one shape.
//!
//! `public_values` refuses, before any proof is read, what the circuit leaves to
//! the statement:
//!
//! - a shape other than 2, 4 or 8, or lists of different lengths;
//! - an asset id or a tree index that is not a canonical field element;
//! - two equal nullifiers: the same note spent twice in one transfer.
//!
//! `trees`: the index of the pool's tree each root belongs to, which each nullifier
//! hashes. The pallet still checks that every root is known as a root of its tree (the
//! circuit leaves a dummy's free) and no nullifier is spent.

use alloc::vec::Vec;

use orbinum_primitives::value::limbs;
use orbinum_primitives::{Digest, F};
use p3_field::{PrimeCharacteristicRing, PrimeField32};

use super::shape::Shape;
use super::statement_error::StatementError;
use crate::common::bytes_to_limbs16;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferPublic {
    pub roots: Vec<Digest>,
    pub trees: Vec<u32>,
    pub nullifiers: Vec<Digest>,
    pub commitments: Vec<Digest>,
    pub asset: u32,
    pub fee: u128,
    pub memo_hash: [u8; 32],
}

impl TransferPublic {
    pub fn shape(&self) -> Result<Shape, StatementError> {
        let shape = Shape::of(self.roots.len()).ok_or(StatementError::WrongShape)?;
        if self.nullifiers.len() != shape.notes()
            || self.commitments.len() != shape.notes()
            || self.trees.len() != shape.notes()
        {
            return Err(StatementError::WrongShape);
        }
        Ok(shape)
    }

    pub fn public_values(&self) -> Result<Vec<F>, StatementError> {
        let shape = self.shape()?;
        if self.asset >= F::ORDER_U32 {
            return Err(StatementError::AssetOutOfRange);
        }
        if self.trees.iter().any(|&t| t >= F::ORDER_U32) {
            return Err(StatementError::TreeOutOfRange);
        }
        for i in 0..shape.notes() {
            for j in i + 1..shape.notes() {
                if self.nullifiers[i] == self.nullifiers[j] {
                    return Err(StatementError::SameNoteTwice);
                }
            }
        }
        let mut pv = Vec::with_capacity(shape.num_pv());
        self.roots.iter().for_each(|d| pv.extend(*d));
        self.nullifiers.iter().for_each(|d| pv.extend(*d));
        self.commitments.iter().for_each(|d| pv.extend(*d));
        pv.push(F::from_u32(self.asset));
        pv.extend(limbs(self.fee));
        pv.extend(bytes_to_limbs16(&self.memo_hash));
        pv.extend(self.trees.iter().map(|&t| F::from_u32(t)));
        debug_assert_eq!(pv.len(), shape.num_pv());
        Ok(pv)
    }
}
