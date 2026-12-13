//! `ChainKey`: `ck_0`, the start of a hash-ratchet chain. `ChainKey::open(ss)` starts
//! one from a handshake's shared secret; `from_seed` from the account's own seed.
//! `message(n)` walks the chain to message `n` and returns its key and tag. A wallet
//! keeps `ck_0` (it rebuilds everything from the mnemonic anyway) and asks for the
//! window of messages it scans for: `messages(from, count)`, messages
//! `from .. from + count`, walks the chain once for the whole window, where calling
//! `message` for each index would walk it from the start every time.
//!
//! `message_of`: the key and tag of the message whose chain key is `ck`.

use alloc::vec::Vec;

use zeroize::{Zeroize, ZeroizeOnDrop};

use super::message::Message;
use crate::kdf::{kdf, labels};

#[derive(Clone, PartialEq, Eq, Zeroize, ZeroizeOnDrop)]
pub struct ChainKey(pub [u8; 32]);

impl ChainKey {
    pub fn open(shared_secret: &[u8; 32]) -> Self {
        Self(kdf(labels::CHANNEL, &[shared_secret]))
    }

    pub fn from_seed(seed: &[u8; 32]) -> Self {
        Self(kdf(labels::CHANNEL, &[seed]))
    }

    pub fn message(&self, n: u32) -> Message {
        let mut ck = self.0;
        for _ in 0..n {
            ck = kdf(labels::CHAIN, &[&ck]);
        }
        let message = message_of(&ck);
        ck.zeroize();
        message
    }

    pub fn messages(&self, from: u32, count: u32) -> Vec<Message> {
        let mut ck = self.0;
        for _ in 0..from {
            ck = kdf(labels::CHAIN, &[&ck]);
        }
        let mut out = Vec::with_capacity(count as usize);
        for i in 0..count {
            out.push(message_of(&ck));
            if i + 1 < count {
                ck = kdf(labels::CHAIN, &[&ck]);
            }
        }
        ck.zeroize();
        out
    }
}

fn message_of(ck: &[u8; 32]) -> Message {
    Message {
        key: kdf(labels::MESSAGE_KEY, &[ck]),
        tag: kdf(labels::MESSAGE_TAG, &[ck]),
    }
}
