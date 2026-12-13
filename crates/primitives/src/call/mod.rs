//! Keyless call accounts, for private calls.
//!
//! ```text
//! view_key       view = C(tag(VIEW), sk), what a watch-only wallet holds
//! call_block     [CALL, index, 0…]
//! call_digest    C(view, call_block(index)), the public value of a call spend
//! call_account   ACCOUNT_BYTES, and the EVM address of a call digest
//! ```

mod call_account;
mod call_block;
mod call_digest;
mod view_key;

pub use call_account::{call_account, ACCOUNT_BYTES};
pub use call_block::call_block;
pub use call_digest::call_digest;
pub use view_key::view_key;
