//! `memo_case`: the memos `vectors/memo.json` pins and the keys that open them. Alice
//! (root 1) seals message 2 of her self channel and a handshake to Bob (root 2); Bob opens
//! the handshake with his X-Wing key, Alice opens her copy with the outgoing secret.

use std::sync::OnceLock;

use orbinum_keys::derive::WalletRoot;
use orbinum_memo::{account, handshake, Message, NotePlaintext};
use orbinum_primitives::DIGEST_BYTES;

use super::vectors::{hex_of, vector};

pub struct MemoCase {
    pub tagged: Vec<u8>,
    pub tagged_cm: [u8; DIGEST_BYTES],
    pub tagged_message: Message,
    pub handshake: Vec<u8>,
    pub handshake_cm: [u8; DIGEST_BYTES],
    pub handshake_note: NotePlaintext,
    pub bob: WalletRoot,
    pub outgoing_secret: [u8; 32],
}

pub fn memo_case() -> &'static MemoCase {
    static CASE: OnceLock<MemoCase> = OnceLock::new();
    CASE.get_or_init(|| {
        let v = vector("memo");
        let alice = WalletRoot::from_bytes([1; 32]);
        let bob = WalletRoot::from_bytes([2; 32]);
        let handshake = hex_of(&v["handshake"]);
        let handshake_cm: [u8; DIGEST_BYTES] =
            hex_of(&v["handshake_cm"]).try_into().expect("48 bytes");
        let handshake_note = handshake::open(&bob.kem_key(0), &handshake_cm, &handshake)
            .expect("the pinned handshake opens")
            .note;
        MemoCase {
            tagged: hex_of(&v["self_memo_n2"]),
            tagged_cm: hex_of(&v["self_cm"]).try_into().expect("48 bytes"),
            tagged_message: account::self_channel(&alice, 0).message(2),
            handshake,
            handshake_cm,
            handshake_note,
            bob,
            outgoing_secret: *account::outgoing_secret(&alice, 0, 0),
        }
    })
}
