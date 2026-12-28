//! `self_channel` is the chain of the root's self-channel seed: its own per account and
//! per root.

use orbinum_memo::{account, ChainKey};

use crate::support::root;

#[test]
fn it_is_the_chain_of_the_self_channel_seed() {
    let r = root(1);
    let channel = account::self_channel(&r, 0);
    assert_eq!(channel.0, ChainKey::from_seed(&r.self_channel_seed(0)).0);
    assert_eq!(channel.0, account::self_channel(&root(1), 0).0);
    assert_ne!(channel.0, account::self_channel(&r, 1).0);
    assert_ne!(channel.0, account::self_channel(&root(2), 0).0);
}
