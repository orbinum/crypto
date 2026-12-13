//! `memoTag`: `api::memo_tag`; `undefined` for anything but a tagged memo.

use wasm_bindgen::prelude::*;

use crate::api;

#[wasm_bindgen(js_name = memoTag)]
pub fn memo_tag(memo: &[u8]) -> Option<String> {
    api::memo_tag(memo)
}
