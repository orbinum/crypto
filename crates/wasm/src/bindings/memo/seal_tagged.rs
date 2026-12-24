//! `sealTagged`: `api::seal_tagged`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = sealTagged)]
pub fn seal_tagged(channel: &str, n: u32, owner: &str, note: &str) -> Result<Vec<u8>, JsError> {
    js(api::seal_tagged(channel, n, owner, note))
}
