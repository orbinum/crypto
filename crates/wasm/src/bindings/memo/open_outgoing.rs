//! `openOutgoing`: `api::open_outgoing`; `undefined` for a memo that is not the caller's.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = openOutgoing)]
pub fn open_outgoing(
    root: &[u8],
    account: u32,
    index: u64,
    commitment: &str,
    memo: &[u8],
) -> Result<Option<String>, JsError> {
    js(api::open_outgoing(root, account, index, commitment, memo))
}
