//! `verify_unshield`: a proof checked against its statement (`UnshieldStatementJson`).

use orbinum_air::unshield;

use super::unshield_statement_json::UnshieldStatementJson;
use crate::api::encoding::json;
use crate::api::error::{err, Result};

pub fn verify_unshield(statement: &str, proof: &[u8]) -> Result<()> {
    let s = json::<UnshieldStatementJson>(statement, "statement")?.parse()?;
    unshield::verify(&s, proof).map_err(|e| err("verify", e))
}
