//! `Sealed`: what `seal_handshake` returns, `{ memo, channel }`: the memo in hex and the
//! channel it opens.

use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Sealed {
    pub memo: String,
    pub channel: String,
}
