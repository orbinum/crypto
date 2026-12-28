//! `self_channel`: the account's own channel, for shields and change, from the wallet
//! root's self-channel seed. The seed is wiped when it returns.

use orbinum_keys::derive::WalletRoot;

use crate::channel::ChainKey;

pub fn self_channel(root: &WalletRoot, account: u32) -> ChainKey {
    ChainKey::from_seed(&root.self_channel_seed(account))
}
