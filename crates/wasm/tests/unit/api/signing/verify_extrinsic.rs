//! `verify_extrinsic` accepts the signer's signature over its payload and nothing else:
//! another payload, a flipped bit, a signature of the wrong length, or a payload longer
//! than `Verify` ever hands a signature.

use orbinum_wasm::api::{self, Error};

#[test]
fn only_the_signers_signature_over_its_payload_verifies() {
    let a: serde_json::Value =
        serde_json::from_str(&api::account_signer(&[8u8; 32], 0).unwrap()).unwrap();
    let pk = a["publicKey"].as_str().unwrap();
    let signer = a["accountId"].as_str().unwrap();
    let sig = api::sign_extrinsic(&[8u8; 32], 0, signer, b"payload", &[3u8; 32]).unwrap();
    assert_eq!(
        api::verify_extrinsic(pk, signer, b"payload", &sig),
        Ok(true)
    );
    assert_eq!(
        api::verify_extrinsic(pk, signer, b"payloae", &sig),
        Ok(false)
    );
    let mut bad = hex::decode(&sig).unwrap();
    bad[10] ^= 1;
    assert_eq!(
        api::verify_extrinsic(pk, signer, b"payload", &hex::encode(bad)),
        Ok(false)
    );
    assert_eq!(
        api::verify_extrinsic(pk, signer, b"payload", "00"),
        Err(Error("signature: expected 2420 bytes, got 1".into()))
    );
    assert_eq!(
        api::verify_extrinsic(pk, signer, &[0u8; 257], &sig),
        Err(Error(
            "payload: at most 256 bytes, got 257; sign its blake2_256".into()
        ))
    );
}
