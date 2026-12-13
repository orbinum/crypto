//! `TransferPublic`: what the pallet knows and checks. A zero in `nullifiers` marks a
//! dummy input.
//!
//! `shape`: the shape of its lists, `WrongShape` unless all three have N entries
//! of one shape.
//!
//! `public_values` refuses, before any proof is read, what the circuit leaves to
//! the statement:
//!
//! - a shape other than 2, 4 or 8, or lists of different lengths;
//! - an asset id that is not a canonical field element;
//! - no real input (every nullifier zero): outputs backed by nothing;
//! - a dummy whose root is not the first real input's: the circuit leaves a
//!   dummy's root free;
//! - two equal real nullifiers: the same note spent twice in one transfer.
//!
//! The pallet still checks that every real root is known and no real nullifier is
//! spent.

use alloc::vec::Vec;

use orbinum_primitives::value::limbs;
use orbinum_primitives::{Digest, F};
use p3_field::{Field, PrimeCharacteristicRing, PrimeField32};

use super::shape::Shape;
use super::statement_error::StatementError;
use crate::common::bytes_to_limbs16;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferPublic {
    pub roots: Vec<Digest>,
    pub nullifiers: Vec<Digest>,
    pub commitments: Vec<Digest>,
    pub asset: u32,
    pub fee: u128,
    pub memo_hash: [u8; 32],
}

impl TransferPublic {
    pub fn shape(&self) -> Result<Shape, StatementError> {
        let shape = Shape::of(self.roots.len()).ok_or(StatementError::WrongShape)?;
        if self.nullifiers.len() != shape.notes() || self.commitments.len() != shape.notes() {
            return Err(StatementError::WrongShape);
        }
        Ok(shape)
    }

    pub fn public_values(&self) -> Result<Vec<F>, StatementError> {
        let shape = self.shape()?;
        if self.asset >= F::ORDER_U32 {
            return Err(StatementError::AssetOutOfRange);
        }
        let real = |i: usize| self.nullifiers[i].iter().any(|x| !x.is_zero());
        let first = (0..shape.notes())
            .find(|&i| real(i))
            .ok_or(StatementError::NoRealInput)?;
        for i in 0..shape.notes() {
            if !real(i) && self.roots[i] != self.roots[first] {
                return Err(StatementError::DummyRoot);
            }
            for j in i + 1..shape.notes() {
                if real(i) && self.nullifiers[i] == self.nullifiers[j] {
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
        debug_assert_eq!(pv.len(), shape.num_pv());
        Ok(pv)
    }
}
