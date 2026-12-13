//! `assert_ok`: an honest witness and its statement's public values satisfy every
//! constraint; the failure shows the first five broken ones.

use orbinum_air::transfer::TransferWitness;

use super::check::check;

pub fn assert_ok(w: &TransferWitness) {
    let raw = w.raw().unwrap();
    let pv = w.statement().unwrap().public_values().unwrap();
    let report = check(&raw, &pv);
    assert!(
        report.is_ok(),
        "honest witness rejected ({:?}): {:?}",
        raw.shape,
        &report.failures[..report.failures.len().min(5)]
    );
}
