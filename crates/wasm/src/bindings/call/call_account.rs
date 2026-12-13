//! `callAccount`: `api::call_account`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = callAccount)]
pub fn call_account(call: &str) -> Result<String, JsError> {
    js(api::call_account(call))
}
