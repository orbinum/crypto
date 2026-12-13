//! `unshield_call`: the same spend as `unshield` into call account `index` of its
//! key.

use super::unshield::unshield;
use crate::unshield::UnshieldWitness;

pub fn unshield_call(amount: u128, fee: u128, index: u32) -> UnshieldWitness {
    UnshieldWitness {
        call_index: Some(index),
        ..unshield(amount, fee)
    }
}
