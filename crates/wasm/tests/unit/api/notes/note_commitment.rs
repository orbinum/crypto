//! `note_commitment` is the primitives' commitment, and refuses a value that is not a
//! decimal u128, an asset at or above p, and a digest by name.

use orbinum_primitives::{digest_from_bytes, digest_to_bytes, note, Digest, Hasher};
use orbinum_wasm::api::{self, Error};

use crate::support::hex48;

fn d(hex: &str) -> Digest {
    digest_from_bytes(&hex::decode(hex).unwrap().try_into().unwrap()).unwrap()
}

#[test]
fn it_is_the_primitives_commitment() {
    let (owner, blinding) = (hex48(1), hex48(2));
    let cm = note::commitment(&Hasher::new(), 1234, 7, &d(&owner), &d(&blinding)).unwrap();
    assert_eq!(
        api::note_commitment("1234", 7, &owner, &blinding).unwrap(),
        hex::encode(digest_to_bytes(&cm))
    );
}

#[test]
fn a_bad_value_asset_or_digest_is_refused() {
    let (owner, blinding) = (hex48(1), hex48(2));
    assert_eq!(
        api::note_commitment("x", 0, &owner, &blinding),
        Err(Error("value: ParseIntError { kind: InvalidDigit }".into()))
    );
    assert_eq!(
        api::note_commitment("1", u32::MAX, &owner, &blinding),
        Err(Error("commitment: AssetOutOfRange".into()))
    );
    assert_eq!(
        api::note_commitment("1", 0, "00", &blinding),
        Err(Error("owner: expected 48 bytes, got 1".into()))
    );
    assert_eq!(
        api::note_commitment("1", 0, &owner, "00"),
        Err(Error("blinding: expected 48 bytes, got 1".into()))
    );
}
