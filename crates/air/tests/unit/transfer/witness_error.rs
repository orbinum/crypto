//! `WitnessError::from`: each `StatementError` is the witness error of the same name.

use orbinum_air::transfer::{StatementError, WitnessError};

#[test]
fn each_statement_error_maps_to_its_namesake() {
    for (s, w) in [
        (StatementError::WrongShape, WitnessError::WrongShape),
        (
            StatementError::AssetOutOfRange,
            WitnessError::AssetOutOfRange,
        ),
        (StatementError::TreeOutOfRange, WitnessError::TreeOutOfRange),
        (StatementError::SameNoteTwice, WitnessError::SameNoteTwice),
    ] {
        assert_eq!(WitnessError::from(s), w);
    }
}
