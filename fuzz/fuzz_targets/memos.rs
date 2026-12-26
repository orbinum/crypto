//! Any memo bytes through every opener, with the keys that open the pinned vectors: each
//! returns, never panics, and opens only what was sealed (threat model I19, I20, I21, W4).
//! A tagged memo opens only unchanged. The payee's open of a handshake authenticates the
//! header and the sealed note, not the payer's recovery block, so it opens only with those
//! unchanged and yields the sealed note; the payer's open authenticates all of it. On chain
//! the proof's memo hash fixes every byte. A decoded plaintext encodes back to its bytes.

#![no_main]

use libfuzzer_sys::fuzz_target;
use orbinum_fuzz::fixtures::memo_case;
use orbinum_memo::layout::{format_of, HS_NOTE_CT, HS_OUT_CT, PLAINTEXT_LEN};
use orbinum_memo::{handshake, tagged, NotePlaintext};

fuzz_target!(|data: &[u8]| {
    let case = memo_case();
    let _ = format_of(data);
    let _ = tagged::tag_of(data);
    if tagged::open(&case.tagged_message, &case.tagged_cm, data).is_some() {
        assert_eq!(data, case.tagged.as_slice(), "a changed tagged memo opens");
    }
    if let Some(opened) = handshake::open(&case.bob.kem_key(0), &case.handshake_cm, data) {
        let sealed = case.handshake.as_slice();
        assert_eq!(
            &data[..HS_OUT_CT],
            &sealed[..HS_OUT_CT],
            "a changed header opens"
        );
        assert_eq!(
            &data[HS_NOTE_CT..],
            &sealed[HS_NOTE_CT..],
            "a changed note opens"
        );
        assert_eq!(opened.note, case.handshake_note, "another note opens");
    }
    if let Some(out) = handshake::open_outgoing(&case.outgoing_secret, &case.handshake_cm, data) {
        assert_eq!(
            data,
            case.handshake.as_slice(),
            "a changed handshake opens for its sender"
        );
        if handshake::open_sent_note(&out, &case.handshake_cm, data).is_some() {
            assert_eq!(data, case.handshake.as_slice());
        }
    }
    if let Ok(bytes) = <&[u8; PLAINTEXT_LEN]>::try_from(data) {
        if let Some(note) = NotePlaintext::decode(bytes) {
            assert_eq!(&note.encode(), bytes, "two encodings of one note");
        }
    }
});
