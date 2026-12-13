//! From a root to a verified payment: the account's bundle, its `orbpq1` address (65
//! characters, either case), the address's text decoded back, the bundle's bytes
//! parsed back, checked against the address, and a channel opened to its key.
//!
//! `address_is_short_and_round_trips`: the address and the bundle survive their
//! encodings. `a_sender_verifies_the_bundle_and_reaches_the_recipient`: what a sender
//! holds (the text of an address and the bytes of a bundle) is enough to check the key
//! and open a channel only the recipient's root can read.

use orbinum_keys::address::{Address, Bundle};
use orbinum_keys::derive::WalletRoot;

use crate::support::bundle;

#[test]
fn address_is_short_and_round_trips() {
    let b = bundle(&WalletRoot::from_bytes([5; 32]), 0);
    let addr = b.address();
    let s = addr.encode();
    assert!(s.starts_with("orbpq1"));
    assert_eq!(s.len(), 65, "{s}");
    assert_eq!(Address::decode(&s), Ok(addr));
    assert_eq!(Address::decode(&s.to_uppercase()), Ok(addr));
    assert!(addr.matches(&b));
    assert_eq!(Bundle::from_bytes(&b.to_bytes()).map(|x| x == b), Ok(true));
}

#[test]
fn a_sender_verifies_the_bundle_and_reaches_the_recipient() {
    let recipient = WalletRoot::from_bytes([0x21; 32]);
    let sender = WalletRoot::from_bytes([0x22; 32]);
    for account in 0..3 {
        let published = bundle(&recipient, account);
        let text = published.address().encode();
        let wire = published.to_bytes();

        let address = Address::decode(&text).unwrap();
        let received = Bundle::from_bytes(&wire).unwrap();
        assert!(address.matches(&received));
        assert!(received == published);

        let eseed = sender.encapsulation_seed(0, account as u64, &received.kem);
        let (ct, ss) = received.kem.encapsulate(&eseed);
        assert_eq!(recipient.kem_key(account).decapsulate(&ct), ss);
        assert_ne!(recipient.kem_key(account + 1).decapsulate(&ct), ss);

        let mut tampered = wire;
        tampered[wire.len() - 1] ^= 1;
        let swapped = Bundle::from_bytes(&tampered).unwrap();
        assert!(!address.matches(&swapped));
    }
}
