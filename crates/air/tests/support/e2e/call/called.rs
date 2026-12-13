//! `called`: the `plain` spend into call account `index` of its key.

use orbinum_air::unshield::UnshieldWitness;

use super::plain::plain;

pub fn called(amount: u128, fee: u128, index: u32) -> UnshieldWitness {
    UnshieldWitness {
        call_index: Some(index),
        ..plain(amount, fee)
    }
}
