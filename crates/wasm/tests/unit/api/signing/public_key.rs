//! `public_key` takes the hex of exactly 1312 bytes: `pq_account_id` and
//! `verify_extrinsic` refuse another length.

use orbinum_wasm::api::{self, Error};

#[test]
fn anything_but_1312_bytes_is_refused() {
    assert_eq!(
        api::pq_account_id(&"00".repeat(1311)),
        Err(Error("public key: expected 1312 bytes, got 1311".into()))
    );
    assert_eq!(
        api::verify_extrinsic(&"00".repeat(32), &"00".repeat(32), b"", &"00".repeat(2420)),
        Err(Error("public key: expected 1312 bytes, got 32".into()))
    );
}
