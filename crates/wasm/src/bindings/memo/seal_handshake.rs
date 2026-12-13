//! `sealHandshake`: `api::seal_handshake`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = sealHandshake)]
pub fn seal_handshake(
    root: &[u8],
    account: u32,
    index: u64,
    address: &str,
    bundle: &str,
    note: &str,
) -> Result<String, JsError> {
    js(api::seal_handshake(
        root, account, index, address, bundle, note,
    ))
}
