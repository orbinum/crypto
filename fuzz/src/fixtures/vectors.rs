//! `vector`: a JSON file under the repository's `vectors/`, read at build time so a target
//! runs from any directory; `hex_of`: a hex field of it as bytes.

use serde_json::Value;

pub fn vector(name: &str) -> Value {
    let text = match name {
        "memo" => include_str!("../../../vectors/memo.json"),
        "address" => include_str!("../../../vectors/address.json"),
        _ => unreachable!("no vector {name}"),
    };
    serde_json::from_str(text).expect("vectors parse")
}

pub fn hex_of(v: &Value) -> Vec<u8> {
    hex::decode(v.as_str().expect("a hex string")).expect("valid hex")
}
