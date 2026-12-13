//! `assert_ok`: an honest witness's statement and field form imply the same public
//! values, and they satisfy every constraint.

use orbinum_air::unshield::UnshieldWitness;

use super::check::check;

pub fn assert_ok(w: &UnshieldWitness) {
    let raw = w.raw().unwrap();
    let pv = w.statement().unwrap().public_values().unwrap();
    assert_eq!(
        pv,
        raw.public_values(),
        "statement and field-form witness disagree"
    );
    let report = check(&raw, &pv);
    assert!(
        report.is_ok(),
        "honest witness rejected: {:?}",
        &report.failures[..report.failures.len().min(5)]
    );
}
