//! Unit tests of `handshake`, on the handshake Alice (root 1) sends Bob (root 2) from
//! her index 7 (`support::sent_handshake`).
//!
//! ```text
//! outgoing_tag     the tag is kdf(OUTGOING_TAG, secret), and it is the memo's
//! outgoing_key     the recovery block opens under kdf(OUTGOING_KEY, secret ‖ kem_ct)
//! recovery_aad     the recovery block binds the header and the sealed note
//! seal             every part where the layout puts it, deterministic, bound to the
//!                  note's commitment to the bundle's owner; a repeated index reuses no key
//! open             the recipient opens it, no other key does
//! open_outgoing    the sender recovers it from its secret, no other secret does
//! open_sent_note   the sender's note, from the channel it recovered
//! ```

mod open;
mod open_outgoing;
mod open_sent_note;
mod outgoing_key;
mod outgoing_tag;
mod recovery_aad;
mod seal;
