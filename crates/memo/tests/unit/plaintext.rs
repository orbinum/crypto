//! `NotePlaintext`: `value u128 LE ‖ asset u32 LE ‖ blinding`, decoded back to the same
//! note, and the notes the pool could not hold refused: an asset or a blinding word
//! that is not a canonical KoalaBear element. `commitment` is
//! `orbinum_primitives::note::commitment` of the note to the owner, as bytes: another
//! owner, value, asset or blinding gives another, and a note the pool could not hold has
//! none.

use orbinum_memo::layout::*;
use orbinum_memo::NotePlaintext;
use orbinum_primitives::{digest_from_bytes, digest_to_bytes, note, DIGEST_BYTES};

use crate::support::{bundle, hasher, note_of, root};

#[test]
fn it_encodes_value_asset_and_blinding_in_order() {
    let note = NotePlaintext {
        value: 0x0102_0304_0506_0708_090a_0b0c_0d0e_0f10,
        asset: 0x0a0b_0c0d,
        blinding: [0x22; DIGEST_BYTES],
    };
    let bytes = note.encode();
    assert_eq!(bytes.len(), PLAINTEXT_LEN);
    assert_eq!(bytes[..16], note.value.to_le_bytes());
    assert_eq!(bytes[16..20], [0x0d, 0x0c, 0x0b, 0x0a]);
    assert_eq!(bytes[20..], [0x22; DIGEST_BYTES]);
    assert_eq!(NotePlaintext::decode(&bytes), Some(note));
    assert!(note.is_valid());
}

#[test]
fn the_largest_canonical_asset_is_held_and_the_order_is_not() {
    let mut note = note_of(5);
    note.asset = 0x7f00_0000;
    assert!(note.is_valid());
    assert_eq!(NotePlaintext::decode(&note.encode()), Some(note));
    note.asset = 0x7f00_0001;
    assert!(!note.is_valid());
    note.asset = u32::MAX;
    assert!(!note.is_valid());
    let mut note = note_of(5);
    note.blinding[44..].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(!note.is_valid());
    assert_eq!(NotePlaintext::decode(&note.encode()), None);
}

#[test]
fn plaintexts_the_pool_could_not_hold_are_refused() {
    let mut bad = note_of(1).encode();
    bad[16..20].copy_from_slice(&0x7f00_0001u32.to_le_bytes());
    assert_eq!(NotePlaintext::decode(&bad), None);
    let mut bad = note_of(1).encode();
    bad[20..24].copy_from_slice(&0x7f00_0001u32.to_le_bytes());
    assert_eq!(NotePlaintext::decode(&bad), None);
    assert_eq!(
        NotePlaintext::decode(&note_of(u128::MAX).encode()),
        Some(note_of(u128::MAX))
    );
    assert_eq!(format_of(&[FORMAT_TAGGED; TAGGED_LEN - 1]), None);
    assert_eq!(format_of(&[0x13; TAGGED_LEN]), None);
}

#[test]
fn it_is_the_commitment_of_the_note_to_the_owner() {
    let owner = bundle(&root(1), 0).owner;
    let n = note_of(1_000);
    let expected = note::commitment(
        hasher(),
        n.value,
        n.asset,
        &owner,
        &digest_from_bytes(&n.blinding).unwrap(),
    )
    .unwrap();
    assert_eq!(
        n.commitment(hasher(), &owner),
        Some(digest_to_bytes(&expected))
    );
}

#[test]
fn every_field_and_the_owner_change_it() {
    let owner = bundle(&root(1), 0).owner;
    let n = note_of(1_000);
    let base = n.commitment(hasher(), &owner).unwrap();
    let mut asset = n;
    asset.asset = 1;
    let mut blinding = n;
    blinding.blinding[0] ^= 1;
    for (other_owner, other) in [
        (bundle(&root(2), 0).owner, n),
        (owner, note_of(1_001)),
        (owner, asset),
        (owner, blinding),
    ] {
        assert_ne!(other.commitment(hasher(), &other_owner), Some(base));
    }
}

#[test]
fn a_note_no_leaf_could_hold_has_none() {
    let owner = bundle(&root(1), 0).owner;
    let mut asset = note_of(1);
    asset.asset = 0x7f00_0001;
    let mut blinding = note_of(1);
    blinding.blinding = [0xff; 48];
    assert_eq!(asset.commitment(hasher(), &owner), None);
    assert_eq!(blinding.commitment(hasher(), &owner), None);
}
