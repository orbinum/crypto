//! `UnshieldWitnessJson`: the witness the wallet sends: the note spent (`sk`,
//! `noteValue`, `asset`, `blinding`, `path`, and `tree`, the pool's tree the path climbs),
//! what leaves (`amount`, `fee`,
//! `recipient`, `memoHash`), the change note (`changeValue`, `changeOwner`,
//! `changeBlinding`) and, for a call spend, `callIndex`. `parse` decodes every field.

use orbinum_air::unshield;
use serde::Deserialize;

use crate::api::encoding::{bytes32, digest, u128_of};
use crate::api::error::Result;
use crate::api::path::{path, PathStepJson};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UnshieldWitnessJson {
    pub sk: String,
    pub note_value: String,
    pub asset: u32,
    pub blinding: String,
    pub path: Vec<PathStepJson>,
    pub tree: u32,
    pub amount: String,
    pub fee: String,
    pub change_value: String,
    pub change_owner: String,
    pub change_blinding: String,
    pub recipient: String,
    pub memo_hash: String,
    #[serde(default)]
    pub call_index: Option<u32>,
}

impl UnshieldWitnessJson {
    pub(super) fn parse(&self) -> Result<unshield::UnshieldWitness> {
        Ok(unshield::UnshieldWitness {
            sk: digest(&self.sk, "sk")?,
            note_value: u128_of(&self.note_value, "noteValue")?,
            asset: self.asset,
            blinding: digest(&self.blinding, "blinding")?,
            path: path(&self.path)?,
            tree: self.tree,
            amount: u128_of(&self.amount, "amount")?,
            fee: u128_of(&self.fee, "fee")?,
            change_value: u128_of(&self.change_value, "changeValue")?,
            change_owner: digest(&self.change_owner, "changeOwner")?,
            change_blinding: digest(&self.change_blinding, "changeBlinding")?,
            recipient: bytes32(&self.recipient, "recipient")?,
            memo_hash: bytes32(&self.memo_hash, "memoHash")?,
            call_index: self.call_index,
        })
    }
}
