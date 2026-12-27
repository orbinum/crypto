//! `forged_handshake`: a handshake memo from `sender`'s account `account` at `index` to
//! the account whose bundle is `bundle_hex`, bound to the leaf commitment `leaf` but
//! carrying a note of `value` that does not commit to it: what a dishonest sender seals.

use orbinum_keys::address::Bundle;
use orbinum_keys::derive::WalletRoot;
use orbinum_memo::{account, handshake, NotePlaintext};
use orbinum_primitives::{digest_to_bytes, DIGEST_BYTES};

pub fn forged_handshake(
    sender: [u8; 32],
    account_index: u32,
    index: u64,
    bundle_hex: &str,
    leaf: &str,
    value: u128,
) -> Vec<u8> {
    let r = WalletRoot::from_bytes(sender);
    let bundle =
        Bundle::from_bytes(&hex::decode(bundle_hex.trim_start_matches("0x")).unwrap()).unwrap();
    let cm: [u8; DIGEST_BYTES] = hex::decode(leaf.trim_start_matches("0x"))
        .unwrap()
        .try_into()
        .unwrap();
    let note = NotePlaintext {
        value,
        asset: 0,
        blinding: [0x11; DIGEST_BYTES],
    };
    let (memo, _) = handshake::seal(
        &bundle.kem,
        &digest_to_bytes(&bundle.owner),
        &r.encapsulation_seed(account_index, index, &bundle.kem),
        &account::outgoing_secret(&r, account_index, index),
        &cm,
        &note,
    );
    memo.to_vec()
}
