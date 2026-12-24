//! `note_json` is crate-private: seen through `open_tagged`, an opened note is
//! `{"value":…,"asset":…,"blinding":…}`, the value in decimal (all of a u128) and the
//! blinding's 48 bytes in hex.

use orbinum_memo::{tagged, ChainKey, NotePlaintext};
use orbinum_wasm::api;

#[test]
fn value_in_decimal_and_blinding_in_hex() {
    let plain = NotePlaintext {
        value: u128::MAX,
        asset: 6,
        blinding: [0x12; 48],
    };
    let memo = tagged::seal(&ChainKey([0x55; 32]).message(4), &[0x01; 48], &plain);
    assert_eq!(
        api::open_tagged(&"55".repeat(32), 4, &"01".repeat(48), &memo).unwrap(),
        Some(format!(
            r#"{{"value":"{}","asset":6,"blinding":"{}"}}"#,
            u128::MAX,
            "12".repeat(48)
        ))
    );
}
