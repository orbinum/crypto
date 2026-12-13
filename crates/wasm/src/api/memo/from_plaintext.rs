//! `note_json`: a note plaintext as `NoteJson`. The file is `from_plaintext` because
//! `note_json` holds the type.

use orbinum_memo::NotePlaintext;

use super::note_json::NoteJson;

pub fn note_json(n: &NotePlaintext) -> NoteJson {
    NoteJson {
        value: n.value.to_string(),
        asset: n.asset,
        blinding: hex::encode(n.blinding),
    }
}
