//! `address_case`: the `orbpq1` addresses and bundles `vectors/address.json` pins, as text
//! and bytes.

use std::sync::OnceLock;

use super::vectors::{hex_of, vector};

pub struct AddressCase {
    pub addresses: Vec<String>,
    pub bundles: Vec<Vec<u8>>,
}

pub fn address_case() -> &'static AddressCase {
    static CASE: OnceLock<AddressCase> = OnceLock::new();
    CASE.get_or_init(|| {
        let v = vector("address");
        let cases = v["cases"].as_array().expect("cases");
        AddressCase {
            addresses: cases
                .iter()
                .map(|c| c["address"].as_str().expect("address").to_owned())
                .collect(),
            bundles: cases.iter().map(|c| hex_of(&c["bundle"])).collect(),
        }
    })
}
