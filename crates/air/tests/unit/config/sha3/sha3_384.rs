//! `Sha3_384`, with `Sha3_256` beside it.
//!
//! `they_are_fips_202_sha3`: FIPS 202 test vectors for the empty message and "abc".
//!
//! `a_long_input_hashes_as_one_piece`: buffering does not change the digest: a long
//! input hashes as in one piece.
//!
//! `a_word_is_its_eight_little_endian_bytes`: one input word hashes as its 8
//! little-endian bytes, and the 48-byte digest reads back as six little-endian
//! words.
//!
//! `hex`: bytes as lowercase hex.

use orbinum_air::config::sha3::{Sha3_256, Sha3_384, SHA3_384_WORDS};
use p3_symmetric::CryptographicHasher;
use tiny_keccak::{Hasher, Sha3};

fn hex(bytes: &[u8]) -> alloc::string::String {
    bytes.iter().map(|b| alloc::format!("{b:02x}")).collect()
}

#[test]
fn they_are_fips_202_sha3() {
    assert_eq!(
        hex(&Sha3_256.hash_iter([])),
        "a7ffc6f8bf1ed76651c14756a061d662f580ff4de43b49fa82d80a4b80f8434a"
    );
    assert_eq!(
        hex(&Sha3_256.hash_iter_slices([b"ab".as_slice(), b"c"])),
        "3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532"
    );
    let words = Sha3_384.hash_iter([]);
    let bytes: alloc::vec::Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    assert_eq!(
        hex(&bytes),
        "0c63a75b845e4f7d01107d852e4c2485c51a50aaaa94fc61995e71bbee983a2ac3713831264adb47fb6bd1e058d5f004"
    );
}

#[test]
fn a_long_input_hashes_as_one_piece() {
    let words: alloc::vec::Vec<u64> = (0..1000u64).map(|i| i * 0x0101_0101).collect();
    let bytes: alloc::vec::Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let mut hasher = Sha3::v384();
    hasher.update(&bytes);
    let mut out = [0u8; 48];
    hasher.finalize(&mut out);
    let got: alloc::vec::Vec<u8> = Sha3_384
        .hash_iter(words)
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .collect();
    assert_eq!(got, out);
    assert_eq!(Sha3_256.hash_iter(bytes.iter().copied()), {
        let mut h = Sha3::v256();
        h.update(&bytes);
        let mut o = [0u8; 32];
        h.finalize(&mut o);
        o
    });
}

#[test]
fn a_word_is_its_eight_little_endian_bytes() {
    let word = 0x0102_0304_0506_0708u64;
    let mut hasher = Sha3::v384();
    hasher.update(&word.to_le_bytes());
    let mut out = [0u8; 8 * SHA3_384_WORDS];
    hasher.finalize(&mut out);
    let got = Sha3_384.hash_iter([word]);
    for (i, w) in got.iter().enumerate() {
        assert_eq!(w.to_le_bytes(), out[8 * i..8 * i + 8]);
    }
    assert_eq!(SHA3_384_WORDS, 6);
}
