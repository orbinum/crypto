//! An account's ML-DSA-44 key from the 32-byte wallet root: its public key, EVM
//! address and account, and the three kinds of message it signs.
//!
//! ```text
//! account_signer     the account's public key, address and account
//! pq_address         the EVM address of a public key
//! pq_account_id      the account of a public key
//! sign_extrinsic     a signature over `signer ‖ payload`
//! sign_bind_key      the proof that binds the key to an account
//! sign_rotate_key    the bound key's consent to its replacement
//! verify_extrinsic   whether a signature over a signing payload verifies
//! public_key         an ML-DSA-44 public key from hex
//! signed_message     what an extrinsic signature covers: `signer ‖ payload`
//! ```

mod account_signer;
mod pq_account_id;
mod pq_address;
mod public_key;
mod sign_bind_key;
mod sign_extrinsic;
mod sign_rotate_key;
mod signed_message;
mod verify_extrinsic;

pub use account_signer::account_signer;
pub use pq_account_id::pq_account_id;
pub use pq_address::pq_address;
pub use sign_bind_key::sign_bind_key;
pub use sign_extrinsic::sign_extrinsic;
pub use sign_rotate_key::sign_rotate_key;
pub use verify_extrinsic::verify_extrinsic;
