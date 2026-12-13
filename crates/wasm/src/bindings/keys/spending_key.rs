//! `spendingKey`: `api::spending_key`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = spendingKey)]
pub fn spending_key(root: &[u8], account: u32) -> Result<String, JsError> {
    js(api::spending_key(root, account))
}
