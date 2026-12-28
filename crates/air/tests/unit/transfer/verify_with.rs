//! The shared check (crate-private, seen through `verify` and `Verifier::verify`):
//! the statement is refused before the size, and the size before the encoding;
//! lists of no shape are `WrongShape` either way.

use orbinum_air::transfer::{
    verify, Shape, StatementError, TransferPublic, Verifier, VerifyError, MAX_PROOF_BYTES,
};
use orbinum_primitives::DIGEST_ELEMS as DIGEST;
use orbinum_primitives::F;
use p3_field::PrimeCharacteristicRing;

use crate::support::transfer::full;
use crate::support::CHAIN;

#[test]
fn the_statement_comes_first_then_the_size_then_the_encoding() {
    let verifier = Verifier::new();
    let s = full(Shape::N2).statement().unwrap();
    let mut twice = s.clone();
    twice.nullifiers = vec![[F::ZERO; DIGEST]; 2];
    let oversized = vec![0; MAX_PROOF_BYTES + 1];
    type Check = fn(&TransferPublic, &[u8; 32], &[u8]) -> Result<(), VerifyError>;
    let checks: [Check; 2] = [verify, |s, c, p| Verifier::new().verify(s, c, p)];
    for check in checks {
        assert_eq!(
            check(&twice, &CHAIN, &oversized),
            Err(VerifyError::Statement(StatementError::SameNoteTwice))
        );
        assert_eq!(check(&s, &CHAIN, &oversized), Err(VerifyError::TooLarge));
        assert_eq!(check(&s, &CHAIN, &[9; 32]), Err(VerifyError::Malformed));
    }
    let mut shapeless = s.clone();
    shapeless.roots.pop();
    assert_eq!(
        verifier.verify(&shapeless, &CHAIN, &[]),
        Err(VerifyError::Statement(StatementError::WrongShape))
    );
}
