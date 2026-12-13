//! Where each part of a handshake starts: `HS_KEM` the X-Wing ciphertext, after the
//! format byte; `HS_OUT_TAG` the outgoing tag; `HS_OUT_CT` the sender's recovery block;
//! `HS_NOTE_CT` the sealed note plaintext, which runs to the end.

use super::lengths::{KEM_CT_LEN, OUT_CT_LEN, TAG_LEN};

pub const HS_KEM: usize = 1;
pub const HS_OUT_TAG: usize = HS_KEM + KEM_CT_LEN;
pub const HS_OUT_CT: usize = HS_OUT_TAG + TAG_LEN;
pub const HS_NOTE_CT: usize = HS_OUT_CT + OUT_CT_LEN;
