//! `PathStepJson` is `{ "sibling": hex, "right": bool }` both ways, and refuses any
//! other field.

use orbinum_wasm::api::PathStepJson;

#[test]
fn sibling_and_right_both_ways() {
    let step = PathStepJson {
        sibling: "ab".into(),
        right: true,
    };
    let text = serde_json::to_string(&step).unwrap();
    assert_eq!(text, r#"{"sibling":"ab","right":true}"#);
    let back: PathStepJson = serde_json::from_str(&text).unwrap();
    assert_eq!((back.sibling.as_str(), back.right), ("ab", true));
    assert!(
        serde_json::from_str::<PathStepJson>(r#"{"sibling":"ab","right":true,"x":1}"#).is_err()
    );
}
