//! Unit tests of `api`.
//!
//! ```text
//! air_ids    every statement this build proves, as the AIR crate names it
//! error      the message of a refusal
//! encoding   hex, digests, decimals, JSON and entropy, and their refusals
//! hash       the shared hasher, through the functions that hash with it
//! path       a path's siblings, and a sibling refused
//! keys       every key against `orbinum-keys`, and a root of the wrong length
//! signing    the account key, its account and signatures against `orbinum-keys`
//! call       call digests and accounts against the primitives
//! memo       every memo function against `orbinum-memo`, and its refusals
//! notes      every note value against the primitives, and its refusals
//! unshield   the witness and statement fields, and the entry points' refusals
//! transfer   the shapes, the witness and statement fields, and the entry points' refusals
//! ```

mod air_ids;
mod call;
mod encoding;
mod error;
mod hash;
mod keys;
mod memo;
mod notes;
mod path;
mod signing;
mod transfer;
mod unshield;
