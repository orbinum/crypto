//! `hex48`: a digest's 48 bytes of `seed` in hex, each byte masked to 6 bits so every
//! word is small, so always canonical.

pub fn hex48(seed: u8) -> String {
    hex::encode([seed; 48].map(|b| b & 0x3f))
}
