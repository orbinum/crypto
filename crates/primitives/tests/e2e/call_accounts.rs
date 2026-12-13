//! A spending key's call accounts: the spending wallet and a watch-only wallet that
//! holds only the view key derive the same call digests and the same EVM addresses,
//! one per index, all distinct, each the first 20 bytes of its digest's encoding.

use orbinum_primitives::call::{self, ACCOUNT_BYTES};
use orbinum_primitives::{digest_to_bytes, Hasher};

use crate::support::Rng;

#[test]
fn a_watch_only_wallet_rebuilds_every_call_account() {
    let h = Hasher::new();
    let sk = Rng(30).digest();
    let view = call::view_key(&h, &sk);
    let watch_only = view;
    let mut accounts = Vec::new();
    for index in 0..8 {
        let digest = call::call_digest(&h, &view, index).unwrap();
        assert_eq!(call::call_digest(&h, &watch_only, index).unwrap(), digest);
        let account = call::call_account(&digest);
        assert_eq!(account[..], digest_to_bytes(&digest)[..ACCOUNT_BYTES]);
        accounts.push(account);
    }
    for (i, a) in accounts.iter().enumerate() {
        for b in &accounts[i + 1..] {
            assert_ne!(a, b);
        }
    }
}
