//! `accountAddress`: `api::account_address`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = accountAddress)]
pub fn account_address(root: &[u8], account: u32) -> Result<String, JsError> {
    js(api::account_address(root, account))
}
