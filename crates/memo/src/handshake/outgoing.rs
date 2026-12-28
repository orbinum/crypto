//! `Outgoing`: what the sender recovers of a handshake it sent: the channel and the
//! recipient's owner. The channel is wiped on drop; the owner is public to the sender
//! and is not.

use orbinum_primitives::DIGEST_BYTES;

use crate::channel::ChainKey;

pub struct Outgoing {
    pub channel: ChainKey,
    pub owner: [u8; DIGEST_BYTES],
}
