//! `pq_address` gives, for a key, the address `account_signer` pairs it with, and the
//! account is that address then twelve zero bytes.

use orbinum_wasm::api;

#[test]
fn the_address_of_a_key_is_the_signers_address() {
    let a: serde_json::Value =
        serde_json::from_str(&api::account_signer(&[6u8; 32], 0).unwrap()).unwrap();
    let pk = a["publicKey"].as_str().unwrap();
    let address = api::pq_address(pk).unwrap();
    assert_eq!(address, a["address"]);
    assert_eq!(
        api::pq_account_id(pk).unwrap(),
        format!("{address}{}", "00".repeat(12))
    );
}
