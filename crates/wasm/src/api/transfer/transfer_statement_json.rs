//! `TransferStatementJson`: the statement the wallet gets back and the runtime checks,
//! `{ air, roots, trees, nullifiers, commitments, asset, fee, memoHash }`, built from the
//! AIR's `TransferPublic`. `parse` refuses a statement whose `air` is not its shape's
//! before decoding the rest.

use orbinum_air::transfer::{self, Shape};
use serde::{Deserialize, Serialize};

use super::each::each;
use super::shape::shape;
use crate::api::encoding::{bytes32, digest, hex_digest, u128_of};
use crate::api::error::{Error, Result};

#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TransferStatementJson {
    pub air: String,
    pub roots: Vec<String>,
    pub trees: Vec<u32>,
    pub nullifiers: Vec<String>,
    pub commitments: Vec<String>,
    pub asset: u32,
    pub fee: String,
    pub memo_hash: String,
}

impl From<&transfer::TransferPublic> for TransferStatementJson {
    fn from(s: &transfer::TransferPublic) -> Self {
        let air = s.shape().map(Shape::air_id).unwrap_or_default();
        Self {
            air: air.into(),
            roots: s.roots.iter().map(hex_digest).collect(),
            trees: s.trees.clone(),
            nullifiers: s.nullifiers.iter().map(hex_digest).collect(),
            commitments: s.commitments.iter().map(hex_digest).collect(),
            asset: s.asset,
            fee: s.fee.to_string(),
            memo_hash: hex::encode(s.memo_hash),
        }
    }
}

impl TransferStatementJson {
    pub(super) fn parse(&self) -> Result<transfer::TransferPublic> {
        let shape = shape(self.roots.len(), self.commitments.len())?;
        if self.air != shape.air_id() {
            return Err(Error(format!(
                "statement is for {}, not {}",
                self.air,
                shape.air_id()
            )));
        }
        Ok(transfer::TransferPublic {
            roots: each(&self.roots, |r| digest(r, "root"))?,
            trees: self.trees.clone(),
            nullifiers: each(&self.nullifiers, |r| digest(r, "nullifier"))?,
            commitments: each(&self.commitments, |r| digest(r, "commitment"))?,
            asset: self.asset,
            fee: u128_of(&self.fee, "fee")?,
            memo_hash: bytes32(&self.memo_hash, "memoHash")?,
        })
    }
}
