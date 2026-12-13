//! `open_tagged` returns the note sealed as message `n`, and nothing at another index,
//! on another channel, or for bytes that are not a memo.

use orbinum_wasm::api::{self, NoteJson};

use crate::support::note;

#[test]
fn its_note_at_its_own_index_only() {
    let ck = "bb".repeat(32);
    let memo = api::seal_tagged(&ck, 3, &note("42")).unwrap();
    let opened: NoteJson =
        serde_json::from_str(&api::open_tagged(&ck, 3, &memo).unwrap().unwrap()).unwrap();
    assert_eq!(
        opened,
        serde_json::from_str::<NoteJson>(&note("42")).unwrap()
    );
    assert_eq!(api::open_tagged(&ck, 2, &memo).unwrap(), None);
    assert_eq!(api::open_tagged(&"cc".repeat(32), 3, &memo).unwrap(), None);
    assert_eq!(api::open_tagged(&ck, 3, &[]).unwrap(), None);
}
