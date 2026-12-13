//! `proveUnshield`: `api::prove_unshield`, as a `ProveResult`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;
use crate::bindings::ProveResult;

#[wasm_bindgen(js_name = proveUnshield)]
pub fn prove_unshield(witness: &str, entropy: &[u8]) -> Result<ProveResult, JsError> {
    js(api::prove_unshield(witness, entropy)).map(Into::into)
}
