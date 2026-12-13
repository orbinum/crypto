//! `outgoingTag`: `api::outgoing_tag`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = outgoingTag)]
pub fn outgoing_tag(root: &[u8], account: u32, index: u64) -> Result<String, JsError> {
    js(api::outgoing_tag(root, account, index))
}
