//! `callDigest`: `api::call_digest`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = callDigest)]
pub fn call_digest(view: &str, index: u32) -> Result<String, JsError> {
    js(api::call_digest(view, index))
}
