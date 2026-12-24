//! Unit tests of `keys`.
//!
//! ```text
//! root              a root of any length but 32 refused by every function that takes one
//! spending_key      the wallet root's spending key
//! account_address   the owner, the `orbpq1` address and its bundle
//! owner             the owner of a spending key
//! nullifier_key     the nullifier key of a spending key
//! bound_output      the blinding and hidden owner of a bound output
//! view_key          the wallet root's view key, the primitives' of the spending key
//! ```

mod account_address;
mod bound_output;
mod nullifier_key;
mod owner;
mod root;
mod spending_key;
mod view_key;
