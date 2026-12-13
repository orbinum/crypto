//! `randomness` takes exactly 32 bytes, not all zero, and refuses anything else before
//! anything is signed.

use orbinum_wasm::api::{self, Error};

#[test]
fn anything_but_32_bytes_is_refused() {
    for n in [0, 31, 33, 64] {
        assert_eq!(
            api::sign_extrinsic(&[1u8; 32], 0, &"00".repeat(32), b"", &vec![0u8; n]),
            Err(Error(format!("randomness: expected 32 bytes, got {n}")))
        );
    }
}

#[test]
fn all_zero_is_refused_and_one_nonzero_byte_is_enough() {
    let signer = "00".repeat(32);
    assert_eq!(
        api::sign_extrinsic(&[1u8; 32], 0, &signer, b"", &[0u8; 32]),
        Err(Error(
            "randomness: all zero, the random source failed".into()
        ))
    );
    let mut one = [0u8; 32];
    one[31] = 1;
    assert!(api::sign_extrinsic(&[1u8; 32], 0, &signer, b"", &one).is_ok());
}
