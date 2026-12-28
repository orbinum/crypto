//! `decode`: a proof of exactly `max` bytes decodes, one byte over is `TooLarge`
//! before it is read; bytes that are no proof, or a proof with trailing bytes, are
//! `Malformed`; a proof of another height is `WrongHeight`.

use orbinum_air::common::proof::{decode, encode};
use orbinum_air::common::VerifyError;

use crate::support::CHAIN;
use crate::unit_support::{toy_proof, TOY_ROWS};

fn bytes() -> Vec<u8> {
    encode::<()>(&toy_proof("orbinum/test/steady", &CHAIN, &[5; 64])).unwrap()
}

#[test]
fn a_proof_within_max_decodes() {
    let b = bytes();
    let proof = decode::<()>(&b, b.len(), TOY_ROWS).unwrap();
    assert_eq!(proof.degree_bits, TOY_ROWS.trailing_zeros() as usize + 1);
}

#[test]
fn too_large_is_refused_unread() {
    let b = bytes();
    assert_eq!(
        decode::<()>(&b, b.len() - 1, TOY_ROWS).err(),
        Some(VerifyError::TooLarge)
    );
    assert_eq!(
        decode::<()>(&[0xff; 64], 63, TOY_ROWS).err(),
        Some(VerifyError::TooLarge)
    );
}

#[test]
fn malformed_bytes_are_refused() {
    let mut b = bytes();
    assert_eq!(
        decode::<()>(&b[..b.len() / 2], b.len(), TOY_ROWS).err(),
        Some(VerifyError::Malformed)
    );
    b.push(0);
    assert_eq!(
        decode::<()>(&b, b.len(), TOY_ROWS).err(),
        Some(VerifyError::Malformed)
    );
    assert_eq!(
        decode::<()>(&[], 10, TOY_ROWS).err(),
        Some(VerifyError::Malformed)
    );
}

#[test]
fn another_height_is_refused() {
    let b = bytes();
    for rows in [TOY_ROWS / 2, 2 * TOY_ROWS] {
        assert_eq!(
            decode::<()>(&b, b.len(), rows).err(),
            Some(VerifyError::WrongHeight)
        );
    }
}
