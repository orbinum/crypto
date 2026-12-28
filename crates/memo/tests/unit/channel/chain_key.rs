//! `ChainKey`: `ck_0 = kdf(CHANNEL, ss or seed)`, `ck_{n+1} = kdf(CHAIN, ck_n)`, message
//! `n`'s key `kdf(MESSAGE_KEY, ck_n)` and tag `kdf(MESSAGE_TAG, ck_n)[..16]`, rebuilt
//! here from `kdf`; every message has its own key and tag, and a window of messages is
//! each message. Every message carries its index.

use orbinum_memo::kdf::{kdf, labels};
use orbinum_memo::{account, ChainKey};

use crate::support::root;

#[test]
fn a_chain_starts_from_its_secret_under_the_channel_label() {
    let secret = [0x42u8; 32];
    assert_eq!(
        ChainKey::open(&secret).0,
        kdf::<32>(labels::CHANNEL, &[&secret])
    );
    assert_eq!(ChainKey::from_seed(&secret).0, ChainKey::open(&secret).0);
    assert_ne!(ChainKey::open(&[0x43u8; 32]).0, ChainKey::open(&secret).0);
}

#[test]
fn each_step_hashes_the_chain_key() {
    let channel = ChainKey::open(&[1u8; 32]);
    let mut ck = channel.0;
    for n in 0..5 {
        let message = channel.message(n);
        assert_eq!(message.index, n);
        assert_eq!(message.key, kdf::<32>(labels::MESSAGE_KEY, &[&ck]));
        assert_eq!(message.tag, kdf::<16>(labels::MESSAGE_TAG, &[&ck]));
        assert_ne!(message.key[..16], message.tag);
        ck = kdf(labels::CHAIN, &[&ck]);
    }
}

#[test]
fn an_empty_window_is_empty() {
    let channel = ChainKey::open(&[1u8; 32]);
    assert!(channel.messages(0, 0).is_empty());
    assert!(channel.messages(9, 0).is_empty());
}

#[test]
fn the_ratchet_gives_every_message_its_own_key_and_tag() {
    let channel = account::self_channel(&root(1), 0);
    let messages: Vec<_> = (0..64).map(|n| channel.message(n)).collect();
    for (i, a) in messages.iter().enumerate() {
        for b in &messages[i + 1..] {
            assert_ne!(a.tag, b.tag);
            assert_ne!(a.key, b.key);
        }
    }
    assert_eq!(account::self_channel(&root(1), 0).0, channel.0);
    assert_ne!(account::self_channel(&root(1), 1).0, channel.0);
}

#[test]
fn a_window_of_messages_is_each_message() {
    let channel = account::self_channel(&root(1), 0);
    for (from, count) in [(0, 0), (0, 1), (0, 40), (17, 23), (63, 1)] {
        let window = channel.messages(from, count);
        assert_eq!(window.len(), count as usize);
        for (i, m) in window.iter().enumerate() {
            let expected = channel.message(from + i as u32);
            assert!(
                m.index == expected.index && m.key == expected.key && m.tag == expected.tag,
                "message {}",
                from + i as u32
            );
        }
    }
}
