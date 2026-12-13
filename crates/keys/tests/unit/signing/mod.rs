//! Unit tests of `signing`.
//!
//! ```text
//! address         SHAKE256 of the label, the scheme and the key, 20 bytes
//! account_id      the address, then the EVM suffix
//! public_key      verification: context, message, key and signature all bind
//! secret_key      FIPS 204 signing: deterministic and hedged, both verify
//! ```

mod account_id;
mod address;
mod public_key;
mod secret_key;
