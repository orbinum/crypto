//! `path` is crate-private: seen through `merkle_root`, a sibling that is not a digest
//! is refused under `path sibling`, whichever level it is at.

use orbinum_wasm::api::{self, Error};

use crate::support::{hex48, path};

#[test]
fn a_bad_sibling_is_refused_at_any_level() {
    for level in [0, 19] {
        let mut steps = path();
        steps[level]["sibling"] = serde_json::json!("ff".repeat(48));
        assert_eq!(
            api::merkle_root(&hex48(1), &steps.to_string()),
            Err(Error("path sibling: NonCanonicalElement".into()))
        );
    }
}
