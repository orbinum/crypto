//! `to_bytes`: integers take their width, little-endian; lengths and variant indices are
//! LEB128; structs, tuples and arrays add no prefix; a field element is 4 bytes and a
//! SHA3-384 digest 48; floats, `char` and a sequence of unknown length are `Unsupported`.
//! The format is not human-readable: an IPv4 address is its four bytes, not its text.

use orbinum_air::common::proof::wire::{to_bytes, WireError};
use orbinum_primitives::F;
use p3_field::PrimeCharacteristicRing;
use serde::ser::{SerializeSeq, Serializer};
use serde::Serialize;

#[derive(Serialize)]
struct Pair {
    a: u16,
    b: bool,
}

#[derive(Serialize)]
enum Kind {
    Unit,
    Newtype(u8),
    Tuple(u8, u8),
    Struct { x: u8 },
}

struct Unsized;

impl Serialize for Unsized {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_seq(None)?.end()
    }
}

#[test]
fn integers_are_fixed_width_little_endian() {
    assert_eq!(to_bytes(&7u8).unwrap(), [7]);
    assert_eq!(to_bytes(&0x0102u16).unwrap(), [2, 1]);
    assert_eq!(to_bytes(&0x0102_0304u32).unwrap(), [4, 3, 2, 1]);
    assert_eq!(to_bytes(&1u64).unwrap(), [1, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(to_bytes(&-1i32).unwrap(), [0xff; 4]);
    assert_eq!(to_bytes(&1u128).unwrap().len(), 16);
    assert_eq!(to_bytes(&true).unwrap(), [1]);
}

#[test]
fn lengths_are_leb128() {
    assert_eq!(to_bytes(&vec![1u32]).unwrap(), [1, 1, 0, 0, 0]);
    assert_eq!(to_bytes(&Vec::<u8>::new()).unwrap(), [0]);
    assert_eq!(to_bytes(&vec![0u8; 127]).unwrap()[..1], [127]);
    assert_eq!(to_bytes(&vec![0u8; 128]).unwrap()[..2], [0x80, 0x01]);
    assert_eq!(to_bytes(&vec![0u8; 300]).unwrap()[..2], [0xac, 0x02]);
    assert_eq!(to_bytes("ab").unwrap(), [2, b'a', b'b']);
}

#[test]
fn structs_tuples_and_arrays_have_no_prefix() {
    assert_eq!(to_bytes(&Pair { a: 3, b: false }).unwrap(), [3, 0, 0]);
    assert_eq!(to_bytes(&(1u8, 2u8)).unwrap(), [1, 2]);
    assert_eq!(to_bytes(&[5u8; 3]).unwrap(), [5, 5, 5]);
}

#[test]
fn options_and_enums_are_tagged() {
    assert_eq!(to_bytes(&None::<u8>).unwrap(), [0]);
    assert_eq!(to_bytes(&Some(9u8)).unwrap(), [1, 9]);
    assert_eq!(to_bytes(&Kind::Unit).unwrap(), [0]);
    assert_eq!(to_bytes(&Kind::Newtype(4)).unwrap(), [1, 4]);
    assert_eq!(to_bytes(&Kind::Tuple(4, 5)).unwrap(), [2, 4, 5]);
    assert_eq!(to_bytes(&Kind::Struct { x: 6 }).unwrap(), [3, 6]);
}

#[test]
fn a_field_element_is_4_bytes_and_a_digest_48() {
    assert_eq!(to_bytes(&F::from_u32(0x7000_0000)).unwrap().len(), 4);
    assert_eq!(to_bytes(&[u64::MAX; 6]).unwrap().len(), 48);
}

#[test]
fn floats_chars_and_unsized_sequences_are_unsupported() {
    assert_eq!(to_bytes(&1.0f64), Err(WireError::Unsupported));
    assert_eq!(to_bytes(&'a'), Err(WireError::Unsupported));
    assert_eq!(to_bytes(&Unsized), Err(WireError::Unsupported));
}

#[test]
fn the_format_is_not_human_readable() {
    assert_eq!(
        to_bytes(&std::net::Ipv4Addr::new(10, 0, 0, 1)).unwrap(),
        [10, 0, 0, 1]
    );
}
