//! `seal` is ChaCha20-Poly1305 under the zero nonce, written as `ciphertext ‖ MAC`:
//! rebuilt here from `chacha20poly1305` directly, deterministic, and another key or
//! another `aad` gives another output.

use chacha20poly1305::aead::{AeadInPlace, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use orbinum_memo::aead;
use orbinum_memo::layout::MAC_LEN;

const N: usize = 40;

fn sealed(key: &[u8; 32], aad: &[u8], plaintext: &[u8; N]) -> [u8; N + MAC_LEN] {
    let mut out = [0u8; N + MAC_LEN];
    aead::seal(key, aad, plaintext, &mut out);
    out
}

#[test]
fn it_is_chacha20_poly1305_under_the_zero_nonce() {
    let (key, aad, plaintext) = ([3u8; 32], b"header", [0x5au8; N]);
    let mut body = plaintext;
    let tag = ChaCha20Poly1305::new(Key::from_slice(&key))
        .encrypt_in_place_detached(Nonce::from_slice(&[0u8; 12]), aad, &mut body)
        .unwrap();
    let out = sealed(&key, aad, &plaintext);
    assert_eq!(out[..N], body);
    assert_eq!(out[N..], tag[..]);
    assert_ne!(out[..N], plaintext);
}

#[test]
fn another_key_or_aad_seals_otherwise() {
    let plaintext = [1u8; N];
    let out = sealed(&[3u8; 32], b"a", &plaintext);
    assert_eq!(out, sealed(&[3u8; 32], b"a", &plaintext));
    assert_ne!(out, sealed(&[4u8; 32], b"a", &plaintext));
    assert_ne!(out[N..], sealed(&[3u8; 32], b"b", &plaintext)[N..]);
}
