//! `sign_extrinsic` signs `signer ‖ payload` under the extrinsic context with the
//! root's key, so `orbinum-keys` verifies it and another signer or context does not; the
//! same randomness gives the same signature, another randomness another; a root, signer
//! or randomness of the wrong length is refused, and so are all-zero randomness and a
//! payload longer than `Verify` ever hands a signature.

use orbinum_keys::derive::WalletRoot;
use orbinum_keys::signing::{BIND_KEY_CONTEXT, EXTRINSIC_CONTEXT, SIGNATURE_BYTES};
use orbinum_wasm::api::{self, Error};

const SIGNER: [u8; 32] = [0x33; 32];

#[test]
fn it_verifies_for_its_signer_under_the_extrinsic_context_only() {
    let sig: [u8; SIGNATURE_BYTES] = hex::decode(
        api::sign_extrinsic(&[5u8; 32], 0, &hex::encode(SIGNER), b"payload", &[7u8; 32]).unwrap(),
    )
    .unwrap()
    .try_into()
    .unwrap();
    let pk = WalletRoot::from_bytes([5u8; 32])
        .signing_key(0)
        .public_key();
    let mut message = SIGNER.to_vec();
    message.extend_from_slice(b"payload");
    assert!(pk.verify(EXTRINSIC_CONTEXT, &message, &sig));
    assert!(!pk.verify(BIND_KEY_CONTEXT, &message, &sig));
    message[0] ^= 1;
    assert!(!pk.verify(EXTRINSIC_CONTEXT, &message, &sig));
}

#[test]
fn the_randomness_alone_makes_two_signatures_differ() {
    let s = hex::encode(SIGNER);
    let a = api::sign_extrinsic(&[5u8; 32], 0, &s, b"p", &[2u8; 32]).unwrap();
    assert_eq!(
        a,
        api::sign_extrinsic(&[5u8; 32], 0, &s, b"p", &[2u8; 32]).unwrap()
    );
    assert_ne!(
        a,
        api::sign_extrinsic(&[5u8; 32], 0, &s, b"p", &[1u8; 32]).unwrap()
    );
}

#[test]
fn all_zero_randomness_is_refused() {
    assert_eq!(
        api::sign_extrinsic(&[5u8; 32], 0, &hex::encode(SIGNER), b"p", &[0u8; 32]),
        Err(Error(
            "randomness: all zero, the random source failed".into()
        ))
    );
}

#[test]
fn a_payload_longer_than_verify_receives_is_refused() {
    let s = hex::encode(SIGNER);
    assert!(api::sign_extrinsic(&[5u8; 32], 0, &s, &[1u8; 256], &[2u8; 32]).is_ok());
    assert_eq!(
        api::sign_extrinsic(&[5u8; 32], 0, &s, &[1u8; 257], &[2u8; 32]),
        Err(Error(
            "payload: at most 256 bytes, got 257; sign its blake2_256".into()
        ))
    );
}

#[test]
fn a_wrong_root_signer_or_randomness_is_refused() {
    let s = hex::encode(SIGNER);
    assert_eq!(
        api::sign_extrinsic(&[5u8; 31], 0, &s, b"p", &[2u8; 32]),
        Err(Error("wallet root: expected 32 bytes".into()))
    );
    assert_eq!(
        api::sign_extrinsic(&[5u8; 32], 0, "33", b"p", &[2u8; 32]),
        Err(Error("signer: expected 32 bytes, got 1".into()))
    );
    assert_eq!(
        api::sign_extrinsic(&[5u8; 32], 0, &s, b"p", &[0u8; 31]),
        Err(Error("randomness: expected 32 bytes, got 31".into()))
    );
}
