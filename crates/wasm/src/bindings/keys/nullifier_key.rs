//! `nullifierKey`: `api::nullifier_key`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = nullifierKey)]
pub fn nullifier_key(sk: &str) -> Result<String, JsError> {
    js(api::nullifier_key(sk))
}
