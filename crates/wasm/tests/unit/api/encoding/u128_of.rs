//! `u128_of` reads every u128 in decimal, and refuses a value past 2^128 − 1, a sign,
//! a fraction, hex, spaces and the empty string with the parser's error.

use orbinum_wasm::api::{self, Error};

use crate::support::hex48;

fn commitment(value: &str) -> api::Error {
    api::note_commitment(value, 0, &hex48(1), &hex48(2)).unwrap_err()
}

#[test]
fn every_u128_in_decimal() {
    assert!(api::note_commitment("0", 0, &hex48(1), &hex48(2)).is_ok());
    assert!(api::note_commitment(&u128::MAX.to_string(), 0, &hex48(1), &hex48(2)).is_ok());
}

#[test]
fn anything_else_is_refused() {
    assert_eq!(
        commitment("340282366920938463463374607431768211456"),
        Error("value: ParseIntError { kind: PosOverflow }".into())
    );
    for bad in ["-1", "1.0", "0x10", " 1"] {
        assert_eq!(
            commitment(bad),
            Error("value: ParseIntError { kind: InvalidDigit }".into())
        );
    }
    assert_eq!(
        commitment(""),
        Error("value: ParseIntError { kind: Empty }".into())
    );
}
