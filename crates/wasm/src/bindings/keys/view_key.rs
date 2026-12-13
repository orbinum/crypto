//! `viewKey`: `api::view_key`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = viewKey)]
pub fn view_key(root: &[u8], account: u32) -> Result<String, JsError> {
    js(api::view_key(root, account))
}
