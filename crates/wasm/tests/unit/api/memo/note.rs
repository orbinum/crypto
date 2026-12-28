//! `note` is crate-private: seen through `seal_tagged`, a note is the memo crate's
//! plaintext of its fields, each field is refused by name, and a note the pool could
//! not hold (a blinding or asset at or above p) is refused as such.

use orbinum_memo::{tagged, ChainKey, NotePlaintext};
use orbinum_primitives::{digest_from_bytes, Hasher};
use orbinum_wasm::api::{self, Error};
use serde_json::json;

use crate::support::hex48;

fn seal(note: serde_json::Value) -> Result<Vec<u8>, Error> {
    api::seal_tagged(&"44".repeat(32), 1, &hex48(9), &note.to_string())
}

#[test]
fn a_note_is_its_plaintext() {
    let plain = NotePlaintext {
        value: 9,
        asset: 3,
        blinding: [0x11; 48],
    };
    let owner = digest_from_bytes(&hex::decode(hex48(9)).unwrap().try_into().unwrap()).unwrap();
    let message = ChainKey([0x44; 32]).message(1);
    assert_eq!(
        seal(json!({ "value": "9", "asset": 3, "blinding": "11".repeat(48) })).unwrap(),
        tagged::seal(&Hasher::new(), &message, &owner, &plain)
            .unwrap()
            .to_vec()
    );
}

#[test]
fn each_field_is_refused_by_name() {
    assert_eq!(
        seal(json!({ "value": "x", "asset": 0, "blinding": "11".repeat(48) })),
        Err(Error(
            "note value: ParseIntError { kind: InvalidDigit }".into()
        ))
    );
    assert_eq!(
        seal(json!({ "value": "1", "asset": 0, "blinding": "11" })),
        Err(Error("note blinding: expected 48 bytes, got 1".into()))
    );
    let e =
        seal(json!({ "value": "1", "asset": 0, "blinding": "11".repeat(48), "x": 1 })).unwrap_err();
    assert!(
        e.0.starts_with("note: malformed JSON (Data) at line 1"),
        "{}",
        e.0
    );
}

#[test]
fn a_note_the_pool_could_not_hold_is_refused() {
    let refused = || Error("note: asset or blinding is not a canonical field element".into());
    assert_eq!(
        seal(json!({ "value": "1", "asset": 0, "blinding": "ff".repeat(48) })),
        Err(refused())
    );
    assert_eq!(
        seal(json!({ "value": "1", "asset": u32::MAX, "blinding": "11".repeat(48) })),
        Err(refused())
    );
}
