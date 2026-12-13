//! Prints the address of a fixed test root (not a real wallet).
use orbinum_keys::address::Bundle;
use orbinum_keys::derive::WalletRoot;
use orbinum_primitives::{note, Hasher};

fn main() {
    let root = WalletRoot::from_bytes([0x42; 32]);
    let b = Bundle {
        owner: note::owner(&Hasher::new(), &root.spending_key(0)),
        kem: root.kem_key(0).public_key(),
    };
    let a = b.address().encode();
    println!(
        "{a}  ({} characters; bundle {} bytes)",
        a.len(),
        b.to_bytes().len()
    );
}
