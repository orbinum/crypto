//! The memo that opens a channel: `0x12 ‖ ct_xwing ‖ out_tag ‖ out_ct ‖ note_ct`.
//! The note binds the header (`0x12 ‖ ct_xwing ‖ out_tag`) as additional data; the
//! sender's recovery block binds the header and the sealed note. Each side
//! authenticates every byte it reads. The sealer derives the encapsulation seed and the
//! outgoing secret from one handshake index of the wallet root and computes the note's
//! commitment to the recipient's owner; the openers take the commitment of the leaf the
//! memo came with, and their caller recomputes the opened note's commitment under the
//! owner it expects before trusting it.
//!
//! ```text
//! opened           Opened: what the recipient opens, the channel and the note
//! outgoing         Outgoing: what the sender recovers, the channel and the owner
//! outgoing_tag     the tag of the sender's recovery block
//! outgoing_key     the key of the sender's recovery block
//! recovery_aad     what the sender's recovery block binds
//! seal             a note into the handshake index that opens a channel to a bundle
//! open             the recipient's side
//! open_outgoing    the sender's side, from its outgoing secret
//! open_sent_note   the note the sender sent, from what it recovered
//! ```

mod open;
mod open_outgoing;
mod open_sent_note;
mod opened;
mod outgoing;
mod outgoing_key;
mod outgoing_tag;
mod recovery_aad;
mod seal;

pub use open::open;
pub use open_outgoing::open_outgoing;
pub use open_sent_note::open_sent_note;
pub use opened::Opened;
pub use outgoing::Outgoing;
pub use outgoing_tag::outgoing_tag;
pub use seal::seal;
