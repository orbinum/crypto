//! `shape_changes`: every part of a proof whose length the prover sets, each changed
//! alone: the opened trace rows, the next row, the quotient chunks, the random
//! polynomial's openings and commitment, and on the FRI side the rounds, their proofs
//! of work and openings, the input openings and the final polynomial.

use super::shape_change::ShapeChange;

pub fn shape_changes() -> Vec<ShapeChange> {
    vec![
        ("a trace row one short", |p| {
            p.opened_values.trace_local.pop();
        }),
        ("a trace row one long", |p| {
            p.opened_values.trace_local.push(Default::default());
        }),
        ("no next row", |p| p.opened_values.trace_next = None),
        ("a next row one short", |p| {
            if let Some(next) = p.opened_values.trace_next.as_mut() {
                next.pop();
            }
        }),
        ("a quotient chunk missing", |p| {
            p.opened_values.quotient_chunks.pop();
        }),
        ("a quotient chunk one short", |p| {
            p.opened_values.quotient_chunks[0].pop();
        }),
        ("no random opening", |p| p.opened_values.random = None),
        ("no random commitment", |p| p.commitments.random = None),
        ("a FRI round missing", |p| {
            p.opening_proof.1.commit_phase_commits.pop();
        }),
        ("a FRI proof of work missing", |p| {
            p.opening_proof.1.commit_pow_witnesses.pop();
        }),
        ("a FRI round's openings missing", |p| {
            p.opening_proof.1.commit_phase_openings.pop();
        }),
        ("an input opening missing", |p| {
            p.opening_proof.1.input_openings.pop();
        }),
        ("a final polynomial one short", |p| {
            p.opening_proof.1.final_poly.pop();
        }),
        ("a final polynomial one long", |p| {
            p.opening_proof.1.final_poly.push(Default::default());
        }),
    ]
}
