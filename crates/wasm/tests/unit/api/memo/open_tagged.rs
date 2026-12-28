//! `open_tagged` returns the note sealed as message `n`, under its leaf's commitment, and
//! nothing at another index, on another channel, under another commitment, for bytes
//! that are not a memo; a commitment that is not 48 bytes is refused.

use orbinum_wasm::api::{self, Error, NoteJson};

use crate::support::{cm, hex48, note};

#[test]
fn its_note_at_its_own_index_only() {
    let ck = "bb".repeat(32);
    let memo = api::seal_tagged(&ck, 3, &hex48(9), &note("42")).unwrap();
    let leaf = cm(&hex48(9), "42");
    let opened: NoteJson =
        serde_json::from_str(&api::open_tagged(&ck, 3, &leaf, &memo).unwrap().unwrap()).unwrap();
    assert_eq!(
        opened,
        serde_json::from_str::<NoteJson>(&note("42")).unwrap()
    );
    assert_eq!(api::open_tagged(&ck, 2, &leaf, &memo).unwrap(), None);
    assert_eq!(
        api::open_tagged(&"cc".repeat(32), 3, &leaf, &memo).unwrap(),
        None
    );
    assert_eq!(api::open_tagged(&ck, 3, &leaf, &[]).unwrap(), None);
    assert_eq!(
        api::open_tagged(&ck, 3, &cm(&hex48(9), "43"), &memo).unwrap(),
        None
    );
    assert_eq!(
        api::open_tagged(&ck, 3, &cm(&hex48(8), "42"), &memo).unwrap(),
        None
    );
    assert_eq!(
        api::open_tagged(&ck, 3, "00", &memo),
        Err(Error("commitment: expected 48 bytes, got 1".into()))
    );
}
