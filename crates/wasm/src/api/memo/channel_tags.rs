//! `channel_tags`: the tags (hex, as a JSON list) of messages `from..from + count` of a
//! channel, at most 4096 at a time.

use super::channel::channel;
use super::to_json::to_json;
use crate::api::error::{Error, Result};

pub fn channel_tags(channel_hex: &str, from: u32, count: u32) -> Result<String> {
    if count > 4096 || from.checked_add(count).is_none() {
        return Err(Error("channel tags: at most 4096 at a time".into()));
    }
    let ck = channel(channel_hex)?;
    let tags: Vec<String> = ck
        .messages(from, count)
        .iter()
        .map(|m| hex::encode(m.tag))
        .collect();
    Ok(to_json(&tags))
}
