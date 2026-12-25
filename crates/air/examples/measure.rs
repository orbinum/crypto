//! The production entry points, timed for a plain unshield and a call spend:
//! native, or `wasm32-wasip1` under Node's WASI.
//!
//!     cargo run --release -p orbinum-air --example measure

use std::time::Instant;

use orbinum_air::unshield::{prove, verify, UnshieldWitness};
use orbinum_primitives::merkle::{PathStep, TREE_DEPTH};
use orbinum_primitives::{note, Digest, Hasher, F};
use p3_field::{PrimeCharacteristicRing, PrimeField32};

const CHAIN: [u8; 32] = [0xc4; 32];

fn digest(seed: u32) -> Digest {
    core::array::from_fn(|i| {
        F::from_u32(seed.wrapping_mul(2_654_435_761).wrapping_add(i as u32) % F::ORDER_U32)
    })
}

fn main() {
    const ORB: u128 = 1_000_000_000_000_000_000;
    let w = UnshieldWitness {
        sk: digest(7),
        note_value: 10 * ORB,
        asset: 1,
        blinding: digest(11),
        path: (0..TREE_DEPTH)
            .map(|l| PathStep {
                sibling: digest(1000 + l as u32),
                right: l % 3 == 0,
            })
            .collect(),
        tree: 0,
        amount: 5 * ORB,
        fee: ORB / 1000,
        change_value: 10 * ORB - 5 * ORB - ORB / 1000,
        change_owner: note::owner(&Hasher::new(), &digest(13)),
        change_blinding: digest(17),
        recipient: [0xab; 32],
        memo_hash: [0xcd; 32],
        call_index: None,
    };
    for (name, call_index) in [("unshield", None), ("call spend", Some(3))] {
        let w = UnshieldWitness {
            call_index,
            ..w.clone()
        };
        run(name, &w);
    }
}

fn run(name: &str, w: &UnshieldWitness) {
    let (mut p, mut v) = (vec![], vec![]);
    let mut size = 0;
    for run in 0..5u8 {
        let t = Instant::now();
        let (statement, proof) = prove(w, &CHAIN, &[run + 1; 64]).expect("prove");
        p.push(t.elapsed());
        size = proof.len();
        let t = Instant::now();
        verify(&statement, &CHAIN, &proof).expect("verify");
        v.push(t.elapsed());
    }
    p.sort();
    v.sort();
    let _ = F::ZERO;
    println!(
        "{name}, 132 proven bits: prove {:.1?}, verify {:.2?} (medians of 5), proof {} bytes",
        p[2], v[2], size
    );
}
