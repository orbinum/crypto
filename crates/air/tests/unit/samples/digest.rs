//! `samples::digest`: the same seed gives the same digest, another seed another, and
//! every element is canonical (below 2^30).

use orbinum_air::samples::digest;
use p3_field::PrimeField32;

#[test]
fn it_is_seeded_and_canonical() {
    assert_eq!(digest(5), digest(5));
    assert_ne!(digest(5), digest(6));
    for seed in [0, 1, 99, u32::MAX] {
        assert!(digest(seed).iter().all(|x| x.as_canonical_u32() < 1 << 30));
    }
}
