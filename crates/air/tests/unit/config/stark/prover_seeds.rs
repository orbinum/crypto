//! `prover_seeds`: entropy of zeros is refused; the same inputs give the same
//! seeds; and the AIR's name, the chain, any public value, any trace cell, the trace's shape
//! and the entropy each change them alone. Seeds are never the entropy itself. A trace
//! longer than the buffer it is hashed through is hashed whole: its last cell counts.

use crate::support::CHAIN;
use orbinum_air::config::prover_seeds;
use orbinum_primitives::F;
use p3_field::PrimeCharacteristicRing;
use p3_matrix::dense::RowMajorMatrix;

const AIR: &str = "orbinum/unshield/v2";

fn trace() -> RowMajorMatrix<F> {
    RowMajorMatrix::new((0..64u32).map(F::from_u32).collect(), 8)
}

fn pv() -> Vec<F> {
    (100..110u32).map(F::from_u32).collect()
}

#[test]
fn entropy_of_zeros_is_refused() {
    assert_eq!(prover_seeds(AIR, &CHAIN, &pv(), &trace(), &[0; 64]), None);
    let mut one = [0u8; 64];
    one[63] = 1;
    assert!(prover_seeds(AIR, &CHAIN, &pv(), &trace(), &one).is_some());
}

#[test]
fn the_same_inputs_give_the_same_seeds() {
    assert_eq!(
        prover_seeds(AIR, &CHAIN, &pv(), &trace(), &[5; 64]),
        prover_seeds(AIR, &CHAIN, &pv(), &trace(), &[5; 64])
    );
}

#[test]
fn every_input_changes_the_seeds_alone() {
    let base = prover_seeds(AIR, &CHAIN, &pv(), &trace(), &[5; 64]).unwrap();
    assert_ne!(base, [5; 64]);

    let other_air = prover_seeds(
        "orbinum/unshield-call/v2",
        &CHAIN,
        &pv(),
        &trace(),
        &[5; 64],
    );
    assert_ne!(other_air.unwrap(), base, "AIR name");
    let mut other_chain = CHAIN;
    other_chain[31] ^= 1;
    assert_ne!(
        prover_seeds(AIR, &other_chain, &pv(), &trace(), &[5; 64]).unwrap(),
        base,
        "chain"
    );

    for i in 0..pv().len() {
        let mut p = pv();
        p[i] += F::ONE;
        assert_ne!(
            prover_seeds(AIR, &CHAIN, &p, &trace(), &[5; 64]).unwrap(),
            base,
            "pv {i}"
        );
    }
    let mut longer = pv();
    longer.push(F::ZERO);
    assert_ne!(
        prover_seeds(AIR, &CHAIN, &longer, &trace(), &[5; 64]).unwrap(),
        base,
        "pv length"
    );

    for i in 0..64 {
        let mut t = trace();
        t.values[i] += F::ONE;
        assert_ne!(
            prover_seeds(AIR, &CHAIN, &pv(), &t, &[5; 64]).unwrap(),
            base,
            "cell {i}"
        );
    }
    let reshaped = RowMajorMatrix::new(trace().values, 16);
    assert_ne!(
        prover_seeds(AIR, &CHAIN, &pv(), &reshaped, &[5; 64]).unwrap(),
        base,
        "shape"
    );

    for i in 0..64 {
        let mut e = [5u8; 64];
        e[i] ^= 1;
        assert_ne!(
            prover_seeds(AIR, &CHAIN, &pv(), &trace(), &e).unwrap(),
            base,
            "entropy {i}"
        );
    }
}

#[test]
fn a_trace_longer_than_one_buffer_is_hashed_whole() {
    let tall = || RowMajorMatrix::new((0..8192u32).map(F::from_u32).collect(), 8);
    let base = prover_seeds(AIR, &CHAIN, &pv(), &tall(), &[5; 64]).unwrap();
    let mut t = tall();
    *t.values.last_mut().unwrap() += F::ONE;
    assert_ne!(
        prover_seeds(AIR, &CHAIN, &pv(), &t, &[5; 64]).unwrap(),
        base
    );
}
