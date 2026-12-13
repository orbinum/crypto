//! `json`: a value from its JSON.

use serde::Deserialize;

use crate::api::error::{err, Result};

pub fn json<T: for<'a> Deserialize<'a>>(s: &str, what: &str) -> Result<T> {
    serde_json::from_str(s).map_err(|e| err(what, e))
}
