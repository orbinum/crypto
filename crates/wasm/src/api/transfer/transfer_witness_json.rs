//! `TransferWitnessJson`: the witness the wallet sends, `{ inputs, outputs, asset, fee,
//! memoHash }`. `parse` checks the shape before any note, then decodes every field.

use orbinum_air::transfer;
use serde::Deserialize;

use super::each::each;
use super::input_note_json::InputNoteJson;
use super::output_note_json::OutputNoteJson;
use super::shape::shape;
use crate::api::encoding::{bytes32, digest, u128_of};
use crate::api::error::Result;
use crate::api::path::path;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TransferWitnessJson {
    pub inputs: Vec<InputNoteJson>,
    pub outputs: Vec<OutputNoteJson>,
    pub asset: u32,
    pub fee: String,
    pub memo_hash: String,
}

impl TransferWitnessJson {
    pub(super) fn parse(&self) -> Result<transfer::TransferWitness> {
        shape(self.inputs.len(), self.outputs.len())?;
        Ok(transfer::TransferWitness {
            inputs: each(&self.inputs, |n| {
                Ok(transfer::InputNote {
                    value: u128_of(&n.value, "input value")?,
                    sk: digest(&n.sk, "input sk")?,
                    blinding: digest(&n.blinding, "input blinding")?,
                    path: path(&n.path)?,
                    tree: n.tree,
                })
            })?,
            outputs: each(&self.outputs, |n| {
                Ok(transfer::OutputNote {
                    value: u128_of(&n.value, "output value")?,
                    owner: digest(&n.owner, "output owner")?,
                    blinding: digest(&n.blinding, "output blinding")?,
                })
            })?,
            asset: self.asset,
            fee: u128_of(&self.fee, "fee")?,
            memo_hash: bytes32(&self.memo_hash, "memoHash")?,
        })
    }
}
