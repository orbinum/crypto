//! The transfer entry points, timed for each shape: native, or `wasm32-wasip1`
//! under Node's WASI. `verify` builds the AIR on every call; `Verifier` keeps it.
//!
//! `witness`: N real inputs of 100 ORB; everything but the fee to the first output,
//! 1 ORB to each other one.
//!
//!     cargo run --release -p orbinum-air --example measure_transfer

use std::time::{Duration, Instant};

use orbinum_air::transfer::{
    prove, verify, InputNote, OutputNote, Shape, TransferWitness, Verifier,
};
use orbinum_primitives::merkle::{PathStep, TREE_DEPTH};
use orbinum_primitives::{note, Digest, Hasher, F};
use p3_field::{PrimeCharacteristicRing, PrimeField32};

const CHAIN: [u8; 32] = [0xc4; 32];

const ORB: u128 = 1_000_000_000_000_000_000;

fn digest(seed: u32) -> Digest {
    core::array::from_fn(|i| {
        F::from_u32(seed.wrapping_mul(2_654_435_761).wrapping_add(i as u32) % F::ORDER_U32)
    })
}

fn input(value: u128, seed: u32) -> InputNote {
    let path = (0..TREE_DEPTH)
        .map(|l| PathStep {
            sibling: digest(seed * 100 + l as u32),
            right: l % 2 == 0,
        })
        .collect();
    InputNote {
        value,
        sk: digest(seed),
        blinding: digest(seed + 1),
        path,
        tree: 0,
    }
}

fn witness(shape: Shape) -> TransferWitness {
    let h = Hasher::new();
    let n = shape.notes() as u128;
    let outputs = (0..shape.notes() as u32)
        .map(|j| OutputNote {
            value: if j == 0 {
                100 * ORB * n - ORB - (n - 1) * ORB
            } else {
                ORB
            },
            owner: note::owner(&h, &digest(1000 + j)),
            blinding: digest(2000 + j),
        })
        .collect();
    TransferWitness {
        inputs: (0..shape.notes() as u32)
            .map(|i| input(100 * ORB, 10 * i + 1))
            .collect(),
        outputs,
        asset: 0,
        fee: ORB,
        memo_hash: [7; 32],
    }
}

fn median(mut v: Vec<Duration>) -> Duration {
    v.sort();
    v[v.len() / 2]
}

fn main() {
    let verifier = Verifier::new();
    for shape in Shape::ALL {
        let w = witness(shape);
        let (mut p, mut v, mut c) = (vec![], vec![], vec![]);
        let mut size = 0;
        for run in 0..5u8 {
            let t = Instant::now();
            let (statement, proof) = prove(&w, &CHAIN, &[run + 1; 64]).expect("prove");
            p.push(t.elapsed());
            size = proof.len();
            let t = Instant::now();
            verify(&statement, &CHAIN, &proof).expect("verify");
            v.push(t.elapsed());
            let t = Instant::now();
            verifier.verify(&statement, &CHAIN, &proof).expect("verify");
            c.push(t.elapsed());
        }
        let n = shape.notes();
        println!(
            "transfer {n}→{n} ({} rows × {} columns), 132 proven bits: prove {:.1?}, verify {:.2?}, Verifier {:.2?} (medians of 5), proof {size} bytes",
            shape.rows(),
            shape.num_cols(),
            median(p),
            median(v),
            median(c),
        );
    }
}
