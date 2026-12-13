//! `outgoing_key`: `kdf(OUTGOING_KEY, outgoing_secret ‖ kem_ct)`, the key of a
//! handshake's recovery block, which seals `ss ‖ owner_dest`. The X-Wing ciphertext
//! binds the recipient (its encapsulation seed does), so a handshake index the
//! sender repeats for another recipient never reuses this key.

use crate::kdf::{kdf, labels};
use crate::layout::KEM_CT_LEN;

pub(super) fn outgoing_key(outgoing_secret: &[u8; 32], kem_ct: &[u8; KEM_CT_LEN]) -> [u8; 32] {
    kdf(labels::OUTGOING_KEY, &[outgoing_secret, kem_ct])
}
