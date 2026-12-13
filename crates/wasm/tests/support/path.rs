//! `path`: a Merkle path of 20 levels (the tree's depth) as JSON, its siblings `hex48`
//! of 40 and up, every third one on the right.

use serde_json::json;

use super::hex48::hex48;

pub fn path() -> serde_json::Value {
    json!((0..20)
        .map(|i| json!({ "sibling": hex48(i as u8 + 40), "right": i % 3 == 1 }))
        .collect::<Vec<_>>())
}
