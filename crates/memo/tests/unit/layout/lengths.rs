//! Each part's length: a 68-byte note plaintext, an 80-byte recovery block, 16-byte tags
//! and MACs, the 1120-byte X-Wing ciphertext; a tagged memo is 101 bytes, a handshake
//! 1317, and the bound of a stored memo is the handshake's; a handshake without its
//! recovery block, what that block binds, is 1221.

use orbinum_keys::xwing::CIPHERTEXT_BYTES;
use orbinum_memo::layout::*;

#[test]
fn each_part_has_its_length() {
    assert_eq!(TAG_LEN, 16);
    assert_eq!(MAC_LEN, 16);
    assert_eq!(PLAINTEXT_LEN, 68);
    assert_eq!(NOTE_CT_LEN, 84);
    assert_eq!(KEM_CT_LEN, 1120);
    assert_eq!(KEM_CT_LEN, CIPHERTEXT_BYTES);
    assert_eq!(OUT_PLAINTEXT_LEN, 80);
    assert_eq!(OUT_CT_LEN, 96);
}

#[test]
fn each_format_has_its_length() {
    assert_eq!(TAGGED_LEN, 101);
    assert_eq!(HANDSHAKE_LEN, 1317);
    assert_eq!(MAX_MEMO_LEN, HANDSHAKE_LEN);
    assert_eq!(MAX_MEMO_LEN.max(TAGGED_LEN), MAX_MEMO_LEN);
    assert_eq!(RECOVERY_AAD_LEN, 1221);
}
