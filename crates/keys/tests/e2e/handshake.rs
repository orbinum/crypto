//! A handshake between two wallets: the sender derives its encapsulation's randomness
//! from its root, the recipient decapsulates with the key its root derives, and
//! another counter or recipient never repeats that randomness.

use orbinum_keys::derive::WalletRoot;

use crate::support::bundle;

#[test]
fn a_handshake_round_trips_between_two_wallets() {
    let alice = WalletRoot::from_bytes([3; 32]);
    let bob = WalletRoot::from_bytes([4; 32]);
    let bob_bundle = bundle(&bob, 0);
    let eseed = alice.encapsulation_seed(0, 0, &bob_bundle.kem);
    let (ct, ss) = bob_bundle.kem.encapsulate(&eseed);
    assert_eq!(bob.kem_key(0).decapsulate(&ct), ss);
    assert_ne!(eseed, alice.encapsulation_seed(0, 1, &bob_bundle.kem));
    assert_ne!(
        eseed,
        alice.encapsulation_seed(0, 0, &bundle(&alice, 0).kem)
    );
}
