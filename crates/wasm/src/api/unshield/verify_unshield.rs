//! `verify_unshield`: a proof checked against its statement (`UnshieldStatementJson`)
//! on the chain whose genesis hash is `chain` (hex, 32 bytes).

use orbinum_air::unshield;

use super::unshield_statement_json::UnshieldStatementJson;
use crate::api::encoding::{bytes32, json};
use crate::api::error::{err, Result};

pub fn verify_unshield(statement: &str, chain: &str, proof: &[u8]) -> Result<()> {
    let s = json::<UnshieldStatementJson>(statement, "statement")?.parse()?;
    let chain = bytes32(chain, "chain")?;
    unshield::verify(&s, &chain, proof).map_err(|e| err("verify", e))
}
