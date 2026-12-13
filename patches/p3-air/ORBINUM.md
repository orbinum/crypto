# p3-air 0.8.0, patched

A copy of [p3-air 0.8.0](https://crates.io/crates/p3-air/0.8.0) with two changes, marked
`ORBINUM PATCH`, applied through `[patch.crates-io]` in the workspace manifest:

1. `get_max_constraint_degree_extension` trusts `BaseAir::max_constraint_degree()` when the
   AIR declares it, instead of walking every symbolic constraint.
2. When it does walk (periodic columns, nothing declared), one degree memo is shared by all
   constraints (`SymbolicExpression::poly_degree_shared`) rather than rebuilt per constraint.

The doc comment of `BaseAir::max_constraint_degree` says so too (marked the same way), where
upstream's described the maximum of the hint and the walk.

Why: with periodic selectors and the dense Poseidon1 MDS, the walk revisited the shared
constraint DAG once per constraint and took 56 of the 62 ms of a transfer verification.
With the declared degree a verification takes ~2 ms.

Soundness: the quotient degree only sizes the quotient. Declaring less than the real degree
makes honest proofs fail; it cannot make a false statement verify. The AIR tests check each
declared degree against the walk.

Every workspace that builds `orbinum-air` (this one, the node) must apply the same patch:
`[patch]` sections of dependencies are ignored by Cargo.

Both changes are candidates to propose upstream to Plonky3: see [docs/dependencies/upstream-contributions.md](../../docs/dependencies/upstream-contributions.md)
for the measurements, the upstream state and the plan.

## License

p3-air is © The Plonky3 Authors, dual-licensed `MIT OR Apache-2.0`. This copy keeps that
license: [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE) are the texts at
the root of the [Plonky3 repository](https://github.com/Plonky3/Plonky3). The files changed
here carry the `ORBINUM PATCH` notices listed above, as Apache-2.0 section 4(b) asks.