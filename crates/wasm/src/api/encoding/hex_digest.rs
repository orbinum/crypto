//! `hex_digest`: a digest as the hex of its 48 bytes.

use orbinum_primitives::{digest_to_bytes, Digest};

pub fn hex_digest(d: &Digest) -> String {
    hex::encode(digest_to_bytes(d))
}
