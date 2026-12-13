//! `commitmentFromHidden`: `api::commitment_from_hidden`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = commitmentFromHidden)]
pub fn commitment_from_hidden(value: &str, asset: u32, hidden: &str) -> Result<String, JsError> {
    js(api::commitment_from_hidden(value, asset, hidden))
}
