//! `verify_transfer`: a proof checked against its statement (`TransferStatementJson`).
//! It keeps the three transfer AIRs built after the first call.

use std::sync::OnceLock;

use orbinum_air::transfer;

use super::transfer_statement_json::TransferStatementJson;
use crate::api::encoding::json;
use crate::api::error::{err, Result};

pub fn verify_transfer(statement: &str, proof: &[u8]) -> Result<()> {
    static VERIFIER: OnceLock<transfer::Verifier> = OnceLock::new();
    let s = json::<TransferStatementJson>(statement, "statement")?.parse()?;
    VERIFIER
        .get_or_init(transfer::Verifier::new)
        .verify(&s, proof)
        .map_err(|e| err("verify", e))
}
