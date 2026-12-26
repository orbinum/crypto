//! `transfer_case`: an honest 2 → 2 transfer with its statement and proof, and one `Verifier`.

use std::sync::OnceLock;

use orbinum_air::{samples, transfer};

use super::{CHAIN, ENTROPY};

pub struct TransferCase {
    pub statement: transfer::TransferPublic,
    pub proof: Vec<u8>,
    pub verifier: transfer::Verifier,
}

pub fn transfer_case() -> &'static TransferCase {
    static CASE: OnceLock<TransferCase> = OnceLock::new();
    CASE.get_or_init(|| {
        let (statement, proof) =
            transfer::prove(&samples::transfer(), &CHAIN, &ENTROPY).expect("proves");
        TransferCase {
            statement,
            proof,
            verifier: transfer::Verifier::new(),
        }
    })
}
