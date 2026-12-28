//! `openHandshake`: `api::open_handshake`; `undefined` for a memo that is not the caller's.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = openHandshake)]
pub fn open_handshake(
    root: &[u8],
    account: u32,
    commitment: &str,
    memo: &[u8],
) -> Result<Option<String>, JsError> {
    js(api::open_handshake(root, account, commitment, memo))
}
