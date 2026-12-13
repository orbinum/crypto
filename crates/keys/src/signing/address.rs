//! `address`: the 20-byte EVM address of a public key, the first 20 bytes of SHAKE256
//! over the label, the scheme and the key. A second preimage costs 2^160, 2^80 with
//! Grover, the margin of an Ethereum address.

use shake::{ExtendableOutput, Shake256, Update, XofReader};

use super::sizes::ADDRESS_BYTES;

pub const ADDRESS_LABEL: &[u8] = b"orbinum/v1/pq-address";

pub fn address(scheme: u8, public: &[u8]) -> [u8; ADDRESS_BYTES] {
    let mut xof = Shake256::default();
    xof.update(&[ADDRESS_LABEL.len() as u8]);
    xof.update(ADDRESS_LABEL);
    xof.update(&[scheme]);
    xof.update(public);
    let mut address = [0u8; ADDRESS_BYTES];
    xof.finalize_xof().read(&mut address);
    address
}
