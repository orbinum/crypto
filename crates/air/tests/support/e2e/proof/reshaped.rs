//! `reshaped`: `bytes` decoded as a proof, changed by `change`, and encoded again.

use orbinum_air::common::proof::wire::{from_bytes, to_bytes};
use orbinum_air::config::Proof;

pub fn reshaped(bytes: &[u8], change: fn(&mut Proof)) -> Vec<u8> {
    let mut proof: Proof = from_bytes(bytes).expect("an honest proof");
    change(&mut proof);
    to_bytes(&proof).expect("a proof encodes")
}
