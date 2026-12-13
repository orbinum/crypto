//! `Address`: the 32-byte hash of a bundle, which an `orbpq1…` address carries.
//!
//! `Address::matches`: the only check a sender needs before encapsulating to a
//! bundle.
//!
//! `encode` and `decode`: the text of an address, `bech32m("orbpq", version ‖ hash)`.
//! `decode` accepts bech32m only (not bech32), in either case but not mixed, and only
//! the one text `encode` gives: bech32m's checksum also holds for strings whose padding
//! bits are set, which would give every address dozens of spellings.

use alloc::string::String;

use bech32::primitives::decode::CheckedHrpstring;
use bech32::{Bech32m, Hrp};

use super::bundle::Bundle;
use super::error::AddressError;
use super::format::{HRP, VERSION};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Address(pub [u8; 32]);

impl Address {
    pub fn matches(&self, bundle: &Bundle) -> bool {
        bundle.address() == *self
    }

    pub fn encode(&self) -> String {
        let mut data = [0u8; 33];
        data[0] = VERSION;
        data[1..].copy_from_slice(&self.0);
        bech32::encode::<Bech32m>(Hrp::parse_unchecked(HRP), &data).expect("33 bytes fit bech32m")
    }

    pub fn decode(s: &str) -> Result<Self, AddressError> {
        let checked = CheckedHrpstring::new::<Bech32m>(s).map_err(|_| AddressError::Encoding)?;
        if checked.hrp() != Hrp::parse_unchecked(HRP) {
            return Err(AddressError::WrongPrefix);
        }
        let mut data = [0u8; 33];
        let mut n = 0;
        for b in checked.byte_iter() {
            if n == data.len() {
                return Err(AddressError::WrongLength);
            }
            data[n] = b;
            n += 1;
        }
        if n != data.len() {
            return Err(AddressError::WrongLength);
        }
        if data[0] != VERSION {
            return Err(AddressError::UnknownVersion);
        }
        let address = Self(data[1..].try_into().unwrap());
        if !address.encode().eq_ignore_ascii_case(s) {
            return Err(AddressError::NonCanonical);
        }
        Ok(address)
    }
}
