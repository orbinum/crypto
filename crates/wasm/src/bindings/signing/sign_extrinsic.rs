//! `signExtrinsic`: `api::sign_extrinsic`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = signExtrinsic)]
pub fn sign_extrinsic(
    root: &[u8],
    account: u32,
    signer: &str,
    payload: &[u8],
    randomness: &[u8],
) -> Result<String, JsError> {
    js(api::sign_extrinsic(
        root, account, signer, payload, randomness,
    ))
}
