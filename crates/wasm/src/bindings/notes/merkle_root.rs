//! `merkleRoot`: `api::merkle_root`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = merkleRoot)]
pub fn merkle_root(leaf: &str, path: &str) -> Result<String, JsError> {
    js(api::merkle_root(leaf, path))
}
