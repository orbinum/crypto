//! `json`: a value from its JSON. A refusal names only the kind of error and where it
//! is, never serde's message, which quotes the value it rejected (an amount, a key).

use serde::Deserialize;

use crate::api::error::{Error, Result};

pub fn json<T: for<'a> Deserialize<'a>>(s: &str, what: &str) -> Result<T> {
    serde_json::from_str(s).map_err(|e| {
        Error(format!(
            "{what}: malformed JSON ({:?}) at line {} column {}",
            e.classify(),
            e.line(),
            e.column()
        ))
    })
}
