//! `proveTransfer`: `api::prove_transfer`, as a `ProveResult`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;
use crate::bindings::ProveResult;

#[wasm_bindgen(js_name = proveTransfer)]
pub fn prove_transfer(witness: &str, chain: &str, entropy: &[u8]) -> Result<ProveResult, JsError> {
    js(api::prove_transfer(witness, chain, entropy)).map(Into::into)
}
