//! `account_id`: the account of a public key, its `address` then `ACCOUNT_SUFFIX`, the
//! runtime's `[h160 ‖ 0x00×12]` mapping of an EVM address. A post-quantum account is an
//! EVM account: the same `0x…` in both views.

use super::address::address;
use super::sizes::{ACCOUNT_ID_BYTES, ADDRESS_BYTES};

pub const ACCOUNT_SUFFIX: [u8; ACCOUNT_ID_BYTES - ADDRESS_BYTES] = [0u8; 12];

pub fn account_id(scheme: u8, public: &[u8]) -> [u8; ACCOUNT_ID_BYTES] {
    let mut id = [0u8; ACCOUNT_ID_BYTES];
    id[..ADDRESS_BYTES].copy_from_slice(&address(scheme, public));
    id[ADDRESS_BYTES..].copy_from_slice(&ACCOUNT_SUFFIX);
    id
}
