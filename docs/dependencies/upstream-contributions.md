# Upstream contributions

orbinum/crypto carries one patched dependency, `p3-air 0.8.0` ([patches/p3-air](../../patches/p3-air/ORBINUM.md)).
This file tracks the work to upstream its two changes to
[Plonky3](https://github.com/Plonky3/Plonky3) and drop the patch. Update the log at the
bottom as each step happens.

## The patch

Both changes live in `patches/p3-air/src/symbolic/builder.rs` and are marked `ORBINUM PATCH`.

- **Change 1, declared degree is authoritative.** If an AIR implements
  `BaseAir::max_constraint_degree()`, `get_max_constraint_degree_extension` returns that
  value. It does not walk the symbolic constraints.
- **Change 2, shared degree memo.** When the walk does run, every constraint shares one
  memo (`SymbolicExpression::poly_degree_shared`). Upstream builds a new memo per
  constraint, so it walks the DAG the constraints share once for each constraint.

Soundness. The degree only sets the quotient's size.

- An undersized declaration makes honest proofs fail. It cannot make a false statement
  verify.
- The `Walked` wrapper in `crates/air/tests/unit/{transfer,unshield}/air.rs` hides the
  declaration, and the tests compare each declared degree against the real walk.
- `crates/air/tests/e2e/malformed_proofs.rs` checks that malformed proofs are still
  refused with the patch on.

Every workspace that builds `orbinum-air` must apply the patch, because Cargo ignores
`[patch]` sections of dependencies. Today that means this workspace and the node.

## Measurements

Measured on 2026-12-11 with
`cargo run --release -p orbinum-air --example measure_transfer`.

Setup:
- AMD Ryzen 5 4600H (12 threads)
- WSL2 (kernel 6.18), `CARGO_BUILD_JOBS=4`, rustc 1.93.0

Each figure is the median of 5 runs of the reusable `Verifier`.

| Configuration | 2→2 (128 rows) | 4→4 (256 rows) | 8→8 (512 rows) |
|---|---|---|---|
| Upstream p3-air 0.8.0, no change | 59.2 ms | 57.2 ms | 60.0 ms |
| Change 2 only | 11.2 ms | 10.8 ms | 11.0 ms |
| Changes 1 + 2 (shipped) | 2.2 ms | 2.7 ms | 3.1 ms |

- Change 2 alone gives about 5×. It returns the same degrees, so only the cost changes.
- Change 1 gives another 4–5×, because the walk is still most of the verification even
  with the shared memo.
- Both changes stay until upstream offers an equivalent.

## Upstream state (read 2026-12-11)

Versions:
- Latest stable p3-air: 0.8.0, which this workspace uses.
- Pre-releases: 0.9.0-rc.1 and 0.9.0-rc.2 (2026-10-16). They contain breaking changes, so
  migrating to 0.9 is separate work.

`main` has the same cost as 0.8.0:
- The degree code moved to `air/src/symbolic/constraints.rs`.
  `SymbolicExpr::poly_degree` → `degree_with` still builds a new
  `BTreeMap<*const Self, usize>` for each root constraint.
- `uni-stark/src/symbolic.rs` combines the two degrees on purpose as
  `inferred.max(air.max_constraint_degree().unwrap_or(0))`.
  - The `BaseAir::max_constraint_degree` doc says a hint never skips symbolic evaluation,
    and that an undersized hint never lowers the quotient below the inferred bound.
  - The test `undersized_cubic_hint_preserves_quotient_chunks` checks this.
  - So change 1, as written, goes against upstream's design.

No issue or PR covers slow degree inference, a shared memo or a trusted hint. The closest
are:
- [#1878](https://github.com/Plonky3/Plonky3/pull/1878): the trace-size-aware degree
  that introduced `poly_degree`.
- [#2566](https://github.com/Plonky3/Plonky3/pull/2566): counts every transition factor
  in the constraint degree.

## Contribution rules

From [CONTRIBUTING.md](https://github.com/Plonky3/Plonky3/blob/main/CONTRIBUTING.md) and
the README's "Guidance for external contributors":

- **Announce first.** Say what you intend to work on publicly before you start. The
  README points to Telegram (t.me/plonky3) and CONTRIBUTING to Discord `#development`.
- **One purpose per PR.** A PR is a bug fix, a feature or a performance change, and never
  more than one.
- **A performance PR must state:**
  - the single bottleneck it targets;
  - how performance was measured;
  - the machine (CPU, OS, threads);
  - performance before and after.
- **A feature must be agreed first.** Confirm with the team that it is a priority, and
  ship it with a test suite.
- **Bug fixes** must include a test that triggers the original bug.
- **Run `python3 scripts/check.py full` before opening the PR.**
  - It covers nextest, clippy, nightly rustfmt, cargo-sort, cargo-machete, taplo, the
    no_std build (`thumbv7em-none-eabi`), wasm32 and rustdoc broken links.
  - Install with `cargo install cargo-nextest cargo-sort cargo-machete taplo-cli`, plus
    nightly rustfmt.
  - CI does not run for PRs from forks, so the local run is the evidence.
- **Stable Rust only.** PRs that only touch docs are not accepted.
- **Licence.** Apache-2.0/MIT dual licence, no CLA.
- **No changelog entry.** `CHANGELOG.md` is generated at release.
- **Format.** There is no PR template.
  - Titles use conventional commits, for example `perf(air): ...`.
  - Merged perf PRs, such as [#2572](https://github.com/Plonky3/Plonky3/pull/2572), have
    "What changes", "Tests", "Benchmarks" and "Testing" sections.

## Contribution A: shared degree memo (PR)

Title: `perf(air): share the degree memo across constraints`

Plan:

1. Announce it in the channel (message below).
2. Fork Plonky3 and branch from current `main`. Do not branch from 0.8.0.
3. Port change 2 to `air/src/symbolic/constraints.rs`. Pass one memo through every root
   constraint, separately for base and for extension constraints.
   - The memo is keyed by node address.
   - That is sound because every constraint stays alive for the whole walk.
   - Write that down in a comment.
4. Tests: the shared memo gives exactly the degrees of the per-constraint walk. Cover base
   and extension constraints, AIRs with and without periodic columns, and a DAG with
   shared subexpressions.
5. Benchmark: a Criterion bench in `air/`.
   - It uses a synthetic AIR with periodic columns and many constraints over shared
     subexpressions, the shape that triggers the cost.
   - Report before and after with machine specs.
6. Run `python3 scripts/check.py full`.
7. Write the description: bottleneck, change, tests, benchmark (command, machine,
   before/after), and the Orbinum figures above as real-world motivation.
8. Open the PR from the fork's account.

## Contribution B: reuse the inferred quotient degree (proposal first)

This is a feature, so it starts as a discussion (an issue or the channel), not a PR.

Idea:
- The inferred degree depends only on the AIR and the trace length.
- A verifier that checks many proofs of one AIR could compute it once, still by the
  symbolic walk, and reuse it. Two ways to do that:
  - an entry point that accepts a precomputed degree;
  - a verifier object that caches it.
- Upstream keeps its rule that the hint can only raise the degree, and Orbinum gets the
  ~2 ms of change 1 without trusting the declaration.

If upstream accepts B, `orbinum_air::transfer::Verifier` and the unshield verifier keep
the computed degree, and change 1 goes away.

## Message for the channel

> Hi! We use Plonky3 (uni-stark, KoalaBear) for the shielded pool of Orbinum. Verifying
> AIRs with periodic columns and a dense Poseidon MDS spends most of its time inferring the
> constraint degree: `poly_degree` builds a fresh memo per root constraint, so the DAG they
> share is walked once per constraint. Sharing one memo across constraints takes our
> verification from ~60 ms to ~11 ms with identical degrees. Would you welcome a
> `perf(air)` PR for that against main, with a Criterion bench and equality tests?
>
> Related idea, for discussion before any code: since the inferred degree depends only on
> the AIR and the trace length, could uni-stark let a verifier compute it once and reuse
> it? Still inferred, never trusted from the hint. With it our verification drops to
> ~2-3 ms. Happy to open an issue if that's preferred.

## Dropping the patch

Once upstream releases A, and B or an equivalent:

1. Move every Plonky3 dependency to that release, both here and in the node.
2. Remove `patches/p3-air`.
3. Remove the `[patch.crates-io]` entries here and in the node.
4. Re-run `measure_transfer`, `scripts/check.sh`, the pinned proof vectors and the
   node's verifier tests.

## Log

| Date | Step |
|---|---|
| 2026-12-11 | Measurements above; upstream `main` and contribution rules reviewed. |
| 2026-12-11 | Message sent to the Plonky3 channel; awaiting reply. |
