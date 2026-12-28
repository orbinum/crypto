//! `transfer`: two real inputs of 70 and 30 of asset 0, in trees 2 and 5, become 90 and 9,
//! fee 1.

use alloc::vec;

use orbinum_primitives::{note, Hasher};

use super::digest::digest;
use super::path::path;
use crate::transfer::{InputNote, OutputNote, TransferWitness};

pub fn transfer() -> TransferWitness {
    let h = Hasher::new();
    let recipient = note::owner(&h, &digest(20));
    TransferWitness {
        inputs: vec![
            InputNote {
                value: 70,
                sk: digest(10),
                blinding: digest(11),
                path: path(12),
                tree: 2,
            },
            InputNote {
                value: 30,
                sk: digest(10),
                blinding: digest(13),
                path: path(14),
                tree: 5,
            },
        ],
        outputs: vec![
            OutputNote {
                value: 90,
                owner: recipient,
                blinding: digest(15),
            },
            OutputNote {
                value: 9,
                owner: note::owner(&h, &digest(10)),
                blinding: digest(16),
            },
        ],
        asset: 0,
        fee: 1,
        memo_hash: [0x01; 32],
    }
}
