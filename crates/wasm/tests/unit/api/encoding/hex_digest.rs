//! `hex_digest` writes a digest's 48 bytes as 96 lowercase hex characters, without
//! `0x`, which every function reads back.

use orbinum_keys::derive::WalletRoot;
use orbinum_primitives::digest_to_bytes;
use orbinum_wasm::api;

#[test]
fn the_48_bytes_in_lowercase_hex() {
    let sk = api::spending_key(&[9u8; 32], 0).unwrap();
    assert_eq!(
        sk,
        hex::encode(digest_to_bytes(
            &WalletRoot::from_bytes([9u8; 32]).spending_key(0)
        ))
    );
    assert_eq!(sk.len(), 96);
    assert!(sk
        .chars()
        .all(|c| c.is_ascii_digit() || c.is_ascii_lowercase()));
    assert!(api::owner(&sk).is_ok());
}
