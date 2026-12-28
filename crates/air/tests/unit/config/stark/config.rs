//! `config`: a proof verifies only under the AIR name and the chain it was made for: the
//! transcript starts from both. Shown on the toy steady AIR under `TEST_FRI`.

use crate::support::CHAIN;
use crate::unit_support::{toy_proof, toy_verifies};

const AIR: &str = "orbinum/test/steady";

#[test]
fn a_proof_verifies_only_under_its_air_name_and_chain() {
    let proof = toy_proof(AIR, &CHAIN, &[1; 64]);
    assert!(toy_verifies(AIR, &CHAIN, &proof));
    assert!(
        !toy_verifies("orbinum/test/other", &CHAIN, &proof),
        "AIR name"
    );
    for byte in [0, 31] {
        let mut other = CHAIN;
        other[byte] ^= 1;
        assert!(!toy_verifies(AIR, &other, &proof), "chain byte {byte}");
    }
}
