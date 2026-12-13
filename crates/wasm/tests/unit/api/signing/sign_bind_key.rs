//! `sign_bind_key` signs `genesis_hash ‖ target` under the bind-key context; a hash or
//! account that is not 32 bytes is refused.

use orbinum_keys::derive::WalletRoot;
use orbinum_keys::signing::{BIND_KEY_CONTEXT, EXTRINSIC_CONTEXT, SIGNATURE_BYTES};
use orbinum_wasm::api::{self, Error};

#[test]
fn it_signs_the_genesis_hash_then_the_account() {
    let genesis = "11".repeat(32);
    let target = format!("0x{}", "22".repeat(32));
    let sig: [u8; SIGNATURE_BYTES] =
        hex::decode(api::sign_bind_key(&[5u8; 32], 3, &genesis, &target, &[9u8; 32]).unwrap())
            .unwrap()
            .try_into()
            .unwrap();
    let mut message = [0x11u8; 64];
    message[32..].fill(0x22);
    let pk = WalletRoot::from_bytes([5u8; 32])
        .signing_key(3)
        .public_key();
    assert!(pk.verify(BIND_KEY_CONTEXT, &message, &sig));
    assert!(!pk.verify(EXTRINSIC_CONTEXT, &message, &sig));
}

#[test]
fn a_hash_or_account_of_another_length_is_refused() {
    let ok = "11".repeat(32);
    assert_eq!(
        api::sign_bind_key(&[5u8; 32], 0, "11", &ok, &[9u8; 32]),
        Err(Error("genesis hash: expected 32 bytes, got 1".into()))
    );
    assert_eq!(
        api::sign_bind_key(&[5u8; 32], 0, &ok, &"22".repeat(20), &[9u8; 32]),
        Err(Error("account: expected 32 bytes, got 20".into()))
    );
}
