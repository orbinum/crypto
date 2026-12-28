//! Fixtures shared by the unit and the end-to-end tests.
//!
//! ```text
//! chain              the chain id the proofs are bound to, as hex
//! cm                 the commitment of a memo's note to an owner
//! hex48              a digest's 48 bytes in hex, every word small, so always canonical
//! path               a full-depth Merkle path as JSON
//! unshield_witness   an unshield witness of root `[7; 32]`'s account 0
//! transfer_witness   a balanced n → n transfer witness of root `[3; 32]`'s account 1
//! note               a note as the JSON a memo seals
//! parse              JSON text as a value
//! wallets            ALICE and BOB, the roots of two wallets
//! ```

mod chain;
mod cm;
mod hex48;
mod note;
mod parse;
mod path;
mod transfer_witness;
mod unshield_witness;
mod wallets;

pub use chain::CHAIN;
pub use cm::cm;
pub use hex48::hex48;
pub use note::note;
pub use parse::parse;
pub use path::path;
pub use transfer_witness::transfer_witness;
pub use unshield_witness::unshield_witness;
pub use wallets::{ALICE, BOB};
