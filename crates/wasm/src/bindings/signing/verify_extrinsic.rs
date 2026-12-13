//! `verifyExtrinsic`: `api::verify_extrinsic`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = verifyExtrinsic)]
pub fn verify_extrinsic(
    public_key: &str,
    signer: &str,
    payload: &[u8],
    signature: &str,
) -> Result<bool, JsError> {
    js(api::verify_extrinsic(
        public_key, signer, payload, signature,
    ))
}
