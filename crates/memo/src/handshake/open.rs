//! `open`: the recipient's side: decapsulates, opens the channel and message 0, whose
//! additional data is the header. `None` when the memo is not addressed to `sk`
//! (implicit rejection gives a secret the MAC refuses).

use orbinum_keys::xwing::SecretKey;

use super::opened::Opened;
use crate::aead;
use crate::channel::ChainKey;
use crate::layout::{format_of, Format, HS_KEM, HS_NOTE_CT, HS_OUT_CT, HS_OUT_TAG, KEM_CT_LEN};
use crate::plaintext::NotePlaintext;

pub fn open(sk: &SecretKey, memo: &[u8]) -> Option<Opened> {
    if format_of(memo)? != Format::Handshake {
        return None;
    }
    let kem_ct: &[u8; KEM_CT_LEN] = memo[HS_KEM..HS_OUT_TAG].try_into().ok()?;
    let channel = ChainKey::open(&sk.decapsulate(kem_ct));
    let message = channel.message(0);
    let plain = aead::open(&message.key, &memo[..HS_OUT_CT], &memo[HS_NOTE_CT..])?;
    Some(Opened {
        channel,
        note: NotePlaintext::decode(&plain)?,
    })
}
