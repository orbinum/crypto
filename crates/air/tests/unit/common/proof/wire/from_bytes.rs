//! `from_bytes`: every value comes back from its bytes; bytes left over are `Trailing`,
//! bytes that end inside a value `Truncated`; a bool or an option tag other than 0 and 1,
//! a non-minimal length, one of more than 5 bytes or past 2^32, and a string that is not
//! UTF-8 are `NonCanonical`; a length past the bytes left is `TooLong` before any item is
//! read; a type that needs a self-describing format, and a map, is `Unsupported`, both
//! ways; a field element
//! whose four bytes are at or above p is `Invalid`, below it read back. Both bools come
//! back. The format is not human-readable: a type that encodes itself two ways, such as
//! an IPv4 address, reads its four compact bytes.

use orbinum_air::common::proof::wire::{from_bytes, to_bytes, WireError};
use orbinum_primitives::F;
use p3_field::PrimeCharacteristicRing;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, PartialEq)]
enum Kind {
    Unit,
    Newtype(u8),
    Tuple(u8, u16),
    Struct { x: u64 },
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct All {
    flag: bool,
    small: u8,
    word: u32,
    wide: u64,
    signed: i64,
    huge: u128,
    text: String,
    items: Vec<Vec<u32>>,
    maybe: Option<u16>,
    none: Option<u16>,
    kinds: Vec<Kind>,
    pair: (u8, u64),
    digest: [u64; 6],
    field: F,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(untagged)]
enum Untagged {
    A(u8),
}

fn sample() -> All {
    All {
        flag: true,
        small: 200,
        word: 0xdead_beef,
        wide: u64::MAX,
        signed: -5,
        huge: u128::MAX - 1,
        text: "orbinum".into(),
        items: vec![vec![], vec![1, 2, 3], vec![0; 200]],
        maybe: Some(7),
        none: None,
        kinds: vec![
            Kind::Unit,
            Kind::Newtype(3),
            Kind::Tuple(1, 2),
            Kind::Struct { x: 9 },
        ],
        pair: (1, 2),
        digest: [0x0123_4567_89ab_cdef; 6],
        field: F::from_u32(123_456),
    }
}

#[test]
fn every_value_comes_back() {
    let bytes = to_bytes(&sample()).unwrap();
    assert_eq!(from_bytes::<All>(&bytes).unwrap(), sample());
}

#[test]
fn trailing_and_truncated_bytes_are_refused() {
    let mut bytes = to_bytes(&sample()).unwrap();
    for cut in 0..bytes.len() {
        assert!(from_bytes::<All>(&bytes[..cut]).is_err(), "cut at {cut}");
    }
    assert_eq!(from_bytes::<u32>(&[1, 2, 3]), Err(WireError::Truncated));
    bytes.push(0);
    assert_eq!(from_bytes::<All>(&bytes), Err(WireError::Trailing));
}

#[test]
fn both_bools_come_back() {
    assert_eq!(from_bytes::<bool>(&[0]), Ok(false));
    assert_eq!(from_bytes::<bool>(&[1]), Ok(true));
}

#[test]
fn the_format_is_not_human_readable() {
    let ip = std::net::Ipv4Addr::new(10, 0, 0, 1);
    assert_eq!(from_bytes::<std::net::Ipv4Addr>(&[10, 0, 0, 1]), Ok(ip));
}

#[test]
fn non_canonical_encodings_are_refused() {
    assert_eq!(from_bytes::<bool>(&[2]), Err(WireError::NonCanonical));
    assert_eq!(
        from_bytes::<Option<u8>>(&[2, 0]),
        Err(WireError::NonCanonical)
    );
    assert_eq!(
        from_bytes::<Vec<u8>>(&[0x80, 0x00]),
        Err(WireError::NonCanonical)
    );
    assert_eq!(
        from_bytes::<Vec<u8>>(&[0x81, 0x80, 0x80, 0x80, 0x80, 0x00]),
        Err(WireError::NonCanonical)
    );
    assert_eq!(
        from_bytes::<Vec<u8>>(&[0xff, 0xff, 0xff, 0xff, 0x1f]),
        Err(WireError::NonCanonical)
    );
    assert_eq!(
        from_bytes::<String>(&[1, 0xff]),
        Err(WireError::NonCanonical)
    );
}

#[test]
fn a_length_past_the_end_is_refused_before_reading() {
    assert_eq!(from_bytes::<Vec<u8>>(&[3, 1, 2]), Err(WireError::TooLong));
    assert_eq!(
        from_bytes::<Vec<u64>>(&[0xff, 0xff, 0xff, 0xff, 0x0f]),
        Err(WireError::TooLong)
    );
    assert_eq!(from_bytes::<String>(&[5, b'a']), Err(WireError::TooLong));
}

#[test]
fn a_field_element_at_or_above_p_is_invalid() {
    let p: u32 = 0x7f00_0001;
    for word in [p, p + 1, u32::MAX] {
        assert_eq!(
            from_bytes::<F>(&word.to_le_bytes()),
            Err(WireError::Invalid),
            "{word:#x}"
        );
    }
    let below = from_bytes::<F>(&(p - 1).to_le_bytes()).unwrap();
    assert_eq!(to_bytes(&below).unwrap(), (p - 1).to_le_bytes());
}

#[test]
fn an_unknown_variant_is_invalid() {
    assert_eq!(from_bytes::<Kind>(&[4]), Err(WireError::Invalid));
}

#[test]
fn self_describing_types_are_unsupported() {
    assert_eq!(
        from_bytes::<Untagged>(&[1]).unwrap_err(),
        WireError::Unsupported
    );
}

#[test]
fn a_map_is_unsupported_both_ways() {
    let map: std::collections::BTreeMap<u8, u32> = [(1, 10), (2, 20)].into_iter().collect();
    assert_eq!(to_bytes(&map), Err(WireError::Unsupported));
    assert_eq!(
        from_bytes::<std::collections::BTreeMap<u8, u32>>(&[2, 1, 10, 0, 0, 0, 2, 20, 0, 0, 0]),
        Err(WireError::Unsupported)
    );
}
