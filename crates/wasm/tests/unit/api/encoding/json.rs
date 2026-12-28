//! `json` refuses text that is not JSON, a field the shape does not have, a missing field
//! and a value of the wrong type, with what was being read, the kind of error and where:
//! never serde's message, which would quote the value it refused.

use orbinum_wasm::api;
use serde_json::json;

use crate::support::hex48;

#[test]
fn not_json_is_refused() {
    let e = api::merkle_root(&hex48(1), "?").unwrap_err();
    assert_eq!(e.0, "path: malformed JSON (Syntax) at line 1 column 1");
}

#[test]
fn a_field_the_shape_does_not_have_is_refused() {
    let steps = json!([{ "sibling": hex48(2), "right": true, "left": false }]);
    let e = api::merkle_root(&hex48(1), &steps.to_string()).unwrap_err();
    assert!(
        e.0.starts_with("path: malformed JSON (Data) at line 1"),
        "{}",
        e.0
    );
}

#[test]
fn a_missing_field_is_refused() {
    let steps = json!([{ "sibling": hex48(2) }]);
    let e = api::merkle_root(&hex48(1), &steps.to_string()).unwrap_err();
    assert!(
        e.0.starts_with("path: malformed JSON (Data) at line 1"),
        "{}",
        e.0
    );
}

#[test]
fn a_value_of_the_wrong_type_is_not_echoed() {
    let steps = json!([{ "sibling": 987_654_321, "right": true }]);
    let e = api::merkle_root(&hex48(1), &steps.to_string()).unwrap_err();
    assert!(e.0.starts_with("path: malformed JSON (Data)"), "{}", e.0);
    assert!(!e.0.contains("987654321"), "{}", e.0);
}
