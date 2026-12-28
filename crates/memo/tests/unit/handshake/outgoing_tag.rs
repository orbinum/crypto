//! `outgoing_tag` is `kdf(OUTGOING_TAG, secret)`, one per secret, and the tag a
//! handshake carries at `HS_OUT_TAG`.

use orbinum_memo::handshake;
use orbinum_memo::kdf::{kdf, labels};
use orbinum_memo::layout::{HS_OUT_CT, HS_OUT_TAG};

use crate::support::sent_handshake;

#[test]
fn it_is_the_outgoing_tag_label_over_the_secret() {
    let secret = [6u8; 32];
    assert_eq!(
        handshake::outgoing_tag(&secret),
        kdf::<16>(labels::OUTGOING_TAG, &[&secret])
    );
    assert_ne!(
        handshake::outgoing_tag(&secret),
        handshake::outgoing_tag(&[7u8; 32])
    );
}

#[test]
fn a_handshake_carries_its_senders_tag() {
    let (memo, _, out, _) = sent_handshake(1);
    assert_eq!(memo[HS_OUT_TAG..HS_OUT_CT], handshake::outgoing_tag(&out));
}
