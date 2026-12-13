//! `digest` reads 12 little-endian `u32` words and refuses one at or above
//! p = 2^31 − 2^24 + 1: p − 1 is the largest word accepted.

use orbinum_primitives::{digest_from_bytes, note, Hasher};
use orbinum_wasm::api::{self, Error};

fn with_first_word(word: [u8; 4]) -> String {
    let mut bytes = [0u8; 48];
    bytes[..4].copy_from_slice(&word);
    hex::encode(bytes)
}

#[test]
fn the_words_are_little_endian_and_below_p() {
    let largest = with_first_word([0x00, 0x00, 0x00, 0x7f]);
    let bytes: [u8; 48] = hex::decode(&largest).unwrap().try_into().unwrap();
    let d = digest_from_bytes(&bytes).unwrap();
    assert_eq!(
        api::owner(&largest).unwrap(),
        hex::encode(orbinum_primitives::digest_to_bytes(&note::owner(
            &Hasher::new(),
            &d
        )))
    );
}

#[test]
fn a_word_at_p_or_above_is_refused() {
    assert_eq!(
        api::owner(&with_first_word([0x01, 0x00, 0x00, 0x7f])),
        Err(Error("sk: NonCanonicalElement".into()))
    );
    assert_eq!(
        api::owner(&"ff".repeat(48)),
        Err(Error("sk: NonCanonicalElement".into()))
    );
}
