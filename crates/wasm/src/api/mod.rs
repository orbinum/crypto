//! The logic behind the JS functions. Errors are strings: they end up as JS
//! `Error` messages.
//!
//! ```text
//! error/      the error type, its result and its constructor
//! encoding/   hex digests, 32-byte strings, decimal u128s, JSON, entropy
//! hash/       the hasher every function shares
//! path/       a Merkle path as JSON
//! keys/       spending key, owner, `orbpq1` address, bound outputs and view key
//! signing/    the account's ML-DSA-44 key: public key, account, signatures
//! call/       call digests and call accounts from a view key
//! memo/       sealing, opening and scanning memos (D6)
//! notes/      hidden owner, commitment, nullifier, Merkle root
//! unshield/   the unshield witness and statement as JSON, prove and verify
//! transfer/   the transfer witness and statement as JSON, prove and verify
//! air_ids     the statements this build proves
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

pub use air_ids::air_ids;
pub use call::{call_account, call_digest};
pub use error::Error;
pub use keys::{account_address, bound_output, nullifier_key, owner, spending_key, view_key};
pub use memo::{
    channel_tags, memo_format, memo_tag, open_handshake, open_outgoing, open_tagged, outgoing_tag,
    seal_handshake, seal_tagged, self_channel, NoteJson,
};
pub use notes::{commitment_from_hidden, hidden_owner, merkle_root, note_commitment, nullifier};
pub use path::PathStepJson;
pub use signing::{
    account_signer, pq_account_id, pq_address, sign_bind_key, sign_extrinsic, sign_rotate_key,
    verify_extrinsic,
};
pub use transfer::{
    prove_transfer, verify_transfer, InputNoteJson, OutputNoteJson, TransferStatementJson,
    TransferWitnessJson,
};
pub use unshield::{prove_unshield, verify_unshield, UnshieldStatementJson, UnshieldWitnessJson};
