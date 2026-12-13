//! `bundle`: the bundle of `r`'s `account`: its owner and its X-Wing key.

use orbinum_keys::address::Bundle;
use orbinum_keys::derive::WalletRoot;
use orbinum_primitives::{note, Hasher};

pub fn bundle(r: &WalletRoot, account: u32) -> Bundle {
    Bundle {
        owner: note::owner(&Hasher::new(), &r.spending_key(account)),
        kem: r.kem_key(account).public_key(),
    }
}
