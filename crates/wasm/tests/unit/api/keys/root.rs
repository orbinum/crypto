//! `root` is crate-private: every function that takes a wallet root refuses one of 31 or
//! 33 bytes with the same message.

use orbinum_wasm::api::{self, Error};

use crate::support::{hex48, note, ALICE, BOB};

#[test]
fn a_root_of_any_length_but_32_is_refused() {
    let bob =
        serde_json::from_str::<serde_json::Value>(&api::account_address(&BOB, 0).unwrap()).unwrap();
    let refused = Error("wallet root: expected 32 bytes".into());
    for len in [31, 33] {
        let r = vec![1u8; len];
        assert_eq!(api::spending_key(&r, 0).unwrap_err(), refused);
        assert_eq!(api::account_address(&r, 0).unwrap_err(), refused);
        assert_eq!(api::bound_output(&r, 0, 0).unwrap_err(), refused);
        assert_eq!(api::view_key(&r, 0).unwrap_err(), refused);
        assert_eq!(api::self_channel(&r, 0).unwrap_err(), refused);
        assert_eq!(api::outgoing_tag(&r, 0, 0).unwrap_err(), refused);
        assert_eq!(
            api::open_handshake(&r, 0, &hex48(9), &[]).unwrap_err(),
            refused
        );
        assert_eq!(
            api::open_outgoing(&r, 0, 0, &hex48(9), &[]).unwrap_err(),
            refused
        );
        assert_eq!(
            api::seal_handshake(
                &r,
                0,
                0,
                bob["address"].as_str().unwrap(),
                bob["bundle"].as_str().unwrap(),
                &note("1"),
            )
            .unwrap_err(),
            refused
        );
    }
    assert!(api::spending_key(&ALICE, 0).is_ok());
}
