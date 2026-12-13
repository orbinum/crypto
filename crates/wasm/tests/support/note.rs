//! `note`: the JSON of a note of `value` of asset 0, its blinding 48 bytes of `0x11`.

pub fn note(value: &str) -> String {
    serde_json::json!({ "value": value, "asset": 0, "blinding": "11".repeat(48) }).to_string()
}
