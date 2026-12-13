//! `Address`: `matches` holds only for the bundle it was hashed from, so a bundle with
//! another owner, another key, or a tampered byte is refused; `encode` is
//! `bech32m("orbpq", version ‖ hash)`, 65 lowercase characters, and `decode` takes it
//! back in either case; a typo, another prefix, bech32 instead of bech32m, mixed case,
//! another length or another version is refused with its reason, and so is a string
//! with a valid checksum that is not the address's one text (padding bits set, or a
//! padding character more).
//!
//! `a_swapped_bundle_does_not_match_the_address`: a bundle that keeps the owner but
//! swaps the KEM key no longer matches the address.

use bech32::primitives::iter::{ByteIterExt, Fe32IterExt};
use bech32::{Bech32m, Fe32, Hrp};
use orbinum_keys::address::{Address, AddressError, Bundle, HRP, VERSION};
use orbinum_keys::derive::WalletRoot;

use crate::support::bundle;

#[test]
fn a_swapped_bundle_does_not_match_the_address() {
    let bob = bundle(&WalletRoot::from_bytes([6; 32]), 0);
    let mallory = bundle(&WalletRoot::from_bytes([7; 32]), 0);
    let addr = bob.address();
    assert!(!addr.matches(&mallory));
    assert!(!addr.matches(&Bundle {
        owner: bob.owner,
        kem: mallory.kem.clone()
    }));
}

#[test]
fn rejects_bad_encodings() {
    let s = bundle(&WalletRoot::from_bytes([8; 32]), 0)
        .address()
        .encode();
    let mut typo = s.clone().into_bytes();
    typo[20] = if typo[20] == b'q' { b'p' } else { b'q' };
    assert_eq!(
        Address::decode(core::str::from_utf8(&typo).unwrap()),
        Err(AddressError::Encoding)
    );
    let data: Vec<u8> = core::iter::once(1).chain([0u8; 32]).collect();
    let other_hrp =
        bech32::encode::<bech32::Bech32m>(bech32::Hrp::parse("orbx").unwrap(), &data).unwrap();
    assert_eq!(Address::decode(&other_hrp), Err(AddressError::WrongPrefix));
    let not_m =
        bech32::encode::<bech32::Bech32>(bech32::Hrp::parse("orbpq").unwrap(), &data).unwrap();
    assert_eq!(Address::decode(&not_m), Err(AddressError::Encoding));
}

#[test]
fn a_tampered_bundle_is_refused_against_its_address() {
    let root = WalletRoot::from_bytes([0x41; 32]);
    let b = bundle(&root, 0);
    let addr = b.address();
    assert!(addr.matches(&b));
    let mut bytes = b.to_bytes();
    let last = bytes.len() - 1;
    bytes[last] ^= 1;
    assert!(!addr.matches(&Bundle::from_bytes(&bytes).unwrap()));
    assert!(!addr.matches(&Bundle {
        owner: bundle(&root, 1).owner,
        kem: b.kem.clone()
    }));
}

#[test]
fn the_text_is_bech32m_of_the_version_and_the_hash() {
    for byte in [0u8, 1, 0x7f, 0xff] {
        let addr = Address([byte; 32]);
        let mut data = vec![VERSION];
        data.extend_from_slice(&addr.0);
        let expected = bech32::encode::<Bech32m>(Hrp::parse(HRP).unwrap(), &data).unwrap();
        let s = addr.encode();
        assert_eq!(s, expected);
        assert!(s.starts_with("orbpq1"));
        assert_eq!(s.len(), 65);
        assert_eq!(s, s.to_lowercase());
        assert_eq!(Address::decode(&s), Ok(addr));
        assert_eq!(Address::decode(&s.to_uppercase()), Ok(addr));
    }
}

#[test]
fn mixed_case_is_refused() {
    let s = Address([0x5e; 32]).encode();
    let at = s[6..].find(|c: char| c.is_ascii_lowercase()).unwrap() + 6;
    let mixed = format!("{}{}", &s[..at], s[at..].to_uppercase());
    assert_eq!(Address::decode(&mixed), Err(AddressError::Encoding));
}

#[test]
fn another_length_or_version_is_refused() {
    let hrp = Hrp::parse(HRP).unwrap();
    let encode = |data: &[u8]| bech32::encode::<Bech32m>(hrp, data).unwrap();
    let short: Vec<u8> = core::iter::once(VERSION).chain([0u8; 31]).collect();
    let long: Vec<u8> = core::iter::once(VERSION).chain([0u8; 33]).collect();
    let v2: Vec<u8> = core::iter::once(2).chain([0u8; 32]).collect();
    assert_eq!(
        Address::decode(&encode(&short)),
        Err(AddressError::WrongLength)
    );
    assert_eq!(
        Address::decode(&encode(&long)),
        Err(AddressError::WrongLength)
    );
    assert_eq!(
        Address::decode(&encode(&v2)),
        Err(AddressError::UnknownVersion)
    );
}

#[test]
fn a_text_with_padding_bits_set_is_refused() {
    let addr = Address([0x3c; 32]);
    let hrp = Hrp::parse(HRP).unwrap();
    let data: Vec<u8> = core::iter::once(VERSION).chain(addr.0).collect();
    let spell = |fes: Vec<Fe32>| -> String {
        fes.into_iter()
            .with_checksum::<Bech32m>(&hrp)
            .chars()
            .collect()
    };
    let canonical: Vec<Fe32> = data.iter().copied().bytes_to_fes().collect();
    assert_eq!(spell(canonical.clone()), addr.encode());
    let mut padded = canonical.clone();
    let last = padded.len() - 1;
    padded[last] = Fe32::try_from(padded[last].to_u8() | 1).unwrap();
    let mut longer = canonical;
    longer.push(Fe32::Q);
    for text in [spell(padded), spell(longer)] {
        assert_ne!(text, addr.encode());
        assert_eq!(
            Address::decode(&text),
            Err(AddressError::NonCanonical),
            "{text}"
        );
    }
}
