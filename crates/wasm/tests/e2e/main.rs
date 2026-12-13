//! The end-to-end tests of `orbinum-wasm`: whole flows through `api`, the JSON
//! surface the wallet SDK sends and gets back. Run with `--release`: they prove.
//!
//! ```text
//! unshield     a note's unshield: keys, note, prove, verify, and its statement against
//!              the note functions
//! call_spend   a spend into a call account, refused without its call digest
//! transfer     every transfer shape proved and verified, and one relabelled refused
//! memo         a self note, a payment and its recovery, a refused bundle, and the
//!              tagged memos two wallets exchange after a handshake
//! json         what the npm package sees: each statement's JSON read back to the same
//!              text, and every JSON output's fields
//! support      fixtures (`../support`)
//! ```

#[path = "../support/mod.rs"]
mod support;

mod call_spend;
mod json;
mod memo;
mod transfer;
mod unshield;
