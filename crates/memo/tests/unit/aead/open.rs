//! `open` returns what `seal` sealed, and `None` for any changed byte, another key,
//! another `aad`, or a sealed message of another length.

use orbinum_memo::aead;
use orbinum_memo::layout::MAC_LEN;

const N: usize = 40;

fn sealed(key: &[u8; 32], aad: &[u8], plaintext: &[u8; N]) -> [u8; N + MAC_LEN] {
    let mut out = [0u8; N + MAC_LEN];
    aead::seal(key, aad, plaintext, &mut out);
    out
}

#[test]
fn it_opens_what_seal_sealed() {
    let plaintext: [u8; N] = core::array::from_fn(|i| i as u8);
    let out = sealed(&[7u8; 32], b"aad", &plaintext);
    assert_eq!(aead::open::<N>(&[7u8; 32], b"aad", &out), Some(plaintext));
}

#[test]
fn any_tampering_is_refused() {
    let key = [7u8; 32];
    let out = sealed(&key, b"aad", &[9u8; N]);
    for i in 0..out.len() {
        let mut bad = out;
        bad[i] ^= 1;
        assert_eq!(aead::open::<N>(&key, b"aad", &bad), None, "byte {i}");
    }
    assert_eq!(aead::open::<N>(&[8u8; 32], b"aad", &out), None);
    assert_eq!(aead::open::<N>(&key, b"aae", &out), None);
    assert_eq!(aead::open::<N>(&key, b"", &out), None);
}

#[test]
fn another_length_is_refused() {
    let key = [7u8; 32];
    let out = sealed(&key, b"aad", &[9u8; N]);
    assert_eq!(aead::open::<N>(&key, b"aad", &out[..N + MAC_LEN - 1]), None);
    let mut longer = out.to_vec();
    longer.push(0);
    assert_eq!(aead::open::<N>(&key, b"aad", &longer), None);
    assert_eq!(aead::open::<{ N - 1 }>(&key, b"aad", &out), None);
    assert_eq!(aead::open::<N>(&key, b"aad", &[]), None);
}
