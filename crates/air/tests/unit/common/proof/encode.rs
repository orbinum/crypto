//! `encode`: a proof's bytes are its `wire` encoding, and decode back to it.

use orbinum_air::common::proof::wire::to_bytes;
use orbinum_air::common::proof::{decode, encode};

use crate::support::CHAIN;
use crate::unit_support::{toy_proof, toy_verifies, TOY_ROWS};

#[test]
fn it_is_the_wire_encoding() {
    let proof = toy_proof("orbinum/test/steady", &CHAIN, &[4; 64]);
    let bytes = encode::<()>(&proof).unwrap();
    assert_eq!(bytes, to_bytes(&proof).unwrap());
    let back = decode::<()>(&bytes, bytes.len(), TOY_ROWS).unwrap();
    assert!(toy_verifies("orbinum/test/steady", &CHAIN, &back));
    assert_eq!(to_bytes(&back).unwrap(), bytes);
}
