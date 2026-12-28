//! `UnshieldWitness`: an honest unshield, in integer form.
//!
//! `raw`: the field form, with the carries an honest prover computes; refuses a
//! witness that does not conserve value, an out-of-range asset, a path of the
//! wrong length or a call index that is not a canonical field element.
//!
//! `tree`: the index of the pool's tree `path` climbs.
//!
//! `call_index`: `Some(i)` for a bound spend into call account `i` of `sk`.
//!
//! `statement`: the statement this witness proves, refused as `public_values` refuses
//! it (a tree index at or above the field's order is `TreeOutOfRange`).

use alloc::vec::Vec;

use orbinum_primitives::merkle::{self, PathStep, TREE_DEPTH};
use orbinum_primitives::value::{limbs, LIMBS, LIMB_BITS};
use orbinum_primitives::{call, note, Digest, Hasher, F};
use p3_field::{PrimeCharacteristicRing, PrimeField32};

use super::raw::RawUnshield;
use super::unshield_public::UnshieldPublic;
use super::witness_error::WitnessError;

#[derive(Clone, Debug)]
pub struct UnshieldWitness {
    pub sk: Digest,
    pub note_value: u128,
    pub asset: u32,
    pub blinding: Digest,
    pub path: Vec<PathStep>,
    pub tree: u32,
    pub amount: u128,
    pub fee: u128,
    pub change_value: u128,
    pub change_owner: Digest,
    pub change_blinding: Digest,
    pub recipient: [u8; 32],
    pub memo_hash: [u8; 32],
    pub call_index: Option<u32>,
}

impl UnshieldWitness {
    pub fn raw(&self) -> Result<RawUnshield, WitnessError> {
        if Some(self.note_value)
            != self
                .amount
                .checked_add(self.fee)
                .and_then(|s| s.checked_add(self.change_value))
        {
            return Err(WitnessError::ValueNotConserved);
        }
        if self.asset >= F::ORDER_U32 {
            return Err(WitnessError::AssetOutOfRange);
        }
        if self.path.len() != TREE_DEPTH {
            return Err(WitnessError::WrongPathLength);
        }
        if self.tree >= F::ORDER_U32 {
            return Err(WitnessError::TreeOutOfRange);
        }
        if self.call_index.is_some_and(|i| i >= F::ORDER_U32) {
            return Err(WitnessError::CallIndexOutOfRange);
        }
        let u = |v: u128| limbs(v).map(|f| f.as_canonical_u32());
        let (a, f, c) = (u(self.amount), u(self.fee), u(self.change_value));
        let mut carries = [F::ZERO; LIMBS - 1];
        let mut carry = 0u32;
        for k in 0..LIMBS - 1 {
            carry = (a[k] + f[k] + c[k] + carry) >> LIMB_BITS;
            carries[k] = F::from_u32(carry);
        }
        Ok(RawUnshield {
            sk: self.sk,
            note: limbs(self.note_value),
            asset: F::from_u32(self.asset),
            blinding: self.blinding,
            path: self.path.clone(),
            tree: self.tree,
            amount: limbs(self.amount),
            fee: limbs(self.fee),
            change: limbs(self.change_value),
            carries,
            change_hidden: note::hidden_owner(
                &Hasher::new(),
                &self.change_owner,
                &self.change_blinding,
            ),
            recipient: self.recipient,
            memo_hash: self.memo_hash,
            call_index: self.call_index.map(F::from_u32),
        })
    }

    pub fn statement(&self) -> Result<UnshieldPublic, WitnessError> {
        let h = Hasher::new();
        let owner = note::owner(&h, &self.sk);
        let cm = note::commitment(&h, self.note_value, self.asset, &owner, &self.blinding)
            .map_err(|_| WitnessError::AssetOutOfRange)?;
        let change_commitment = if self.change_value == 0 {
            None
        } else {
            Some(
                note::commitment(
                    &h,
                    self.change_value,
                    self.asset,
                    &self.change_owner,
                    &self.change_blinding,
                )
                .map_err(|_| WitnessError::AssetOutOfRange)?,
            )
        };
        let call = self
            .call_index
            .map(|i| call::call_digest(&h, &call::view_key(&h, &self.sk), i))
            .transpose()
            .map_err(|_| WitnessError::CallIndexOutOfRange)?;
        let statement = UnshieldPublic {
            root: merkle::root(&h, &cm, &self.path).map_err(|_| WitnessError::WrongPathLength)?,
            tree: self.tree,
            nullifier: note::nullifier(
                &h,
                &cm,
                self.tree,
                merkle::position(&self.path),
                &note::nullifier_key(&h, &self.sk),
            ),
            amount: self.amount,
            fee: self.fee,
            asset: self.asset,
            change_commitment,
            recipient: self.recipient,
            memo_hash: self.memo_hash,
            call,
        };
        statement.public_values()?;
        Ok(statement)
    }
}
