//! `open_outgoing`: the sender's side, from the outgoing secret of the handshake
//! index it tries and `cm`, the commitment of the leaf the memo came with: the shared
//! secret and the recipient's owner. `None` when the memo's outgoing tag is not this
//! secret's or its recovery block does not open, which it does not under another
//! commitment, nor when any other byte of the memo, the sealed note included, changed.
//! The tag is compared in constant time; the key, the plaintext and `ss` are wiped.

use orbinum_primitives::DIGEST_BYTES;
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

use super::outgoing::Outgoing;
use super::outgoing_key::outgoing_key;
use super::outgoing_tag::outgoing_tag;
use super::recovery_aad::recovery_aad;
use crate::aead;
use crate::channel::ChainKey;
use crate::layout::{
    format_of, Format, HANDSHAKE_LEN, HS_KEM, HS_NOTE_CT, HS_OUT_CT, HS_OUT_TAG, KEM_CT_LEN,
    OUT_PLAINTEXT_LEN,
};

pub fn open_outgoing(
    outgoing_secret: &[u8; 32],
    cm: &[u8; DIGEST_BYTES],
    memo: &[u8],
) -> Option<Outgoing> {
    if format_of(memo)? != Format::Handshake
        || !bool::from(memo[HS_OUT_TAG..HS_OUT_CT].ct_eq(outgoing_tag(outgoing_secret).as_slice()))
    {
        return None;
    }
    let memo: &[u8; HANDSHAKE_LEN] = memo.try_into().ok()?;
    let kem_ct: &[u8; KEM_CT_LEN] = memo[HS_KEM..HS_OUT_TAG].try_into().ok()?;
    let plain: Zeroizing<[u8; OUT_PLAINTEXT_LEN]> = Zeroizing::new(aead::open(
        &Zeroizing::new(outgoing_key(outgoing_secret, kem_ct, cm)),
        &recovery_aad(memo),
        &memo[HS_OUT_CT..HS_NOTE_CT],
    )?);
    let ss: Zeroizing<[u8; 32]> = Zeroizing::new(plain[..32].try_into().ok()?);
    Some(Outgoing {
        channel: ChainKey::open(&ss),
        owner: plain[32..].try_into().ok()?,
    })
}
