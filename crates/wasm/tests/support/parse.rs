//! `parse`: JSON text as a value.

use serde_json::Value;

pub fn parse(s: &str) -> Value {
    serde_json::from_str(s).unwrap()
}
