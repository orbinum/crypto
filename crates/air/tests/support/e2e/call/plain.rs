//! `plain`: `amount` and `fee` out of a 1000-unit note of asset 0 in tree 2, the rest as
//! change, with no call index.

use orbinum_air::unshield::UnshieldWitness;
use orbinum_primitives::merkle::{PathStep, TREE_DEPTH};
use orbinum_primitives::{note, Hasher};

use crate::support::digest;

pub fn plain(amount: u128, fee: u128) -> UnshieldWitness {
    UnshieldWitness {
        sk: digest(7),
        note_value: 1000,
        asset: 0,
        blinding: digest(11),
        path: (0..TREE_DEPTH)
            .map(|l| PathStep {
                sibling: digest(1000 + l as u32),
                right: l % 3 == 0,
            })
            .collect(),
        tree: 2,
        amount,
        fee,
        change_value: 1000 - amount - fee,
        change_owner: note::owner(&Hasher::new(), &digest(13)),
        change_blinding: digest(17),
        recipient: [0xab; 32],
        memo_hash: [0xcd; 32],
        call_index: None,
    }
}
