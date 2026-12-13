//! `full`: every shape's full transfer: N real inputs of 100 + i, N outputs (all but
//! N − 1 to the first, 1 to each other one), fee 5.

use orbinum_air::transfer::{Shape, TransferWitness};

use super::witness::witness;

pub fn full(shape: Shape) -> TransferWitness {
    let n = shape.notes();
    let ins: Vec<u128> = (0..n).map(|i| 100 + i as u128).collect();
    let total: u128 = ins.iter().sum();
    let mut outs = vec![1u128; n];
    outs[0] = total - 5 - (n as u128 - 1);
    witness(shape, &ins, &outs, 5)
}
