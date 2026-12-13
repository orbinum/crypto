//! `note`: a note plaintext from its JSON (`NoteJson`), refusing one whose asset or
//! blinding is not a canonical field element.

use orbinum_memo::NotePlaintext;
use orbinum_primitives::DIGEST_BYTES;

use super::note_json::NoteJson;
use crate::api::encoding::{bytes, json, u128_of};
use crate::api::error::{Error, Result};

pub fn note(note_json: &str) -> Result<NotePlaintext> {
    let n: NoteJson = json(note_json, "note")?;
    let plain = NotePlaintext {
        value: u128_of(&n.value, "note value")?,
        asset: n.asset,
        blinding: bytes::<DIGEST_BYTES>(&n.blinding, "note blinding")?,
    };
    if !plain.is_valid() {
        return Err(Error(
            "note: asset or blinding is not a canonical field element".into(),
        ));
    }
    Ok(plain)
}
