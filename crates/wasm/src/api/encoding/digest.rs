//! `digest`: a digest from the hex of its 48 bytes, refusing non-canonical words.

use orbinum_primitives::{digest_from_bytes, Digest, DIGEST_BYTES};

use super::bytes::bytes;
use crate::api::error::{err, Result};

pub fn digest(s: &str, what: &str) -> Result<Digest> {
    digest_from_bytes(&bytes::<DIGEST_BYTES>(s, what)?).map_err(|e| err(what, e))
}
