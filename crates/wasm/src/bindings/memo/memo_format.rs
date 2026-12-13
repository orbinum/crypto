//! `memoFormat`: `api::memo_format`; `undefined` for anything but a memo.

use wasm_bindgen::prelude::*;

use crate::api;

#[wasm_bindgen(js_name = memoFormat)]
pub fn memo_format(memo: &[u8]) -> Option<String> {
    api::memo_format(memo)
}
