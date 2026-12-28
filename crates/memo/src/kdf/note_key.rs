//! `note_key`: `kdf(NOTE_KEY, key ‖ cm)`, the key that seals a note: a channel
//! message's key, or a handshake's recovery key, bound to the commitment of the note it
//! seals, which the sealers compute themselves (`NotePlaintext::commitment`). A note's
//! plaintext (value, asset, blinding) is fixed by its commitment, so a message index or
//! an encapsulation seed that a wallet repeats (two devices restored from one mnemonic,
//! a restore with a payment in flight) never seals two different plaintexts under one
//! key and the zero nonce: a commitment the chain holds twice seals to the same bytes.
//! One key still seals only one kind of memo: tagged memos never use message 0, the
//! handshake's, whose additional data differs.

use orbinum_primitives::DIGEST_BYTES;

use super::labels;
use super::shake::kdf;

pub fn note_key(key: &[u8; 32], cm: &[u8; DIGEST_BYTES]) -> [u8; 32] {
    kdf(labels::NOTE_KEY, &[key, cm])
}
