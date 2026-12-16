//! `sign_rotate_key` signs `genesis_hash ‖ target ‖ nonce ‖ new_public_key` under the
//! rotate-key context; a hash, account or key of another length is refused.

use orbinum_keys::derive::WalletRoot;
use orbinum_keys::signing::{BIND_KEY_CONTEXT, ROTATE_KEY_CONTEXT, SIGNATURE_BYTES};
use orbinum_wasm::api::{self, Error};

#[test]
fn it_signs_the_chain_the_account_the_nonce_then_the_new_key() {
    let genesis = "11".repeat(32);
    let target = format!("0x{}", "22".repeat(32));
    let new_key = WalletRoot::from_bytes([6u8; 32])
        .signing_key(0)
        .public_key();
    let sig: [u8; SIGNATURE_BYTES] = hex::decode(
        api::sign_rotate_key(
            &[5u8; 32],
            3,
            &genesis,
            &target,
            0x0102_0304,
            &hex::encode(new_key.as_bytes()),
            &[9u8; 32],
        )
        .unwrap(),
    )
    .unwrap()
    .try_into()
    .unwrap();
    let mut message = vec![0x11u8; 32];
    message.extend_from_slice(&[0x22; 32]);
    message.extend_from_slice(&[4, 3, 2, 1]);
    message.extend_from_slice(new_key.as_bytes());
    let pk = WalletRoot::from_bytes([5u8; 32])
        .signing_key(3)
        .public_key();
    assert!(pk.verify(ROTATE_KEY_CONTEXT, &message, &sig));
    assert!(!pk.verify(BIND_KEY_CONTEXT, &message, &sig));
    message[64] ^= 1;
    assert!(!pk.verify(ROTATE_KEY_CONTEXT, &message, &sig));
}

#[test]
fn a_hash_account_or_key_of_another_length_is_refused() {
    let ok = "11".repeat(32);
    let key = "33".repeat(1312);
    assert_eq!(
        api::sign_rotate_key(&[5u8; 32], 0, "11", &ok, 0, &key, &[9u8; 32]),
        Err(Error("genesis hash: expected 32 bytes, got 1".into()))
    );
    assert_eq!(
        api::sign_rotate_key(&[5u8; 32], 0, &ok, &"22".repeat(20), 0, &key, &[9u8; 32]),
        Err(Error("account: expected 32 bytes, got 20".into()))
    );
    assert!(api::sign_rotate_key(&[5u8; 32], 0, &ok, &ok, 0, "33", &[9u8; 32]).is_err());
}
