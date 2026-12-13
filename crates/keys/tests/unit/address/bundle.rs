//! `Bundle`: its bytes are version ‖ owner ‖ X-Wing key and parse back to it; its
//! address is `SHA3-256(len(label) ‖ label ‖ bundle)`, one per account; and every
//! malformed bundle is refused with its reason.
//!
//! `rejects_bad_bundles`: the X-Wing key starts after the version and the 48-byte
//! owner.

use orbinum_keys::address::{AddressError, Bundle, BUNDLE_BYTES, VERSION};
use orbinum_keys::derive::WalletRoot;
use orbinum_keys::xwing::PUBLIC_KEY_BYTES;
use orbinum_primitives::{digest_to_bytes, DIGEST_BYTES};
use sha3::{Digest, Sha3_256};

use crate::support::bundle;

#[test]
fn rejects_bad_bundles() {
    let b = bundle(&WalletRoot::from_bytes([9; 32]), 0).to_bytes();
    assert_eq!(
        Bundle::from_bytes(&b[..BUNDLE_BYTES - 1]).err(),
        Some(AddressError::WrongLength)
    );
    let mut v = b;
    v[0] = 2;
    assert_eq!(
        Bundle::from_bytes(&v).err(),
        Some(AddressError::UnknownVersion)
    );
    let mut o = b;
    o[1..5].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(
        Bundle::from_bytes(&o).err(),
        Some(AddressError::NonCanonicalOwner)
    );
    let kem = 1 + orbinum_primitives::DIGEST_BYTES;
    let mut k = b;
    k[kem] = 0xff;
    k[kem + 1] |= 0x0f;
    assert_eq!(
        Bundle::from_bytes(&k).err(),
        Some(AddressError::InvalidKemKey)
    );
}

#[test]
fn bytes_are_the_version_the_owner_then_the_key() {
    assert_eq!(BUNDLE_BYTES, 1265);
    assert_eq!(BUNDLE_BYTES, 1 + DIGEST_BYTES + PUBLIC_KEY_BYTES);
    let b = bundle(&WalletRoot::from_bytes([0x31; 32]), 2);
    let bytes = b.to_bytes();
    assert_eq!(bytes[0], VERSION);
    assert_eq!(bytes[1..1 + DIGEST_BYTES], digest_to_bytes(&b.owner));
    assert_eq!(&bytes[1 + DIGEST_BYTES..], b.kem.as_bytes());
}

#[test]
fn bytes_parse_back_to_the_bundle() {
    let root = WalletRoot::from_bytes([0x32; 32]);
    for account in 0..4 {
        let b = bundle(&root, account);
        assert!(Bundle::from_bytes(&b.to_bytes()).unwrap() == b);
    }
}

#[test]
fn any_other_length_is_refused() {
    let b = bundle(&WalletRoot::from_bytes([0x33; 32]), 0).to_bytes();
    let mut longer = b.to_vec();
    longer.push(0);
    for input in [&longer[..], &[][..], &b[..1]] {
        assert_eq!(
            Bundle::from_bytes(input).err(),
            Some(AddressError::WrongLength)
        );
    }
}

#[test]
fn the_address_is_sha3_of_the_labelled_bundle() {
    let label = b"orbinum/v1/address";
    let b = bundle(&WalletRoot::from_bytes([0x34; 32]), 0);
    let mut input = vec![label.len() as u8];
    input.extend_from_slice(label);
    input.extend_from_slice(&b.to_bytes());
    assert_eq!(b.address().0[..], Sha3_256::digest(&input)[..]);
}

#[test]
fn each_account_has_its_own_address() {
    let root = WalletRoot::from_bytes([0x35; 32]);
    let a = bundle(&root, 0).address();
    assert_eq!(a, bundle(&root, 0).address());
    assert_ne!(a, bundle(&root, 1).address());
    assert_ne!(a, bundle(&WalletRoot::from_bytes([0x36; 32]), 0).address());
}
