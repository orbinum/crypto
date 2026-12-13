//! `call_account` is the first `ACCOUNT_BYTES` (20) bytes of the digest's encoding.

use orbinum_primitives::call::{self, ACCOUNT_BYTES};
use orbinum_primitives::{digest_to_bytes, DIGEST_ELEMS, F};
use p3_field::PrimeCharacteristicRing;

use crate::support::Rng;

#[test]
fn the_first_twenty_bytes_of_the_encoding() {
    assert_eq!(ACCOUNT_BYTES, 20);
    let d = Rng(1300).digest();
    assert_eq!(
        call::call_account(&d)[..],
        digest_to_bytes(&d)[..ACCOUNT_BYTES]
    );
}

#[test]
fn elements_past_the_fifth_do_not_reach_the_address() {
    let mut d = Rng(1301).digest();
    let account = call::call_account(&d);
    d[DIGEST_ELEMS - 1] += F::ONE;
    assert_eq!(call::call_account(&d), account);
    d[0] += F::ONE;
    assert_ne!(call::call_account(&d), account);
}
