//! What the chain reads of a memo: its first byte, the format, and its length, which
//! the format fixes. Everything else is opaque to it.
//!
//! ```text
//! format_bytes   the first byte of each format
//! lengths        the length of each part of a memo, and of each format
//! offsets        where each part of a handshake starts
//! format         Format: tagged or handshake
//! format_of      the format of a memo, from its first byte and its length
//! ```

mod format;
mod format_bytes;
mod format_of;
mod lengths;
mod offsets;

pub use format::Format;
pub use format_bytes::{FORMAT_HANDSHAKE, FORMAT_TAGGED};
pub use format_of::format_of;
pub use lengths::{
    HANDSHAKE_LEN, KEM_CT_LEN, MAC_LEN, MAX_MEMO_LEN, NOTE_CT_LEN, OUT_CT_LEN, OUT_PLAINTEXT_LEN,
    PLAINTEXT_LEN, RECOVERY_AAD_LEN, TAGGED_LEN, TAG_LEN,
};
pub use offsets::{HS_KEM, HS_NOTE_CT, HS_OUT_CT, HS_OUT_TAG};
