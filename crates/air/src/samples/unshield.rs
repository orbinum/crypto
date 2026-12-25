//! `unshield`: `amount` with `fee` out of a 1000-unit note of asset 0 in tree 1, the
//! rest as change; `recipient` and `memo_hash` are 32 bytes of `0xab` and `0xcd`.

use orbinum_primitives::{note, Hasher};

use super::digest::digest;
use super::path::path;
use crate::unshield::UnshieldWitness;

pub fn unshield(amount: u128, fee: u128) -> UnshieldWitness {
    let h = Hasher::new();
    UnshieldWitness {
        sk: digest(1),
        note_value: 1000,
        asset: 0,
        blinding: digest(2),
        path: path(3),
        tree: 1,
        amount,
        fee,
        change_value: 1000 - amount - fee,
        change_owner: note::owner(&h, &digest(1)),
        change_blinding: digest(4),
        recipient: [0xab; 32],
        memo_hash: [0xcd; 32],
        call_index: None,
    }
}
