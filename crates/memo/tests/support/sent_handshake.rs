//! `sent_handshake`: the handshake Alice (root 1) sends Bob (root 2, account 0) from her
//! account 0's handshake index 7, with a note of `value`: the memo, the channel it opens
//! and Alice's outgoing secret. The note is sealed under `CM`.

use orbinum_memo::layout::HANDSHAKE_LEN;
use orbinum_memo::{account, handshake, ChainKey};

use super::bundle::bundle;
use super::cm::CM;
use super::note_of::note_of;
use super::owner_bytes::owner_bytes;
use super::root::root;

pub fn sent_handshake(value: u128) -> ([u8; HANDSHAKE_LEN], ChainKey, [u8; 32]) {
    let (alice, bob) = (root(1), root(2));
    let b = bundle(&bob, 0);
    let out = account::outgoing_secret(&alice, 0, 7);
    let (memo, channel) = handshake::seal(
        &b.kem,
        &owner_bytes(&bob, 0),
        &alice.encapsulation_seed(0, 7, &b.kem),
        &out,
        &CM,
        &note_of(value),
    );
    (memo, channel, out)
}
