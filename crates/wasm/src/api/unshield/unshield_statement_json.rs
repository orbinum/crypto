//! `UnshieldStatementJson`: the statement the wallet gets back and the runtime checks,
//! `{ air, root, tree, nullifier, amount, fee, asset, changeCommitment, recipient, memoHash,
//! call }`, built from the AIR's `UnshieldPublic`. `parse` refuses a statement whose
//! `air` is not the one its `call` implies before decoding the rest.

use orbinum_air::unshield;
use serde::{Deserialize, Serialize};

use crate::api::encoding::{bytes32, digest, hex_digest, u128_of};
use crate::api::error::{Error, Result};

#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UnshieldStatementJson {
    pub air: String,
    pub root: String,
    pub tree: u32,
    pub nullifier: String,
    pub amount: String,
    pub fee: String,
    pub asset: u32,
    pub change_commitment: Option<String>,
    pub recipient: String,
    pub memo_hash: String,
    #[serde(default)]
    pub call: Option<String>,
}

impl From<&unshield::UnshieldPublic> for UnshieldStatementJson {
    fn from(s: &unshield::UnshieldPublic) -> Self {
        Self {
            air: s.kind().air_id().into(),
            root: hex_digest(&s.root),
            tree: s.tree,
            nullifier: hex_digest(&s.nullifier),
            amount: s.amount.to_string(),
            fee: s.fee.to_string(),
            asset: s.asset,
            change_commitment: s.change_commitment.as_ref().map(hex_digest),
            recipient: hex::encode(s.recipient),
            memo_hash: hex::encode(s.memo_hash),
            call: s.call.as_ref().map(hex_digest),
        }
    }
}

impl UnshieldStatementJson {
    pub(super) fn parse(&self) -> Result<unshield::UnshieldPublic> {
        let call = self
            .call
            .as_deref()
            .map(|c| digest(c, "call"))
            .transpose()?;
        let kind = if call.is_some() {
            unshield::Kind::Call
        } else {
            unshield::Kind::Plain
        };
        if self.air != kind.air_id() {
            return Err(Error(format!(
                "statement is for {}, not {}",
                self.air,
                kind.air_id()
            )));
        }
        Ok(unshield::UnshieldPublic {
            root: digest(&self.root, "root")?,
            tree: self.tree,
            nullifier: digest(&self.nullifier, "nullifier")?,
            amount: u128_of(&self.amount, "amount")?,
            fee: u128_of(&self.fee, "fee")?,
            asset: self.asset,
            change_commitment: self
                .change_commitment
                .as_deref()
                .map(|c| digest(c, "changeCommitment"))
                .transpose()?,
            recipient: bytes32(&self.recipient, "recipient")?,
            memo_hash: bytes32(&self.memo_hash, "memoHash")?,
            call,
        })
    }
}
