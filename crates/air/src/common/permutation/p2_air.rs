//! `p2_air`: the `P2Air` of the protocol's round constants, the one every AIR
//! embeds.

use super::air::P2Air;
use super::round_constants::round_constants;

pub fn p2_air() -> P2Air {
    let (full, partial) = round_constants();
    P2Air { full, partial }
}
