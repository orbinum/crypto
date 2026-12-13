//! `honest`: the field form of an honest witness and the public values of its
//! statement.

use orbinum_air::transfer::{RawTransfer, TransferWitness};
use orbinum_primitives::F;

pub fn honest(w: &TransferWitness) -> (RawTransfer, Vec<F>) {
    (
        w.raw().unwrap(),
        w.statement().unwrap().public_values().unwrap(),
    )
}
