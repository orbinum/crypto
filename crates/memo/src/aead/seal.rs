//! `seal`: `plaintext` sealed under `key` and `aad` with the zero nonce, written to
//! `out` as `ciphertext(N) ‖ MAC(16)`; `out` is `N + MAC_LEN` bytes.

use chacha20poly1305::aead::{AeadInPlace, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};

use crate::layout::MAC_LEN;

pub fn seal<const N: usize>(key: &[u8; 32], aad: &[u8], plaintext: &[u8; N], out: &mut [u8]) {
    debug_assert_eq!(out.len(), N + MAC_LEN);
    let (body, mac) = out.split_at_mut(N);
    body.copy_from_slice(plaintext);
    let cipher = ChaCha20Poly1305::new(Key::from_slice(key));
    let tag = cipher
        .encrypt_in_place_detached(Nonce::from_slice(&[0u8; 12]), aad, body)
        .expect("a 32-byte key and a short message always seal");
    mac.copy_from_slice(&tag);
}
