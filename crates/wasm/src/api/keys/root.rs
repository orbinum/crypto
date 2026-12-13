//! `root`: the wallet root from its 32 bytes, refusing any other length. Both the keys
//! and the memos of an account derive from it. The copy made on the way is zeroed.

use orbinum_keys::derive::WalletRoot;
use zeroize::Zeroize;

use crate::api::error::{Error, Result};

pub fn root(bytes: &[u8]) -> Result<WalletRoot> {
    let mut b: [u8; 32] = bytes
        .try_into()
        .map_err(|_| Error("wallet root: expected 32 bytes".into()))?;
    let root = WalletRoot::from_bytes(b);
    b.zeroize();
    Ok(root)
}
