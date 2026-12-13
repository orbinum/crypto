//! `orbpq1…` addresses (D10). The address is a hash of the recipient's bundle
//! (owner + X-Wing key); the bundle itself travels in a payment request, a
//! contact book or the on-chain registry. A sender always checks the bundle
//! against the address, so no registry, indexer or relay can swap the key.
//!
//! ```text
//! bundle  = version (1) ‖ owner (48) ‖ X-Wing public key (1216)    1265 bytes
//! hash    = SHA3-256(len(label) ‖ label ‖ bundle)
//! address = bech32m("orbpq", version ‖ hash)                       65 characters
//! ```
//!
//! ```text
//! format   the version, the prefix and a bundle's length
//! bundle   what a sender needs to pay someone, and its hash
//! orbpq    the address, its check against a bundle and its bech32m text
//! error    why a bundle or an address was refused
//! ```

mod bundle;
mod error;
mod format;
mod orbpq;

pub use bundle::Bundle;
pub use error::AddressError;
pub use format::{BUNDLE_BYTES, HRP, VERSION};
pub use orbpq::Address;
