//! `owner`: `api::owner`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen]
pub fn owner(sk: &str) -> Result<String, JsError> {
    js(api::owner(sk))
}
