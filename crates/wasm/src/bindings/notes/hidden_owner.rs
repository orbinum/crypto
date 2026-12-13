//! `hiddenOwner`: `api::hidden_owner`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = hiddenOwner)]
pub fn hidden_owner(owner: &str, blinding: &str) -> Result<String, JsError> {
    js(api::hidden_owner(owner, blinding))
}
