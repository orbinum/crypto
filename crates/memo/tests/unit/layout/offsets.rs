//! A handshake's parts follow each other: the X-Wing ciphertext after the format byte,
//! then the outgoing tag, the recovery block and the sealed note, which ends the memo.

use orbinum_memo::layout::*;

#[test]
fn each_part_of_a_handshake_starts_where_the_one_before_ends() {
    assert_eq!(HS_KEM, 1);
    assert_eq!(HS_OUT_TAG, HS_KEM + KEM_CT_LEN);
    assert_eq!(HS_OUT_CT, HS_OUT_TAG + TAG_LEN);
    assert_eq!(HS_NOTE_CT, HS_OUT_CT + OUT_CT_LEN);
    assert_eq!(HS_NOTE_CT + NOTE_CT_LEN, HANDSHAKE_LEN);
    assert_eq!((HS_OUT_TAG, HS_OUT_CT, HS_NOTE_CT), (1121, 1137, 1233));
}
