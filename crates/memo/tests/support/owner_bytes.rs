//! `owner_bytes`: the owner of `r`'s `account`, as the 48 bytes a handshake carries.

use orbinum_keys::derive::WalletRoot;
use orbinum_primitives::{digest_to_bytes, note, Hasher, DIGEST_BYTES};

pub fn owner_bytes(r: &WalletRoot, account: u32) -> [u8; DIGEST_BYTES] {
    digest_to_bytes(&note::owner(&Hasher::new(), &r.spending_key(account)))
}
