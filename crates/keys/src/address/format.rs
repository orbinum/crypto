//! The constants of a bundle and its address.
//!
//! `VERSION`: the byte that opens a bundle and an address's data. `HRP`: the bech32m
//! prefix of an address. `BUNDLE_BYTES`: a bundle's length, version ‖ owner ‖ X-Wing
//! public key.

use orbinum_primitives::DIGEST_BYTES;

use crate::xwing::PUBLIC_KEY_BYTES;

pub const VERSION: u8 = 1;
pub const HRP: &str = "orbpq";
pub const BUNDLE_BYTES: usize = 1 + DIGEST_BYTES + PUBLIC_KEY_BYTES;
