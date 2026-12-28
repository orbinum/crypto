//! Any text as an `orbpq1` address and any bytes as a bundle: each decodes only from the one
//! form its encoder writes, so a decoded value encodes back to the input, and never panics
//! (threat model I24, I25, W5).

#![no_main]

use libfuzzer_sys::fuzz_target;
use orbinum_keys::address::{Address, Bundle};

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = core::str::from_utf8(data) {
        if let Ok(address) = Address::decode(text) {
            assert_eq!(address.encode(), text, "two texts of one address");
        }
    }
    if let Ok(bundle) = Bundle::from_bytes(data) {
        assert_eq!(
            bundle.to_bytes().as_slice(),
            data,
            "two encodings of one bundle"
        );
        assert!(bundle.address().matches(&bundle));
    }
});
