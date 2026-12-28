//! `verifyUnshield`: `api::verify_unshield`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = verifyUnshield)]
pub fn verify_unshield(statement: &str, chain: &str, proof: &[u8]) -> Result<(), JsError> {
    js(api::verify_unshield(statement, chain, proof))
}
