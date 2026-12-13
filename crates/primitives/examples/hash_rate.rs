//! S1: native speed of the protocol's hash (Poseidon1, width 24).
//!
//!     cargo run --release -p orbinum-primitives --example hash_rate

use std::hint::black_box;
use std::time::Instant;

use orbinum_primitives::merkle::{self, PathStep, TREE_DEPTH};
use orbinum_primitives::{Hasher, DIGEST_ELEMS, F, WIDTH};
use p3_field::PrimeCharacteristicRing;

fn main() {
    let h = Hasher::new();
    let n = 1_000_000;
    let mut state: [F; WIDTH] = core::array::from_fn(|i| F::from_u32(i as u32));
    let t = Instant::now();
    for _ in 0..n {
        state = h.permute(black_box(state));
    }
    let dt = t.elapsed();
    let _ = black_box(state);
    println!(
        "permutation (width {WIDTH}): {:.0} ns each, {:.2} M/s, 1 thread",
        dt.as_nanos() as f64 / n as f64,
        n as f64 / dt.as_secs_f64() / 1e6
    );

    let leaf = [F::ONE; DIGEST_ELEMS];
    let path = vec![
        PathStep {
            sibling: [F::TWO; DIGEST_ELEMS],
            right: true
        };
        TREE_DEPTH
    ];
    let m = 50_000;
    let t = Instant::now();
    for _ in 0..m {
        let _ = black_box(merkle::root(&h, black_box(&leaf), &path).unwrap());
    }
    println!(
        "Merkle path (depth {TREE_DEPTH}): {:.1} µs each",
        t.elapsed().as_secs_f64() * 1e6 / m as f64
    );
}
