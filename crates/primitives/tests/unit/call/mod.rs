//! Unit tests of `call`.
//!
//! ```text
//! view_key       the tagged compression of the key, apart from the owner
//! call_block     the layout, and indices refused at p
//! call_digest    the compression of view key and call block, one per index
//! call_account   the first 20 bytes of the digest's encoding
//! ```

mod call_account;
mod call_block;
mod call_digest;
mod view_key;
