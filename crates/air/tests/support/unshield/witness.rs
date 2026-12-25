//! `witness`: `amount` and `fee` out of a note of `note_value` of asset 1 at leaf 5 of tree 3,
//! the rest as change; `recipient` and `memo_hash` are 32 bytes of `0xab` and `0xcd`.

use orbinum_air::unshield::UnshieldWitness;
use orbinum_primitives::{note, Hasher};

use crate::support::digest;
use crate::support::unshield::path_for;

pub fn witness(note_value: u128, amount: u128, fee: u128) -> UnshieldWitness {
    UnshieldWitness {
        sk: digest(7),
        note_value,
        asset: 1,
        blinding: digest(11),
        path: path_for(5),
        tree: 3,
        amount,
        fee,
        change_value: note_value - amount - fee,
        change_owner: note::owner(&Hasher::new(), &digest(13)),
        change_blinding: digest(17),
        recipient: [0xab; 32],
        memo_hash: [0xcd; 32],
        call_index: None,
    }
}
