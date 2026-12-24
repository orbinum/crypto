//! `encode`: a proof's bytes are its postcard encoding, and decode back to it.

use orbinum_air::common::proof::{decode, encode};

use crate::support::CHAIN;
use crate::unit_support::{toy_proof, toy_verifies, TOY_ROWS};

#[test]
fn it_is_the_postcard_encoding() {
    let proof = toy_proof("orbinum/test/steady", &CHAIN, &[4; 64]);
    let bytes = encode::<()>(&proof).unwrap();
    assert_eq!(bytes, postcard::to_allocvec(&proof).unwrap());
    let back = decode::<()>(&bytes, bytes.len(), TOY_ROWS).unwrap();
    assert!(toy_verifies("orbinum/test/steady", &CHAIN, &back));
    assert_eq!(postcard::to_allocvec(&back).unwrap(), bytes);
}
