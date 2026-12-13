//! `open`: the `N`-byte plaintext of `sealed` (`ciphertext ‖ MAC`) under `key` and
//! `aad` with the zero nonce. `None` on any authentication failure, and for a `sealed`
//! that is not `N + MAC_LEN` bytes.

use chacha20poly1305::aead::{AeadInPlace, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce, Tag};

use crate::layout::MAC_LEN;

pub fn open<const N: usize>(key: &[u8; 32], aad: &[u8], sealed: &[u8]) -> Option<[u8; N]> {
    if sealed.len() != N + MAC_LEN {
        return None;
    }
    let mut body = [0u8; N];
    body.copy_from_slice(&sealed[..N]);
    let cipher = ChaCha20Poly1305::new(Key::from_slice(key));
    cipher
        .decrypt_in_place_detached(
            Nonce::from_slice(&[0u8; 12]),
            aad,
            &mut body,
            Tag::from_slice(&sealed[N..]),
        )
        .ok()?;
    Some(body)
}
