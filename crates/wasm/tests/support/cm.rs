//! `cm`: the commitment, in hex, of `note(value)` to `owner`: the leaf's commitment a
//! memo of that note opens under.

use orbinum_wasm::api;

pub fn cm(owner: &str, value: &str) -> String {
    api::note_commitment(value, 0, owner, &"11".repeat(48)).unwrap()
}
