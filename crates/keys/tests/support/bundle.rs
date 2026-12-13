//! `bundle`: the bundle of a root's `account`: its owner and its X-Wing key.

use orbinum_keys::address::Bundle;
use orbinum_keys::derive::WalletRoot;
use orbinum_primitives::{note, Hasher};

pub fn bundle(root: &WalletRoot, account: u32) -> Bundle {
    let owner = note::owner(&Hasher::new(), &root.spending_key(account));
    Bundle {
        owner,
        kem: root.kem_key(account).public_key(),
    }
}
