//! Orbinum post-quantum memos.
//!
//! ```text
//! layout      format bytes, sizes and offsets: all the chain reads
//! kdf         the SHAKE256 key derivation every key and tag comes from
//! plaintext   the 68 bytes a note needs, and its commitment to an owner
//! aead        ChaCha20-Poly1305 with a key used once
//! channel     a hash-ratchet chain: message n's index, key and tag
//! tagged      the 101-byte memo of an open channel
//! handshake   the 1317-byte memo that opens one, with the sender's recovery block
//! account     the channels and outgoing secrets of an account, from its root
//! ```
//!
//! ```text
//! TAGGED     0x11 ‖ tag(16) ‖ AEAD(note_key(mk_n, cm), plaintext)
//! HANDSHAKE  0x12 ‖ ct_xwing(1120) ‖ out_tag(16) ‖ AEAD(k_out, ss ‖ owner) ‖ AEAD(note_key(mk_0, cm), plaintext)
//! ```
//!
//! A handshake is message 0 of the channel it opens, so tagged memos start at message
//! `FIRST_TAGGED` (1) on every channel: `tagged::seal` and `tagged::open` refuse a
//! `Message` whose index is below it. Its recovery key `k_out` derives from the
//! sender's outgoing secret and the X-Wing ciphertext, and binds the sealed note.
//! `handshake::seal` derives the encapsulation seed and the outgoing secret from one
//! handshake index of the wallet root, so the two always belong together.
//!
//! Every key that seals a note is bound to its commitment `cm` (`kdf::note_key`), and
//! `cm` fixes the note's value, asset, owner and blinding, which is all the plaintext
//! carries. The sealers compute `cm` themselves from the note and its owner
//! (`NotePlaintext::commitment`), so a message index or encapsulation seed a wallet
//! repeats seals two different notes under two keys, and one note twice to the same
//! bytes, never two plaintexts under one key and the zero nonce. The chain may repeat a
//! commitment at another leaf. Whoever opens a memo has the commitment of the leaf it
//! came with, and recomputes the opened note's commitment under the owner it expects
//! before trusting it.
//!
//! Every function that opens a memo returns `None` for one that is not the caller's:
//! a wallet tries memos it cannot tell apart from noise, so failing is the common
//! case, never an error.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod account;
pub mod aead;
pub mod channel;
pub mod handshake;
pub mod kdf;
pub mod layout;
pub mod plaintext;
pub mod tagged;

pub use channel::{ChainKey, Message, FIRST_TAGGED};
pub use plaintext::NotePlaintext;
