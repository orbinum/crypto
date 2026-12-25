//! `security`: the unshield AIR under `PARAMS` proves at least `MIN_PROVEN_BITS` and
//! conjectures at least as many; a taller trace, with the same settings, loses
//! proven bits.

use orbinum_air::config::{security, MIN_PROVEN_BITS, PARAMS};
use orbinum_air::unshield::{UnshieldAir, TRACE_ROWS};

#[test]
fn the_unshield_reaches_the_proven_floor_and_conjectures_more() {
    let bits = security(
        &UnshieldAir::new(),
        &PARAMS,
        TRACE_ROWS.trailing_zeros() as usize,
    );
    assert!(bits.proven >= MIN_PROVEN_BITS, "{bits:?}");
    assert!(bits.conjectured >= bits.proven, "{bits:?}");
}

#[test]
fn a_taller_trace_loses_proven_bits() {
    let air = UnshieldAir::new();
    let log = TRACE_ROWS.trailing_zeros() as usize;
    let at = security(&air, &PARAMS, log);
    let taller = security(&air, &PARAMS, log + 6);
    assert!(taller.proven < at.proven, "{taller:?} vs {at:?}");
}
