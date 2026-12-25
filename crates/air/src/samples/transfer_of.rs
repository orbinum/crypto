//! `transfer_of`: a full transfer of `shape`: N real inputs of 1000 + 10·i, input i in
//! tree i, all to the first output but 5 to each other one, fee 3.

use alloc::vec::Vec;

use orbinum_primitives::{note, Hasher};

use super::digest::digest;
use super::path::path;
use crate::transfer::{InputNote, OutputNote, Shape, TransferWitness};

pub fn transfer_of(shape: Shape) -> TransferWitness {
    let h = Hasher::new();
    let n = shape.notes();
    let inputs: Vec<InputNote> = (0..n as u32)
        .map(|i| InputNote {
            value: 1000 + 10 * i as u128,
            sk: digest(100 + i),
            blinding: digest(200 + i),
            path: path(300 + i),
            tree: i,
        })
        .collect();
    let total: u128 = inputs.iter().map(|x| x.value).sum::<u128>() - 3;
    let outputs = (0..n as u32)
        .map(|j| OutputNote {
            value: if j == 0 {
                total - 5 * (n as u128 - 1)
            } else {
                5
            },
            owner: note::owner(&h, &digest(400 + j)),
            blinding: digest(500 + j),
        })
        .collect();
    TransferWitness {
        inputs,
        outputs,
        asset: 0,
        fee: 3,
        memo_hash: [0x5a; 32],
    }
}
