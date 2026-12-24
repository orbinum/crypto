//! `prove_unshield`: the statement (`UnshieldStatementJson`) and proof of a witness
//! (`UnshieldWitnessJson`) on the chain whose genesis hash is `chain` (hex, 32 bytes),
//! with the caller's entropy.

use orbinum_air::unshield;

use super::unshield_statement_json::UnshieldStatementJson;
use super::unshield_witness_json::UnshieldWitnessJson;
use crate::api::encoding::{bytes32, entropy, json};
use crate::api::error::{err, Result};

pub fn prove_unshield(
    witness: &str,
    chain: &str,
    entropy_bytes: &[u8],
) -> Result<(String, Vec<u8>)> {
    let w = json::<UnshieldWitnessJson>(witness, "witness")?.parse()?;
    let chain = bytes32(chain, "chain")?;
    let (s, proof) =
        unshield::prove(&w, &chain, entropy(entropy_bytes)?).map_err(|e| err("prove", e))?;
    Ok((
        serde_json::to_string(&UnshieldStatementJson::from(&s)).expect("serializable"),
        proof,
    ))
}
