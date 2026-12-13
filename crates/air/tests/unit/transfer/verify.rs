//! `verify`: before any STARK work it refuses lists of no shape, a statement the
//! circuit leaves to the pallet (here two equal real nullifiers), more than
//! `MAX_PROOF_BYTES`, and bytes that are no proof.

use orbinum_air::transfer::{verify, Shape, StatementError, VerifyError, MAX_PROOF_BYTES};

use crate::support::transfer::full;

#[test]
fn it_refuses_before_the_stark_check() {
    for shape in Shape::ALL {
        let s = full(shape).statement().unwrap();
        let mut shapeless = s.clone();
        shapeless.commitments.pop();
        assert_eq!(
            verify(&shapeless, &[]),
            Err(VerifyError::Statement(StatementError::WrongShape))
        );
        let mut twice = s.clone();
        twice.nullifiers[1] = twice.nullifiers[0];
        assert_eq!(
            verify(&twice, &[]),
            Err(VerifyError::Statement(StatementError::SameNoteTwice))
        );
        assert_eq!(
            verify(&s, &vec![0; MAX_PROOF_BYTES + 1]),
            Err(VerifyError::TooLarge)
        );
        assert_eq!(verify(&s, &[]), Err(VerifyError::Malformed));
    }
}
