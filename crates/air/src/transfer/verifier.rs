//! `Verifier`: the three transfer AIRs, built once. Building one (round constants and
//! periodic selectors) costs more than verifying a proof (~3.4 ms against ~2 ms
//! natively), so a node keeps a `Verifier` and calls `Verifier::verify`; `verify`
//! builds the AIR it needs each time.

use super::air::TransferAir;
use super::shape::Shape;
use super::transfer_public::TransferPublic;
use super::verify_error::VerifyError;
use super::verify_with::verify_with;
use crate::config::CHAIN_ID_BYTES;

pub struct Verifier {
    airs: [TransferAir; 3],
}

impl Default for Verifier {
    fn default() -> Self {
        Self::new()
    }
}

impl Verifier {
    pub fn new() -> Self {
        Self {
            airs: Shape::ALL.map(TransferAir::new),
        }
    }

    pub fn verify(
        &self,
        statement: &TransferPublic,
        chain: &[u8; CHAIN_ID_BYTES],
        proof: &[u8],
    ) -> Result<(), VerifyError> {
        let shape = statement.shape().map_err(VerifyError::Statement)?;
        verify_with(&self.airs[shape.index()], statement, chain, proof)
    }
}
