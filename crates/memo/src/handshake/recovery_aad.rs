//! `recovery_aad`: what a handshake's recovery block binds, every byte of the memo but
//! the block itself: `0x12 ‖ ct_xwing ‖ out_tag ‖ note_ct`. Binding the sealed note
//! means the recipient, who knows message 0's key, cannot swap in a note the sender
//! never sealed.

use crate::layout::{HANDSHAKE_LEN, HS_NOTE_CT, HS_OUT_CT, RECOVERY_AAD_LEN};

pub(super) fn recovery_aad(memo: &[u8; HANDSHAKE_LEN]) -> [u8; RECOVERY_AAD_LEN] {
    let mut aad = [0u8; RECOVERY_AAD_LEN];
    aad[..HS_OUT_CT].copy_from_slice(&memo[..HS_OUT_CT]);
    aad[HS_OUT_CT..].copy_from_slice(&memo[HS_NOTE_CT..]);
    aad
}
