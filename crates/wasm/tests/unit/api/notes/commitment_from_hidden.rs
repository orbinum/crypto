//! `commitment_from_hidden` gives the commitment `note_commitment` gives for the owner
//! and blinding behind the hidden owner, and refuses what it refuses.

use orbinum_wasm::api::{self, Error};

use crate::support::hex48;

#[test]
fn it_is_the_notes_commitment() {
    let (owner, blinding) = (hex48(1), hex48(2));
    let hidden = api::hidden_owner(&owner, &blinding).unwrap();
    assert_eq!(
        api::commitment_from_hidden("1234", 7, &hidden).unwrap(),
        api::note_commitment("1234", 7, &owner, &blinding).unwrap()
    );
}

#[test]
fn a_bad_value_asset_or_hidden_owner_is_refused() {
    assert_eq!(
        api::commitment_from_hidden("", 0, &hex48(1)),
        Err(Error("value: ParseIntError { kind: Empty }".into()))
    );
    assert_eq!(
        api::commitment_from_hidden("1", u32::MAX, &hex48(1)),
        Err(Error("commitment: AssetOutOfRange".into()))
    );
    assert_eq!(
        api::commitment_from_hidden("1", 0, &"ff".repeat(48)),
        Err(Error("hidden: NonCanonicalElement".into()))
    );
}
