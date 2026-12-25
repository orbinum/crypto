//! `UnshieldPublic`: what the pallet knows and checks, built from the extrinsic and
//! never from the witness.
//!
//! `change_commitment`: `None` when the whole note leaves the pool. An all-zero
//! commitment is how the AIR encodes "no change", so `Some(0)` is refused
//! (`ZeroChangeCommitment`), as is an asset id that is not a canonical field
//! element (`AssetOutOfRange`).
//!
//! `call`: the call digest of a bound spend into a keyless call account, `None`
//! for any other spend; it selects the statement's `Kind` and follows the plain
//! public values.
//!
//! `tree`: the index of the pool's tree `root` belongs to; the pallet takes it from the
//! root it accepts, and the nullifier hashes it.
//!
//! `kind`: `Kind::Call` with a call digest, `Kind::Plain` without. `public_values`:
//! the AIR's public values, in its order (`layout`).

use alloc::vec::Vec;

use orbinum_primitives::value::limbs;
use orbinum_primitives::{Digest, DIGEST_ELEMS as DIGEST, F};
use p3_field::{Field, PrimeCharacteristicRing, PrimeField32};

use super::kind::Kind;
use super::statement_error::StatementError;
use crate::common::bytes_to_limbs16;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnshieldPublic {
    pub root: Digest,
    pub tree: u32,
    pub nullifier: Digest,
    pub amount: u128,
    pub fee: u128,
    pub asset: u32,
    pub change_commitment: Option<Digest>,
    pub recipient: [u8; 32],
    pub memo_hash: [u8; 32],
    pub call: Option<Digest>,
}

impl UnshieldPublic {
    pub fn kind(&self) -> Kind {
        if self.call.is_some() {
            Kind::Call
        } else {
            Kind::Plain
        }
    }

    pub fn public_values(&self) -> Result<Vec<F>, StatementError> {
        if self.asset >= F::ORDER_U32 {
            return Err(StatementError::AssetOutOfRange);
        }
        if self.tree >= F::ORDER_U32 {
            return Err(StatementError::TreeOutOfRange);
        }
        let change = match self.change_commitment {
            Some(cm) if cm.iter().all(|x| x.is_zero()) => {
                return Err(StatementError::ZeroChangeCommitment)
            }
            Some(cm) => cm,
            None => [F::ZERO; DIGEST],
        };
        let mut pv = Vec::with_capacity(self.kind().num_pv());
        pv.extend(self.root);
        pv.extend(self.nullifier);
        pv.extend(limbs(self.amount));
        pv.extend(limbs(self.fee));
        pv.push(F::from_u32(self.asset));
        pv.extend(change);
        pv.extend(bytes_to_limbs16(&self.recipient));
        pv.extend(bytes_to_limbs16(&self.memo_hash));
        pv.push(F::from_u32(self.tree));
        if let Some(call) = self.call {
            pv.extend(call);
        }
        debug_assert_eq!(pv.len(), self.kind().num_pv());
        Ok(pv)
    }
}
