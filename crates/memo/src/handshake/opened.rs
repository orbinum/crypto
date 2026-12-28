//! `Opened`: what the recipient opens of a handshake: the channel it starts and the
//! note of its message 0. The channel is wiped on drop; the note is a `Copy` value and
//! is not.

use crate::channel::ChainKey;
use crate::plaintext::NotePlaintext;

pub struct Opened {
    pub channel: ChainKey,
    pub note: NotePlaintext,
}
