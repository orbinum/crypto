//! Any bytes as an X-Wing public key, an X-Wing ciphertext, an ML-DSA-44 public key, an
//! ML-DSA-44 signature and its message, cut from the input in that order and padded with
//! zeros: each check returns and never panics, and a signature the fuzzer makes up never
//! verifies (threat model I24, W2, W5).

#![no_main]

use libfuzzer_sys::fuzz_target;
use orbinum_fuzz::fixtures::{cut, memo_case};
use orbinum_keys::signing::{self, EXTRINSIC_CONTEXT};
use orbinum_keys::xwing;

fuzz_target!(|data: &[u8]| {
    let mut at = 0;
    let kem_key: [u8; xwing::PUBLIC_KEY_BYTES] = cut(data, &mut at);
    let kem_ct: [u8; xwing::CIPHERTEXT_BYTES] = cut(data, &mut at);
    let signing_key: [u8; signing::PUBLIC_KEY_BYTES] = cut(data, &mut at);
    let signature: [u8; signing::SIGNATURE_BYTES] = cut(data, &mut at);
    let message = data.get(at..).unwrap_or_default();

    let _ = xwing::PublicKey1216::from_bytes(&kem_key);
    let _ = memo_case().bob.kem_key(0).decapsulate(&kem_ct);
    let key = signing::PublicKey1312::from_bytes(&signing_key);
    assert!(
        !key.verify(EXTRINSIC_CONTEXT, message, &signature),
        "a made-up signature verifies"
    );
});
