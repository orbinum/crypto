//! Domain tags: the first element of a block that is not otherwise full, so no
//! two kinds of hash share an input.

pub const OWNER: u32 = 1;
pub const NOTE: u32 = 2;
pub const NULLIFIER: u32 = 3;
pub const VIEW: u32 = 4;
pub const CALL: u32 = 5;
pub const NULLIFIER_KEY: u32 = 6;
