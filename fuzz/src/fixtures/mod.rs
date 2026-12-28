//! `CHAIN`: the chain id every fixture proves and verifies on, a genesis hash of no network.
//! `unshield_case`, `transfer_case`: honest statements, their proofs (checked to verify) and
//! a verifier, built once; `transfer_case` has one of each shape.
//! `memo_case`, `address_case`: the pinned vectors and the keys that open or check them.
//! `cut`: fixed-size parts of an input of any length. `hasher`: one Poseidon1 hasher.

mod address_case;
mod cut;
mod hasher;
mod memo_case;
mod transfer_case;
mod unshield_case;
mod vectors;

pub use address_case::{address_case, AddressCase};
pub use cut::cut;
pub use hasher::hasher;
pub use memo_case::{memo_case, MemoCase};
pub use transfer_case::{transfer_case, TransferCase};
pub use unshield_case::{unshield_case, UnshieldCase};

pub const CHAIN: [u8; 32] = [0xc4; 32];
pub const ENTROPY: [u8; 64] = [7; 64];
