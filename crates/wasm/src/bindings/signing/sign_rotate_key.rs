//! `signRotateKey`: `api::sign_rotate_key`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = signRotateKey)]
pub fn sign_rotate_key(
    root: &[u8],
    account: u32,
    genesis_hash: &str,
    target: &str,
    nonce: u32,
    new_public_key: &str,
    randomness: &[u8],
) -> Result<String, JsError> {
    js(api::sign_rotate_key(
        root,
        account,
        genesis_hash,
        target,
        nonce,
        new_public_key,
        randomness,
    ))
}
