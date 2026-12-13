//! The end-to-end tests of `orbinum-primitives`: whole flows across layers.
//!
//! ```text
//! vectors         `vectors/primitives.json` still holds: every consumer's reference
//! note_life       a note from spending key to nullifier, and its domains kept apart
//! refusals        non-canonical assets and short paths refused through the flows
//! merkle_roots    two leaves of one sparse tree reach the same root
//! call_accounts   a view key's call accounts, rebuilt by a watch-only wallet
//! support         fixtures (`../support`)
//! ```

#[path = "../support/mod.rs"]
mod support;

mod call_accounts;
mod merkle_roots;
mod note_life;
mod refusals;
mod vectors;
