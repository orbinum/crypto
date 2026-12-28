//! `outgoing_key`: `note_key(kdf(OUTGOING_KEY, outgoing_secret ‖ kem_ct), cm)`, the key
//! of a handshake's recovery block, which seals `ss ‖ owner_dest`. The X-Wing ciphertext
//! binds the recipient (its encapsulation seed does), so a handshake index the sender
//! repeats for another recipient never reuses this key; the commitment binds the note,
//! so one repeated for the same recipient with another note does not either. The inner
//! key is wiped when it returns.

use orbinum_primitives::DIGEST_BYTES;
use zeroize::Zeroizing;

use crate::kdf::{kdf, labels, note_key};
use crate::layout::KEM_CT_LEN;

pub(super) fn outgoing_key(
    outgoing_secret: &[u8; 32],
    kem_ct: &[u8; KEM_CT_LEN],
    cm: &[u8; DIGEST_BYTES],
) -> [u8; 32] {
    let inner = Zeroizing::new(kdf(labels::OUTGOING_KEY, &[outgoing_secret, kem_ct]));
    note_key(&inner, cm)
}
