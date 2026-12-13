//! `json` refuses text that is not JSON, a field the shape does not have and a missing
//! field, with what was being read and serde's error.

use orbinum_wasm::api;
use serde_json::json;

use crate::support::hex48;

#[test]
fn not_json_is_refused() {
    let e = api::merkle_root(&hex48(1), "?").unwrap_err();
    assert!(e.0.starts_with("path: Error(\"expected value\""), "{}", e.0);
}

#[test]
fn a_field_the_shape_does_not_have_is_refused() {
    let steps = json!([{ "sibling": hex48(2), "right": true, "left": false }]);
    let e = api::merkle_root(&hex48(1), &steps.to_string()).unwrap_err();
    assert!(
        e.0.starts_with("path: Error(\"unknown field `left`"),
        "{}",
        e.0
    );
}

#[test]
fn a_missing_field_is_refused() {
    let steps = json!([{ "sibling": hex48(2) }]);
    let e = api::merkle_root(&hex48(1), &steps.to_string()).unwrap_err();
    assert!(
        e.0.starts_with("path: Error(\"missing field `right`"),
        "{}",
        e.0
    );
}
