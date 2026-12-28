//! `entropy` takes exactly 64 bytes, and refuses another length before any proof is
//! made.

use orbinum_wasm::api::{self, Error};

use crate::support::CHAIN;
use crate::support::{transfer_witness, unshield_witness};

#[test]
fn anything_but_64_bytes_is_refused() {
    let w = unshield_witness().to_string();
    for n in [0, 63, 65] {
        assert_eq!(
            api::prove_unshield(&w, CHAIN, &vec![0u8; n]),
            Err(Error(format!("entropy: expected 64 bytes, got {n}")))
        );
    }
    assert_eq!(
        api::prove_transfer(&transfer_witness(2).to_string(), CHAIN, &[0u8; 32]),
        Err(Error("entropy: expected 64 bytes, got 32".into()))
    );
}
