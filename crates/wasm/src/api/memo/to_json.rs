//! `to_json`: a value as compact JSON.

use serde::Serialize;

pub fn to_json<T: Serialize>(v: &T) -> String {
    serde_json::to_string(v).expect("serializable")
}
