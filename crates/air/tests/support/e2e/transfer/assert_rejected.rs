//! `assert_rejected`: a malicious witness breaks some constraint; returns the report
//! so a test can check which.

use orbinum_air::transfer::RawTransfer;
use orbinum_primitives::F;
use p3_air::ConstraintReport;

use super::check::check;

pub fn assert_rejected(raw: &RawTransfer, pv: &[F]) -> ConstraintReport {
    let report = check(raw, pv);
    assert!(
        !report.is_ok(),
        "malicious witness accepted ({:?})",
        raw.shape
    );
    report
}
