//! `signed_message` is crate-private: seen through `sign_extrinsic` and
//! `verify_extrinsic`, a signature made for one signer verifies for that signer only,
//! with or without `0x`.

use orbinum_wasm::api;

#[test]
fn a_signature_is_bound_to_its_signer() {
    let a: serde_json::Value =
        serde_json::from_str(&api::account_signer(&[4u8; 32], 0).unwrap()).unwrap();
    let pk = a["publicKey"].as_str().unwrap();
    let one = "11".repeat(32);
    let sig = api::sign_extrinsic(&[4u8; 32], 0, &one, b"x", &[9u8; 32]).unwrap();
    assert_eq!(api::verify_extrinsic(pk, &one, b"x", &sig), Ok(true));
    assert_eq!(
        api::verify_extrinsic(pk, &format!("0x{one}"), b"x", &sig),
        Ok(true)
    );
    assert_eq!(
        api::verify_extrinsic(pk, &"22".repeat(32), b"x", &sig),
        Ok(false)
    );
}
