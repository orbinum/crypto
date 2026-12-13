//! The length of each part of a memo, and of each format.
//!
//! `TAGGED_LEN = 1 + 16 + 68 + 16`; `HANDSHAKE_LEN = 1 + 1120 + 16 + (80 + 16) + (68 + 16)`:
//! a note plaintext is `value(16) ‖ asset(4) ‖ blinding(48)` and the sender's recovery
//! block `ss(32) ‖ owner(48)`, digests being 48 bytes.
//! `MAX_MEMO_LEN` is the larger, the bound of a stored memo. `RECOVERY_AAD_LEN` is a
//! handshake without its recovery block, which that block binds.

use orbinum_primitives::DIGEST_BYTES;

pub const TAG_LEN: usize = 16;
pub const MAC_LEN: usize = 16;
pub const PLAINTEXT_LEN: usize = 16 + 4 + DIGEST_BYTES;
pub const NOTE_CT_LEN: usize = PLAINTEXT_LEN + MAC_LEN;
pub const KEM_CT_LEN: usize = 1120;
pub const OUT_PLAINTEXT_LEN: usize = 32 + DIGEST_BYTES;
pub const OUT_CT_LEN: usize = OUT_PLAINTEXT_LEN + MAC_LEN;

pub const TAGGED_LEN: usize = 1 + TAG_LEN + NOTE_CT_LEN;
pub const HANDSHAKE_LEN: usize = 1 + KEM_CT_LEN + TAG_LEN + OUT_CT_LEN + NOTE_CT_LEN;
pub const MAX_MEMO_LEN: usize = HANDSHAKE_LEN;
pub const RECOVERY_AAD_LEN: usize = HANDSHAKE_LEN - OUT_CT_LEN;

const _: () = assert!(TAGGED_LEN == 101 && HANDSHAKE_LEN == 1317);
