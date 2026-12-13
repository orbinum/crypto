//! `FORMAT_TAGGED` is `0x11` and `FORMAT_HANDSHAKE` is `0x12`: the bytes the node reads.

use orbinum_memo::layout::{FORMAT_HANDSHAKE, FORMAT_TAGGED};

#[test]
fn the_format_bytes_are_the_ones_the_node_reads() {
    assert_eq!(FORMAT_TAGGED, 0x11);
    assert_eq!(FORMAT_HANDSHAKE, 0x12);
}
