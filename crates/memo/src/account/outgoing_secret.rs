//! `outgoing_secret`: the outgoing secret of the account's `index`-th handshake, which
//! `encapsulation_seed` complements with the encapsulation randomness bound to the
//! recipient's key.

use orbinum_keys::derive::WalletRoot;

pub fn outgoing_secret(root: &WalletRoot, account: u32, index: u64) -> [u8; 32] {
    root.outgoing_secret(account, index)
}
