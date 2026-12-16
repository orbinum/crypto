//! Unit tests of `signing`.
//!
//! ```text
//! public_key         a key of any length but 1312 refused
//! account_signer     the key and account against `orbinum-keys`
//! pq_account_id      the account of a key, as `account_signer` gives it
//! pq_address         the address of a key, and the account built on it
//! sign_extrinsic     a signature over `signer ‖ payload`, and its refusals
//! signed_message     a signature is bound to its signer
//! sign_bind_key      a signature over `genesis_hash ‖ target`, and its refusals
//! sign_rotate_key    a signature over `genesis_hash ‖ target ‖ nonce ‖ new key`, and its refusals
//! verify_extrinsic   a signature verifies, a tampered one does not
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
