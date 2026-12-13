//! `airIds`: `api::air_ids`.

use wasm_bindgen::prelude::*;

use crate::api;

#[wasm_bindgen(js_name = airIds)]
pub fn air_ids() -> String {
    api::air_ids()
}
