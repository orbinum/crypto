//! `Outgoing`: what the sender recovers of a handshake it sent: the channel and the
//! recipient's owner.

use orbinum_primitives::DIGEST_BYTES;

use crate::channel::ChainKey;

pub struct Outgoing {
    pub channel: ChainKey,
    pub owner: [u8; DIGEST_BYTES],
}
