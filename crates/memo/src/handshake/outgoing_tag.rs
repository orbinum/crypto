//! `outgoing_tag`: `kdf(OUTGOING_TAG, outgoing_secret)`, the tag a handshake carries so
//! the sender finds its recovery block again.

use crate::kdf::{kdf, labels};
use crate::layout::TAG_LEN;

pub fn outgoing_tag(outgoing_secret: &[u8; 32]) -> [u8; TAG_LEN] {
    kdf(labels::OUTGOING_TAG, &[outgoing_secret])
}
