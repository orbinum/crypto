# Memos

Crate: `orbinum-memo` (`no_std` + `alloc`). A memo carries a note's plaintext to its
recipient, encrypted, next to the note's commitment on chain.
- The chain reads only a memo's format byte and its length.
- A wallet scans memos it cannot tell apart from noise. So every function that opens a memo
  returns `None` when the memo is not the caller's: that is the common case, not an error.

## Building blocks

| Block | Definition |
|---|---|
| `kdf(label, parts)` | `SHAKE256(len(label) ‖ label ‖ parts…)`, the same construction as key derivation |
| `aead` | ChaCha20-Poly1305 with a zero nonce. Every key encrypts exactly one message: a ratchet or recovery key bound to the commitment of the note it seals. The additional data binds the memo's public bytes. |
| `note_key(key, cm)` | `kdf(NOTE_KEY, key ‖ cm)`, `cm` the 48-byte commitment of the sealed note. A commitment fixes its note, so a key repeats only with the same plaintext, even when the commitment lands at two leaves. |
| Note plaintext | 68 bytes: value (16, `u128`) ‖ asset (4) ‖ blinding (48) |

Labels: `orbinum/v1/channel`, `…/chain`, `…/message-key`, `…/message-tag`,
`…/outgoing-key`, `…/outgoing-tag`, `…/note-key`.

## Channels

A channel is a hash ratchet started from a 32-byte chain key:

```text
ck_0       = kdf(CHANNEL, shared_secret or seed)
mk_n       = kdf(MESSAGE_KEY, ck_n)
tag_n      = kdf(MESSAGE_TAG, ck_n)[..16]
ck_{n+1}   = kdf(CHAIN, ck_n)
```

- Knowing `ck_n` reveals nothing about earlier messages.
- A recipient watches the tags of a window of upcoming messages, so it finds its memos
  without trying every key.
- Message 0 of every channel belongs to the handshake that opens it. Tagged memos start at
  message `FIRST_TAGGED` = 1.
- A note is sealed under `note_key(mk_n, cm)`, never under `mk_n` itself. A wallet that
  repeats a message index, as two devices restored from one mnemonic can before either
  sees the other's memo, still seals each note under its own key.
- The account's own channel (`self_channel`) carries shields and change. Its seed comes from
  the wallet root, so the wallet finds its own notes from the mnemonic alone.

## Formats

| Format | First byte | Length | Layout |
|---|---|---|---|
| Tagged | `0x11` | 101 | `0x11 ‖ tag_n (16) ‖ AEAD(note_key(mk_n, cm), plaintext) (84)` |
| Handshake | `0x12` | 1317 | `0x12 ‖ ct_xwing (1120) ‖ out_tag (16) ‖ out_ct (96) ‖ note_ct (84)` |

`format_of` names a memo's format from its first byte and its length. The chain refuses
any other combination.

### Tagged memo

This is message `n ≥ 1` of an open channel: `tagged::seal` and `tagged::open` refuse
message 0, which is the handshake's. The format byte and the tag are the AEAD's
additional data. The sealer computes `cm` from the note and its owner; the recipient
opens with the commitment of the leaf the memo came with (`tagged::open(message, cm,
memo)`).

The channel key proves who sealed the memo, not which note it holds: whoever holds the
channel can seal any note under any `cm`. After opening, the recipient recomputes the
note's commitment under its own owner and drops the note unless it equals the leaf's
commitment. A handshake's opener makes that check itself; `tagged::open` and
`openTagged` leave it to the caller, which holds the owner.

### Handshake

The handshake opens a channel to an `orbpq1` recipient and carries its first note.

Sealing (`handshake::seal`) takes the sender's root, account and handshake index and
derives from that one index both the encapsulation seed and the outgoing secret:
1. Encapsulate to the recipient's checked X-Wing key, using the deterministic
   encapsulation seed. This gives `ct_xwing` and `ss`.
2. Open the channel: `ck_0 = kdf(CHANNEL, ss)`.
3. Seal the note as message 0, under `note_key(mk_0, cm)`. Its additional data is the
   header `0x12 ‖ ct_xwing ‖ out_tag`.
4. Seal the sender's recovery block, `ss ‖ recipient owner`:
   - the key is `k_out = note_key(kdf(OUTGOING_KEY, outgoing_secret ‖ ct_xwing), cm)`;
   - the additional data is the header and the sealed note (`recovery_aad`, 1221 bytes);
   - `out_tag = kdf(OUTGOING_TAG, outgoing_secret)` lets the sender find it.

Each side authenticates every byte it reads:

| Side | Function | Authenticates |
|---|---|---|
| Recipient | `open` | the header and the note. A change to the recovery block does not affect it. |
| Sender | `open_outgoing`, then `open_sent_note` | the whole memo |

Because the recovery key binds `ct_xwing`, an outgoing index reused for another recipient
reuses no key. Because every key binds `cm`, an index reused for the same recipient with
another note reuses none either. Only `out_tag` repeats, which links those two handshakes.
Both sides open with the commitment of the leaf the memo came with.

## Byte layout for the chain

`layout` is the only part the node reads:
- `FORMAT_TAGGED` and `FORMAT_HANDSHAKE`;
- the lengths (`TAGGED_LEN`, `HANDSHAKE_LEN`, `MAX_MEMO_LEN`, …);
- the handshake offsets (`HS_KEM` = 1, `HS_OUT_TAG` = 1121, `HS_OUT_CT` = 1137,
  `HS_NOTE_CT` = 1233).

Everything after the format byte is opaque to the chain.
