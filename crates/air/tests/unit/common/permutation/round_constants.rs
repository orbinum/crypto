//! `round_constants`: 4 initial and 4 terminal full rounds of `WIDTH` constants, and
//! the 40 partial rounds' sparse matrices; built the same on every call.

use orbinum_air::common::{round_constants, WIDTH};
use orbinum_primitives::{HALF_FULL_ROUNDS, PARTIAL_ROUNDS};

#[test]
fn it_holds_every_round() {
    let (full, partial) = round_constants();
    assert_eq!(full.initial.len(), HALF_FULL_ROUNDS);
    assert_eq!(full.terminal.len(), HALF_FULL_ROUNDS);
    assert!(full.initial.iter().all(|r| r.len() == WIDTH));
    assert_eq!(partial.sparse_first_row.len(), PARTIAL_ROUNDS);
    assert_eq!(partial.v.len(), PARTIAL_ROUNDS);
    assert!(partial.round_constants.len() >= PARTIAL_ROUNDS - 1);
}

#[test]
fn it_is_the_same_on_every_call() {
    let (a, b) = (round_constants(), round_constants());
    assert_eq!(a.0.initial, b.0.initial);
    assert_eq!(a.0.terminal, b.0.terminal);
    assert_eq!(a.1.round_constants, b.1.round_constants);
}
