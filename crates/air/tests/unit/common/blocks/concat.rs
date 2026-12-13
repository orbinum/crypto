//! `concat`: the left half then the right half, the input whose permutation,
//! truncated, is their compression.

use orbinum_air::common::concat;
use orbinum_primitives::{Hasher, DIGEST_ELEMS as DIGEST};

use crate::support::digest;

#[test]
fn it_is_the_left_half_then_the_right_one() {
    let (l, r) = (digest(1), digest(2));
    let s = concat(&l, &r);
    assert_eq!(s[..DIGEST], l);
    assert_eq!(s[DIGEST..], r);
}

#[test]
fn its_permutation_truncated_is_the_compression() {
    let h = Hasher::new();
    let (l, r) = (digest(3), digest(4));
    assert_eq!(h.permute(concat(&l, &r))[..DIGEST], h.compress(&l, &r));
}
