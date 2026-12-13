//! `Kind`: each statement is registered under its own name; a call statement adds
//! the call digest to the public values and three selectors to the periodic columns.

use orbinum_air::unshield::{Kind, AIR_ID, CALL_AIR_ID, NUM_PV};
use orbinum_primitives::DIGEST_ELEMS as DIGEST;

#[test]
fn each_kind_has_its_name() {
    assert_eq!(Kind::Plain.air_id(), AIR_ID);
    assert_eq!(Kind::Call.air_id(), CALL_AIR_ID);
    assert_ne!(AIR_ID, CALL_AIR_ID);
}

#[test]
fn a_call_adds_its_digest_and_its_rows_selectors() {
    assert_eq!(Kind::Plain.num_pv(), NUM_PV);
    assert_eq!(Kind::Call.num_pv(), NUM_PV + DIGEST);
    assert_eq!(Kind::Call.num_periodic(), Kind::Plain.num_periodic() + 3);
}
