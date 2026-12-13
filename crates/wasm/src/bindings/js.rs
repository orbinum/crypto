//! `js`: an `api` result with its error turned into a JS `Error` carrying its message.

use wasm_bindgen::JsError;

use crate::api::Error;

pub fn js<T>(r: Result<T, Error>) -> Result<T, JsError> {
    r.map_err(|e| JsError::new(&e.0))
}
