//! `PublicKey1312`: a signature verifies only under its key, message and context; a
//! flipped bit anywhere, or a context over 255 bytes, fails; the address and account
//! of a key are `address` and `account_id` of its bytes.

use orbinum_keys::signing::{
    account_id, address, PublicKey1312, SecretKey, BIND_KEY_CONTEXT, EXTRINSIC_CONTEXT, ML_DSA_44,
    ROTATE_KEY_CONTEXT,
};

const MSG: &[u8] = b"payload";

#[test]
fn a_signature_verifies_under_its_key_message_and_context_only() {
    let sk = SecretKey::from_seed([1; 32]);
    let pk = sk.public_key();
    let sig = sk.sign(EXTRINSIC_CONTEXT, MSG, &[0; 32]).unwrap();
    assert!(pk.verify(EXTRINSIC_CONTEXT, MSG, &sig));
    assert!(!pk.verify(BIND_KEY_CONTEXT, MSG, &sig));
    assert!(!pk.verify(ROTATE_KEY_CONTEXT, MSG, &sig));
    assert!(!pk.verify(EXTRINSIC_CONTEXT, b"payloae", &sig));
    assert!(!SecretKey::from_seed([2; 32])
        .public_key()
        .verify(EXTRINSIC_CONTEXT, MSG, &sig));
}

#[test]
fn a_flipped_bit_fails() {
    let sk = SecretKey::from_seed([1; 32]);
    let pk = sk.public_key();
    let sig = sk.sign(EXTRINSIC_CONTEXT, MSG, &[0; 32]).unwrap();
    for i in [0, 31, 32, 1000, 2419] {
        let mut bad = sig;
        bad[i] ^= 1;
        assert!(
            !pk.verify(EXTRINSIC_CONTEXT, MSG, &bad),
            "signature byte {i}"
        );
    }
    let mut key = *pk.as_bytes();
    key[100] ^= 1;
    assert!(!PublicKey1312::from_bytes(&key).verify(EXTRINSIC_CONTEXT, MSG, &sig));
}

#[test]
fn a_context_over_255_bytes_never_verifies() {
    let sk = SecretKey::from_seed([1; 32]);
    let sig = sk.sign(EXTRINSIC_CONTEXT, MSG, &[0; 32]).unwrap();
    assert!(!sk.public_key().verify(&[0; 256], MSG, &sig));
}

#[test]
fn the_address_and_account_of_a_key_are_those_of_its_bytes() {
    let pk = SecretKey::from_seed([3; 32]).public_key();
    assert_eq!(pk.address(), address(ML_DSA_44, pk.as_bytes()));
    assert_eq!(pk.account_id(), account_id(ML_DSA_44, pk.as_bytes()));
}
