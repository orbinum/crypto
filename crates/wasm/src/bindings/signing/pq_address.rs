//! `pqAddress`: `api::pq_address`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = pqAddress)]
pub fn pq_address(public_key: &str) -> Result<String, JsError> {
    js(api::pq_address(public_key))
}
