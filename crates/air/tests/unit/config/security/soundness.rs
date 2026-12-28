//! `security`: the unshield AIR under `PARAMS` proves at least `MIN_PROVEN_BITS` and
//! conjectures at least as many; a taller trace, with the same settings, loses
//! proven bits.
//!
//! `the_recalculation_describes_every_air`: `scripts/soundness.py` recomputes the
//! proven bits from the papers, apart from `p3-security`. Its table must describe the
//! AIRs as they are: per AIR, the witness height, the number of constraints and the
//! bits `security` reports. A changed AIR fails here until the script is updated.

use orbinum_air::config::{security, MIN_PROVEN_BITS, PARAMS};
use orbinum_air::transfer::{Shape, TransferAir};
use orbinum_air::unshield::{UnshieldAir, TRACE_ROWS};
use orbinum_primitives::F;
use p3_air::{get_symbolic_constraints, AirLayout};

#[test]
fn the_unshield_reaches_the_proven_floor_and_conjectures_more() {
    let bits = security(
        &UnshieldAir::new(),
        &PARAMS,
        TRACE_ROWS.trailing_zeros() as usize,
    );
    assert!(bits.proven >= MIN_PROVEN_BITS, "{bits:?}");
    assert!(bits.conjectured >= bits.proven, "{bits:?}");
}

#[test]
fn a_taller_trace_loses_proven_bits() {
    let air = UnshieldAir::new();
    let log = TRACE_ROWS.trailing_zeros() as usize;
    let at = security(&air, &PARAMS, log);
    let taller = security(&air, &PARAMS, log + 6);
    assert!(taller.proven < at.proven, "{taller:?} vs {at:?}");
}

const SCRIPT: &str = include_str!("../../../../../../scripts/soundness.py");

struct Row {
    name: String,
    log_rows: usize,
    constraints: usize,
    proven: usize,
}

fn table() -> Vec<Row> {
    SCRIPT
        .lines()
        .skip_while(|l| !l.starts_with("AIRS = ["))
        .skip(1)
        .take_while(|l| l.trim_start().starts_with("(\""))
        .map(|l| {
            let name = l.split('"').nth(1).unwrap().to_string();
            let nums: Vec<usize> = l
                .split(|c: char| !c.is_ascii_digit())
                .filter(|s| !s.is_empty())
                .map(|s| s.parse().unwrap())
                .collect();
            let n = nums.len();
            Row {
                name,
                log_rows: nums[n - 5],
                constraints: nums[n - 4],
                proven: nums[n - 1],
            }
        })
        .collect()
}

fn check<A>(row: &Row, air: &A, log_rows: usize)
where
    A: p3_air::Air<p3_air::SymbolicAirBuilder<F>>
        + p3_air::Air<p3_air::SymbolicAirBuilder<F, orbinum_air::config::Challenge>>
        + p3_air::BaseAir<F>,
{
    let constraints = get_symbolic_constraints::<F, _>(air, AirLayout::from_air::<F>(air)).len();
    let proven = security(air, &PARAMS, log_rows).proven;
    assert_eq!(
        (row.log_rows, row.constraints, row.proven),
        (log_rows, constraints, proven),
        "{}",
        row.name
    );
}

#[test]
fn the_recalculation_describes_every_air() {
    let rows = table();
    assert_eq!(rows.len(), 2 + Shape::ALL.len());
    let log = TRACE_ROWS.trailing_zeros() as usize;
    check(&rows[0], &UnshieldAir::new(), log);
    check(&rows[1], &UnshieldAir::call(), log);
    for (row, shape) in rows[2..].iter().zip(Shape::ALL) {
        check(
            row,
            &TransferAir::new(shape),
            shape.rows().trailing_zeros() as usize,
        );
    }
}
