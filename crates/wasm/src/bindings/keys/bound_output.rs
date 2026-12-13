//! `boundOutput`: `api::bound_output`, its index a JS number (`u32`) widened to `u64`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = boundOutput)]
pub fn bound_output(root: &[u8], account: u32, index: u32) -> Result<String, JsError> {
    js(api::bound_output(root, account, u64::from(index)))
}
