//! `pq_account_id` gives, for a key, the account `account_signer` pairs it with, with or
//! without `0x`.

use orbinum_wasm::api;

#[test]
fn the_account_of_a_key_is_the_signers_account() {
    let a: serde_json::Value =
        serde_json::from_str(&api::account_signer(&[6u8; 32], 0).unwrap()).unwrap();
    let pk = a["publicKey"].as_str().unwrap();
    assert_eq!(api::pq_account_id(pk).unwrap(), a["accountId"]);
    assert_eq!(
        api::pq_account_id(&format!("0x{pk}")).unwrap(),
        a["accountId"]
    );
}
