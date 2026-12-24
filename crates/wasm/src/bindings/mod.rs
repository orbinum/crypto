//! The `#[wasm_bindgen]` exports, in camelCase. Each calls `api` and turns its
//! error into a JS `Error` (`js`).
//!
//! ```text
//! js             an `api` result with its error as a JS `Error`
//! prove_result   ProveResult: what a `prove*` call returns: the statement JSON and the proof
//! air_ids        airIds
//! keys/          spendingKey, accountAddress, owner, boundOutput, viewKey
//! signing/       accountSigner, pqAddress, pqAccountId, signExtrinsic, signBindKey,
//!                verifyExtrinsic
//! call/          callDigest, callAccount
//! memo/          memoFormat, memoTag, selfChannel, channelTags, seal/open of tagged
//!                memos and handshakes, outgoingTag, openOutgoing
//! notes/         hiddenOwner, noteCommitment, commitmentFromHidden, nullifier, merkleRoot
//! unshield/      proveUnshield, verifyUnshield
//! transfer/      proveTransfer, verifyTransfer
//! ```

mod air_ids;
mod call;
mod js;
mod keys;
mod memo;
mod notes;
mod prove_result;
mod signing;
mod transfer;
mod unshield;

pub use air_ids::air_ids;
pub use call::{call_account, call_digest};
pub use keys::{account_address, bound_output, nullifier_key, owner, spending_key, view_key};
pub use memo::{
    channel_tags, memo_format, memo_tag, open_handshake, open_outgoing, open_tagged, outgoing_tag,
    seal_handshake, seal_tagged, self_channel,
};
pub use notes::{commitment_from_hidden, hidden_owner, merkle_root, note_commitment, nullifier};
pub use prove_result::ProveResult;
pub use signing::{
    account_signer, pq_account_id, pq_address, sign_bind_key, sign_extrinsic, sign_rotate_key,
    verify_extrinsic,
};
pub use transfer::{prove_transfer, verify_transfer};
pub use unshield::{prove_unshield, verify_unshield};
