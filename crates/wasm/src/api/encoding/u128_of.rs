//! `u128_of`: a u128 from a decimal string.

use crate::api::error::{err, Result};

pub fn u128_of(s: &str, what: &str) -> Result<u128> {
    s.parse().map_err(|e| err(what, e))
}
