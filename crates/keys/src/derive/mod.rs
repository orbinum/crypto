//! Every private key from one 32-byte wallet root (D9), with hashes only: no
//! curve and no signature is ever on the path, so breaking an account key does
//! not reveal the root.
//!
//! `sub(label, root, parts) = SHAKE256(len(label) ‖ label ‖ root ‖ parts…)`,
//! with a one-byte length prefix on the label and fixed-width parts, so no two
//! inputs share an encoding.
//!
//! ```text
//! labels        the domain label of each derived key
//! wallet_root   the root orbinum-wallet keeps encrypted, and what it derives
//! ```

pub mod labels;
mod wallet_root;

pub use wallet_root::WalletRoot;
