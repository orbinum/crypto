//! `note_json` is crate-private: seen through `open_tagged`, an opened note is
//! `{"value":…,"asset":…,"blinding":…}`, the value in decimal (all of a u128) and the
//! blinding's 48 bytes in hex.

use orbinum_wasm::api;
use serde_json::json;

use crate::support::hex48;

#[test]
fn value_in_decimal_and_blinding_in_hex() {
    let (value, blinding) = (u128::MAX.to_string(), "12".repeat(48));
    let note = json!({ "value": value, "asset": 6, "blinding": blinding }).to_string();
    let memo = api::seal_tagged(&"55".repeat(32), 4, &hex48(1), &note).unwrap();
    let leaf = api::note_commitment(&value, 6, &hex48(1), &blinding).unwrap();
    assert_eq!(
        api::open_tagged(&"55".repeat(32), 4, &leaf, &memo).unwrap(),
        Some(format!(
            r#"{{"value":"{}","asset":6,"blinding":"{}"}}"#,
            u128::MAX,
            "12".repeat(48)
        ))
    );
}
