//! `CM`: a commitment the tests seal and open under when the note behind it does not
//! matter; `vectors` seals under real commitments.

use orbinum_primitives::DIGEST_BYTES;

pub const CM: [u8; DIGEST_BYTES] = [0x5c; DIGEST_BYTES];
