//! `NoteJson` is `{ value, asset, blinding }` both ways, and refuses any other field.

use orbinum_wasm::api::NoteJson;

#[test]
fn value_asset_and_blinding_both_ways() {
    let n = NoteJson {
        value: "5".into(),
        asset: 2,
        blinding: "ab".into(),
    };
    let text = serde_json::to_string(&n).unwrap();
    assert_eq!(text, r#"{"value":"5","asset":2,"blinding":"ab"}"#);
    assert_eq!(serde_json::from_str::<NoteJson>(&text).unwrap(), n);
    assert!(serde_json::from_str::<NoteJson>(
        r#"{"value":"5","asset":2,"blinding":"ab","owner":"cd"}"#
    )
    .is_err());
}
