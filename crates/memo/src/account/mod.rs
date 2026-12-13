//! An account's memo keys, all from the wallet root.
//!
//! ```text
//! self_channel      the account's own channel, for shields and change
//! outgoing_secret   the outgoing secret of the account's index-th handshake
//! ```

mod outgoing_secret;
mod self_channel;

pub use outgoing_secret::outgoing_secret;
pub use self_channel::self_channel;
