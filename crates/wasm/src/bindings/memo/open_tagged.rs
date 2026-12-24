//! `openTagged`: `api::open_tagged`; `undefined` for a memo that is not the caller's.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = openTagged)]
pub fn open_tagged(
    channel: &str,
    n: u32,
    commitment: &str,
    memo: &[u8],
) -> Result<Option<String>, JsError> {
    js(api::open_tagged(channel, n, commitment, memo))
}
