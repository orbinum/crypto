//! Fixtures shared by the unit and the end-to-end tests.
//!
//! ```text
//! cm               a commitment to seal and open under
//! root             a wallet root of 32 equal bytes
//! owner_bytes      the owner of a root's account, as bytes
//! bundle           the bundle of a root's account
//! note_of          a note plaintext of a given value
//! sent_handshake   the handshake Alice (root 1) sends Bob (root 2) from her index 7
//! ```

mod bundle;
mod cm;
mod note_of;
mod owner_bytes;
mod root;
mod sent_handshake;

pub use bundle::bundle;
pub use cm::CM;
pub use note_of::note_of;
pub use owner_bytes::owner_bytes;
pub use root::root;
pub use sent_handshake::sent_handshake;
