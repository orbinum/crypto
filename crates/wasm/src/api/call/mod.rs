//! Call accounts from a view key.
//!
//! ```text
//! call_digest    the digest of call account `index`
//! call_account   the EVM address of a call digest
//! ```

mod call_account;
mod call_digest;

pub use call_account::call_account;
pub use call_digest::call_digest;
