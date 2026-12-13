//! `pqAccountId`: `api::pq_account_id`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = pqAccountId)]
pub fn pq_account_id(public_key: &str) -> Result<String, JsError> {
    js(api::pq_account_id(public_key))
}
