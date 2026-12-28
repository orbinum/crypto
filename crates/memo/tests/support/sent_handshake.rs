//! `sent_handshake`: the handshake Alice (root 1) sends Bob (root 2, account 0) from
//! her account 0's handshake index 7, with a note of `value`: the memo, the channel it
//! opens, Alice's outgoing secret of that index and the note's commitment to Bob's
//! owner, the one the memo is bound to.

use orbinum_memo::layout::HANDSHAKE_LEN;
use orbinum_memo::{account, handshake, ChainKey};
use orbinum_primitives::DIGEST_BYTES;
use zeroize::Zeroizing;

use super::bundle::bundle;
use super::cm::cm;
use super::hasher::hasher;
use super::note_of::note_of;
use super::root::root;

pub fn sent_handshake(
    value: u128,
) -> (
    [u8; HANDSHAKE_LEN],
    ChainKey,
    Zeroizing<[u8; 32]>,
    [u8; DIGEST_BYTES],
) {
    let alice = root(1);
    let b = bundle(&root(2), 0);
    let (memo, channel) =
        handshake::seal(hasher(), &alice, 0, 7, &b, &note_of(value)).expect("a valid note");
    (
        memo,
        channel,
        account::outgoing_secret(&alice, 0, 7),
        cm(&b.owner, &note_of(value)),
    )
}
