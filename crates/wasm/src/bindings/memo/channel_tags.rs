//! `channelTags`: `api::channel_tags`.

use wasm_bindgen::prelude::*;

use crate::api;
use crate::bindings::js::js;

#[wasm_bindgen(js_name = channelTags)]
pub fn channel_tags(channel: &str, from: u32, count: u32) -> Result<String, JsError> {
    js(api::channel_tags(channel, from, count))
}
