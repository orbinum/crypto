//! `selfChannel`: `api::self_channel`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = selfChannel)]
pub fn self_channel(root: &[u8], account: u32) -> Result<String, JsError> {
    js(api::self_channel(root, account))
}
