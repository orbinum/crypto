//! `signBindKey`: `api::sign_bind_key`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = signBindKey)]
pub fn sign_bind_key(
    root: &[u8],
    account: u32,
    genesis_hash: &str,
    target: &str,
    randomness: &[u8],
) -> Result<String, JsError> {
    js(api::sign_bind_key(
        root,
        account,
        genesis_hash,
        target,
        randomness,
    ))
}
