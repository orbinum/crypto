//! `WitnessError::from`: each `StatementError` is the witness error of the same name; a
//! change commitment of all zeros is `ValueNotConserved`.

use orbinum_air::unshield::{StatementError, WitnessError};

#[test]
fn each_statement_error_maps_to_its_namesake() {
    for (s, w) in [
        (
            StatementError::AssetOutOfRange,
            WitnessError::AssetOutOfRange,
        ),
        (StatementError::TreeOutOfRange, WitnessError::TreeOutOfRange),
        (
            StatementError::ZeroChangeCommitment,
            WitnessError::ValueNotConserved,
        ),
    ] {
        assert_eq!(WitnessError::from(s), w);
    }
}
