//! `verify_transfer`: a proof checked against its statement (`TransferStatementJson`)
//! on the chain whose genesis hash is `chain` (hex, 32 bytes).
//! It keeps the three transfer AIRs built after the first call.

use std::sync::OnceLock;

use orbinum_air::transfer;

use super::transfer_statement_json::TransferStatementJson;
use crate::api::encoding::{bytes32, json};
use crate::api::error::{err, Result};

pub fn verify_transfer(statement: &str, chain: &str, proof: &[u8]) -> Result<()> {
    static VERIFIER: OnceLock<transfer::Verifier> = OnceLock::new();
    let s = json::<TransferStatementJson>(statement, "statement")?.parse()?;
    let chain = bytes32(chain, "chain")?;
    VERIFIER
        .get_or_init(transfer::Verifier::new)
        .verify(&s, &chain, proof)
        .map_err(|e| err("verify", e))
}
