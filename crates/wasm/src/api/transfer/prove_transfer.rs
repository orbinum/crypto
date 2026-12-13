//! `prove_transfer`: the statement (`TransferStatementJson`) and proof of a witness
//! (`TransferWitnessJson`), with the caller's entropy.

use orbinum_air::transfer;

use super::transfer_statement_json::TransferStatementJson;
use super::transfer_witness_json::TransferWitnessJson;
use crate::api::encoding::{entropy, json};
use crate::api::error::{err, Result};

pub fn prove_transfer(witness: &str, entropy_bytes: &[u8]) -> Result<(String, Vec<u8>)> {
    let w = json::<TransferWitnessJson>(witness, "witness")?.parse()?;
    let (s, proof) = transfer::prove(&w, entropy(entropy_bytes)?).map_err(|e| err("prove", e))?;
    Ok((
        serde_json::to_string(&TransferStatementJson::from(&s)).expect("serializable"),
        proof,
    ))
}
