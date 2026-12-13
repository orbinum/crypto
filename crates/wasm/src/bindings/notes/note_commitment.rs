//! `noteCommitment`: `api::note_commitment`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = noteCommitment)]
pub fn note_commitment(
    value: &str,
    asset: u32,
    owner: &str,
    blinding: &str,
) -> Result<String, JsError> {
    js(api::note_commitment(value, asset, owner, blinding))
}
