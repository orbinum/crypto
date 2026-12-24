//! `note_key` is `kdf(NOTE_KEY, key ‖ cm)`; it is never the key it binds, and any bit of
//! the key or of the commitment changes it.

use orbinum_memo::kdf::{kdf, labels, note_key};

#[test]
fn it_is_the_labelled_derivation_of_the_key_and_the_commitment() {
    let (key, cm) = ([7u8; 32], [9u8; 48]);
    assert_eq!(
        note_key(&key, &cm),
        kdf::<32>(labels::NOTE_KEY, &[&key, &cm])
    );
    assert_ne!(note_key(&key, &cm), key);
}

#[test]
fn every_bit_of_either_part_changes_it() {
    let (key, cm) = ([7u8; 32], [9u8; 48]);
    let base = note_key(&key, &cm);
    for i in 0..32 * 8 {
        let mut k = key;
        k[i / 8] ^= 1 << (i % 8);
        assert_ne!(note_key(&k, &cm), base, "key bit {i}");
    }
    for i in 0..48 * 8 {
        let mut c = cm;
        c[i / 8] ^= 1 << (i % 8);
        assert_ne!(note_key(&key, &c), base, "cm bit {i}");
    }
}
