//! `prove_unshield`: the statement (`UnshieldStatementJson`) and proof of a witness
//! (`UnshieldWitnessJson`), with the caller's entropy.

use orbinum_air::unshield;

use super::unshield_statement_json::UnshieldStatementJson;
use super::unshield_witness_json::UnshieldWitnessJson;
use crate::api::encoding::{entropy, json};
use crate::api::error::{err, Result};

pub fn prove_unshield(witness: &str, entropy_bytes: &[u8]) -> Result<(String, Vec<u8>)> {
    let w = json::<UnshieldWitnessJson>(witness, "witness")?.parse()?;
    let (s, proof) = unshield::prove(&w, entropy(entropy_bytes)?).map_err(|e| err("prove", e))?;
    Ok((
        serde_json::to_string(&UnshieldStatementJson::from(&s)).expect("serializable"),
        proof,
    ))
}
