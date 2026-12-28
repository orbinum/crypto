//! `WalletRoot`: every key is `SHAKE256(len(label) ‖ label ‖ root ‖ parts…)` under its
//! own label, rebuilt here from the labels; field keys are 8-byte words reduced mod p;
//! the view key is the call view key of the spending key and the nullifier key its
//! note nullifier key; the labels are distinct, so
//! no two keys of an account coincide; each index, counter, account and recipient
//! gives another key; and an account's address 0 is its main keys, while address
//! `i > 0` hashes `i` after the account into another owner, X-Wing and view key.
//!
//! `derivation_is_deterministic_and_separated`: one root and account always give the
//! same keys, another account or root other ones.
//!
//! `sub`: the derivation, rebuilt. `field`: 96 bytes as 12 elements, each word mod p.

use orbinum_keys::derive::{labels, WalletRoot};
use orbinum_keys::xwing::{SecretKey, ENCAPSULATION_SEED_BYTES};
use orbinum_primitives::{call, note, Digest, Hasher, F};
use p3_field::PrimeCharacteristicRing;
use shake::{ExtendableOutput, Shake256, Update, XofReader};

use crate::support::bundle;

const ROOT: [u8; 32] = [0x6b; 32];

fn sub(label: &[u8], parts: &[&[u8]], out: &mut [u8]) {
    let mut xof = Shake256::default();
    xof.update(&[label.len() as u8]);
    xof.update(label);
    xof.update(&ROOT);
    for p in parts {
        xof.update(p);
    }
    xof.finalize_xof().read(out);
}

fn field(label: &[u8], parts: &[&[u8]]) -> Digest {
    let mut buf = [0u8; 96];
    sub(label, parts, &mut buf);
    core::array::from_fn(|i| {
        let w = u64::from_le_bytes(buf[8 * i..8 * i + 8].try_into().unwrap());
        F::from_u32((w % 0x7f00_0001) as u32)
    })
}

#[test]
fn derivation_is_deterministic_and_separated() {
    let a = WalletRoot::from_bytes([1; 32]);
    let b = WalletRoot::from_bytes([2; 32]);
    assert_eq!(a.spending_key(0), a.spending_key(0));
    assert_ne!(a.spending_key(0), a.spending_key(1));
    assert_ne!(a.spending_key(0), b.spending_key(0));
    assert!(a.kem_key(0).public_key() == a.kem_key(0).public_key());
    assert!(a.kem_key(0).public_key() != a.kem_key(1).public_key());
}

#[test]
fn every_key_is_shake256_of_its_label_the_root_and_its_parts() {
    let root = WalletRoot::from_bytes(ROOT);
    let recipient = SecretKey::from_seed([0x99; 32]).public_key();
    for account in [0u32, 1, u32::MAX] {
        let a = account.to_le_bytes();
        assert_eq!(root.spending_key(account), field(labels::SPEND, &[&a]));
        for index in [0u64, 5, u64::MAX] {
            let i = index.to_le_bytes();
            assert_eq!(
                root.bound_blinding(account, index),
                field(labels::BOUND_OUTPUT, &[&a, &i])
            );
            let mut outgoing = [0u8; 32];
            sub(labels::OUTGOING, &[&a, &i], &mut outgoing);
            assert_eq!(*root.outgoing_secret(account, index), outgoing);
            let mut eseed = [0u8; ENCAPSULATION_SEED_BYTES];
            sub(
                labels::ENCAPSULATION,
                &[&a, &i, recipient.as_bytes()],
                &mut eseed,
            );
            assert_eq!(*root.encapsulation_seed(account, index, &recipient), eseed);
        }
        let mut kem = [0u8; 32];
        sub(labels::KEM, &[&a], &mut kem);
        assert!(root.kem_key(account).public_key() == SecretKey::from_seed(kem).public_key());
        let mut signing = [0u8; 32];
        sub(labels::ACCOUNT_SIGNING, &[&a], &mut signing);
        assert!(
            root.signing_key(account).public_key()
                == orbinum_keys::signing::SecretKey::from_seed(signing).public_key()
        );
        let mut channel = [0u8; 32];
        sub(labels::SELF_CHANNEL, &[&a], &mut channel);
        assert_eq!(*root.self_channel_seed(account), channel);
    }
}

#[test]
fn address_zero_is_the_main_address_and_every_other_hashes_its_index() {
    let root = WalletRoot::from_bytes(ROOT);
    for account in [0u32, 3] {
        let a = account.to_le_bytes();
        assert_eq!(root.spending_key_at(account, 0), root.spending_key(account));
        assert!(root.kem_key_at(account, 0).public_key() == root.kem_key(account).public_key());
        assert_eq!(root.view_key_at(account, 0), root.view_key(account));
        assert_eq!(
            root.nullifier_key_at(account, 0),
            root.nullifier_key(account)
        );
        for address in [1u32, 7, u32::MAX] {
            let i = address.to_le_bytes();
            assert_eq!(
                root.spending_key_at(account, address),
                field(labels::SPEND, &[&a, &i])
            );
            let mut seed = [0u8; 32];
            sub(labels::KEM, &[&a, &i], &mut seed);
            assert!(
                root.kem_key_at(account, address).public_key()
                    == SecretKey::from_seed(seed).public_key()
            );
            assert_eq!(
                root.view_key_at(account, address),
                call::view_key(&Hasher::new(), &root.spending_key_at(account, address))
            );
            assert_eq!(
                root.nullifier_key_at(account, address),
                note::nullifier_key(&Hasher::new(), &root.spending_key_at(account, address))
            );
        }
    }
}

#[test]
fn every_address_of_an_account_has_its_own_owner_and_kem_key() {
    let root = WalletRoot::from_bytes(ROOT);
    let keys: Vec<_> = (0u32..4)
        .map(|i| {
            (
                root.spending_key_at(0, i),
                root.kem_key_at(0, i).public_key(),
            )
        })
        .collect();
    for i in 0..keys.len() {
        for j in i + 1..keys.len() {
            assert_ne!(keys[i].0, keys[j].0);
            assert!(keys[i].1 != keys[j].1);
        }
    }
    assert_ne!(root.spending_key_at(0, 1), root.spending_key(1));
}

#[test]
fn the_view_key_is_the_call_view_key_of_the_spending_key() {
    let root = WalletRoot::from_bytes(ROOT);
    let h = Hasher::new();
    for account in 0..3 {
        assert_eq!(
            root.view_key(account),
            call::view_key(&h, &root.spending_key(account))
        );
        assert_ne!(root.view_key(account), root.spending_key(account));
    }
}

#[test]
fn the_nullifier_key_is_the_note_nullifier_key_of_the_spending_key() {
    let root = WalletRoot::from_bytes(ROOT);
    let h = Hasher::new();
    for account in 0..3 {
        let nk = root.nullifier_key(account);
        assert_eq!(nk, note::nullifier_key(&h, &root.spending_key(account)));
        assert_ne!(nk, root.spending_key(account));
        assert_ne!(nk, root.view_key(account));
    }
}

#[test]
fn the_labels_are_distinct_and_versioned() {
    let all = [
        labels::SPEND,
        labels::KEM,
        labels::ENCAPSULATION,
        labels::SELF_CHANNEL,
        labels::OUTGOING,
        labels::BOUND_OUTPUT,
        labels::ACCOUNT_SIGNING,
    ];
    for (i, a) in all.iter().enumerate() {
        assert!(a.starts_with(b"orbinum/v1/"));
        assert!(a.len() < 256);
        for b in &all[i + 1..] {
            assert_ne!(a, b);
        }
    }
}

#[test]
fn the_keys_of_one_account_are_apart() {
    let root = WalletRoot::from_bytes(ROOT);
    let spend = root.spending_key(0);
    assert_ne!(spend, root.bound_blinding(0, 0));
    assert_ne!(spend, root.view_key(0));
    assert_ne!(spend, root.nullifier_key(0));
    let channel = root.self_channel_seed(0);
    let outgoing = root.outgoing_secret(0, 0);
    let recipient = bundle(&root, 0).kem;
    let eseed = root.encapsulation_seed(0, 0, &recipient);
    assert_ne!(channel, outgoing);
    assert_ne!(channel[..], eseed[..32]);
    assert_ne!(outgoing[..], eseed[..32]);
}

#[test]
fn each_index_counter_account_and_recipient_gives_another_key() {
    let root = WalletRoot::from_bytes(ROOT);
    let bob = SecretKey::from_seed([0x0b; 32]).public_key();
    let carol = SecretKey::from_seed([0x0c; 32]).public_key();
    let eseed = root.encapsulation_seed(0, 0, &bob);
    assert_ne!(eseed, root.encapsulation_seed(0, 1, &bob));
    assert_ne!(eseed, root.encapsulation_seed(1, 0, &bob));
    assert_ne!(eseed, root.encapsulation_seed(0, 0, &carol));
    assert_ne!(root.outgoing_secret(0, 0), root.outgoing_secret(0, 1));
    assert_ne!(root.outgoing_secret(0, 0), root.outgoing_secret(1, 0));
    assert_ne!(root.self_channel_seed(0), root.self_channel_seed(1));
    assert_ne!(root.bound_blinding(0, 0), root.bound_blinding(0, 1));
    assert_ne!(root.bound_blinding(0, 0), root.bound_blinding(1, 0));
}
