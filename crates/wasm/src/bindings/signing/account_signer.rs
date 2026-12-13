//! `accountSigner`: `api::account_signer`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = accountSigner)]
pub fn account_signer(root: &[u8], account: u32) -> Result<String, JsError> {
    js(api::account_signer(root, account))
}
