//! `nullifier`: `api::nullifier`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen]
pub fn nullifier(commitment: &str, nk: &str) -> Result<String, JsError> {
    js(api::nullifier(commitment, nk))
}
