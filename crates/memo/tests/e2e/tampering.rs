//! A handshake with any byte of any region changed is refused: by the recipient
//! everywhere but the sender's recovery block, which it never reads, and by the sender
//! everywhere.

use orbinum_memo::layout::*;
use orbinum_memo::{account, handshake};

use crate::support::{bundle, cm, hasher, note_of, root};

#[test]
fn a_handshake_with_any_byte_changed_is_refused() {
    let (alice, bob) = (root(1), root(2));
    let b = bundle(&bob, 0);
    let leaf = cm(&b.owner, &note_of(1));
    let (memo, _) = handshake::seal(hasher(), &alice, 0, 0, &b, &note_of(1)).unwrap();
    let out = account::outgoing_secret(&alice, 0, 0);
    let sk = bob.kem_key(0);
    for i in (0..HANDSHAKE_LEN).step_by(7).chain([
        0,
        HS_OUT_TAG,
        HS_OUT_CT,
        HS_NOTE_CT,
        HANDSHAKE_LEN - 1,
    ]) {
        let mut bad = memo;
        bad[i] ^= 0x40;
        if !(HS_OUT_CT..HS_NOTE_CT).contains(&i) {
            assert!(
                handshake::open(&sk, &leaf, &bad).is_none(),
                "recipient, byte {i}"
            );
        }
        assert!(
            handshake::open_outgoing(&out, &leaf, &bad).is_none(),
            "sender, byte {i}"
        );
    }
    assert!(handshake::open(&sk, &leaf, &memo).is_some());
    assert!(handshake::open(&sk, &leaf, &memo[..HANDSHAKE_LEN - 1]).is_none());
}
