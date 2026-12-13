//! `root`: the wallet root whose 32 bytes are all `seed`.

use orbinum_keys::derive::WalletRoot;

pub fn root(seed: u8) -> WalletRoot {
    WalletRoot::from_bytes([seed; 32])
}
