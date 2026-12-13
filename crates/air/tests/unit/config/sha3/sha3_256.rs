//! `Sha3_256`: bytes fed one by one through its 512-byte buffer and slices fed
//! whole hash the same as SHA3-256 of the concatenation, on both sides of a buffer
//! boundary.

use orbinum_air::config::sha3::Sha3_256;
use p3_symmetric::CryptographicHasher;
use tiny_keccak::{Hasher, Sha3};

fn reference(bytes: &[u8]) -> [u8; 32] {
    let mut h = Sha3::v256();
    h.update(bytes);
    let mut out = [0u8; 32];
    h.finalize(&mut out);
    out
}

#[test]
fn bytes_hash_as_one_piece_across_the_buffer() {
    for len in [0, 1, 511, 512, 513, 1024, 1500] {
        let bytes: Vec<u8> = (0..len).map(|i| (i * 7 + 3) as u8).collect();
        assert_eq!(
            Sha3_256.hash_iter(bytes.iter().copied()),
            reference(&bytes),
            "{len}"
        );
    }
}

#[test]
fn slices_hash_as_their_concatenation() {
    let bytes: Vec<u8> = (0..1500).map(|i| (i % 251) as u8).collect();
    let (a, rest) = bytes.split_at(700);
    let (b, c) = rest.split_at(1);
    assert_eq!(Sha3_256.hash_iter_slices([a, b, c]), reference(&bytes));
    assert_eq!(
        Sha3_256.hash_iter_slices([bytes.as_slice()]),
        reference(&bytes)
    );
}
