//! `verifyTransfer`: `api::verify_transfer`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = verifyTransfer)]
pub fn verify_transfer(statement: &str, chain: &str, proof: &[u8]) -> Result<(), JsError> {
    js(api::verify_transfer(statement, chain, proof))
}
