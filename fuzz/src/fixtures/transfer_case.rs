//! `transfer_case`: an honest 2 → 2 transfer with its statement and proof, an honest transfer
//! of every shape (`shapes`, 2 → 2, 4 → 4 and 8 → 8), and one `Verifier`. Every honest proof
//! is checked to verify when the case is built, so a target that expects refusals cannot pass
//! on a fixture that never verified.

use std::sync::OnceLock;

use orbinum_air::transfer::Shape;
use orbinum_air::{samples, transfer};

use super::{CHAIN, ENTROPY};

pub struct TransferCase {
    pub statement: transfer::TransferPublic,
    pub proof: Vec<u8>,
    pub shapes: Vec<(transfer::TransferPublic, Vec<u8>)>,
    pub verifier: transfer::Verifier,
}

pub fn transfer_case() -> &'static TransferCase {
    static CASE: OnceLock<TransferCase> = OnceLock::new();
    CASE.get_or_init(|| {
        let verifier = transfer::Verifier::new();
        let (statement, proof) =
            transfer::prove(&samples::transfer(), &CHAIN, &ENTROPY).expect("proves");
        let mut shapes = vec![(statement.clone(), proof.clone())];
        for shape in [Shape::N4, Shape::N8] {
            shapes.push(
                transfer::prove(&samples::transfer_of(shape), &CHAIN, &ENTROPY).expect("proves"),
            );
        }
        for (s, p) in &shapes {
            assert!(
                verifier.verify(s, &CHAIN, p).is_ok(),
                "an honest proof verifies"
            );
        }
        TransferCase {
            statement,
            proof,
            shapes,
            verifier,
        }
    })
}
