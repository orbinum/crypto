//! `attack`: add `d` to the `start` cells of an honest trace, require some
//! constraint of `ks` to fail, then repair every other failure one at a time, the
//! earliest row first. `Some(changed)` when only constraints of `ks` still fail,
//! `changed` saying whether the public values moved; `None` when a failure cannot
//! be repaired, when `budget` steps run out, or when nothing fails at all. The
//! probe is restored either way.
//!
//! A repair solves the target constraint for one cell it reads, or for that cell's
//! whole run of equal values, as a linear equation (`v − e0 / a`); each cell is
//! repaired at most once. A repair is refused if the target still fails or if it
//! leaves a failure whose cells are all fixed. In order (`greedy` false) the first
//! repair that leaves no failure on an earlier row wins; greedy, the one leaving
//! the fewest failures. With no linear repair, `binary_move` rewrites bits.
//! Targets: within the earliest failing row, a failure with one free cell first,
//! then by constraint index, the order the AIR computes a row in.

use std::collections::{BTreeSet, HashMap, HashSet};

use orbinum_primitives::F;
use p3_field::{Field, PrimeCharacteristicRing};

use super::binary_move::binary_move;
use super::probe::{Cell, Fail, Probe, Probed};
use super::reads::delta;

pub fn attack<A: Probed>(
    p: &mut Probe<A>,
    reads: &HashMap<Fail, Vec<Cell>>,
    ks: &BTreeSet<usize>,
    start: &[Cell],
    d: i64,
    greedy: bool,
    budget: &mut usize,
) -> Option<bool> {
    let saved_t = p.t.values.clone();
    let saved_pv = p.pv.clone();
    let outcome = repair(p, reads, ks, start, d, greedy, budget).map(|()| p.pv != saved_pv);
    p.t.values = saved_t;
    p.pv = saved_pv;
    outcome
}

fn repair<A: Probed>(
    p: &mut Probe<A>,
    reads: &HashMap<Fail, Vec<Cell>>,
    ks: &BTreeSet<usize>,
    start: &[Cell],
    d: i64,
    greedy: bool,
    budget: &mut usize,
) -> Option<()> {
    let v0 = p.get(start[0]);
    p.set_all(start, v0 + delta(d));
    let mut fails = BTreeSet::new();
    p.refresh(&mut fails, start);
    if !fails.iter().any(|&(_, j)| ks.contains(&j)) {
        return None;
    }
    let mut fixed: HashSet<Cell> = start.iter().copied().collect();
    loop {
        *budget = budget.checked_sub(1)?;
        let free = |f: &Fail| {
            reads
                .get(f)
                .map_or(0, |cs| cs.iter().filter(|c| !fixed.contains(c)).count())
        };
        let row = fails.iter().find(|&&(_, j)| !ks.contains(&j)).map(|f| f.0);
        let pick = row.and_then(|row| {
            fails
                .iter()
                .filter(|&&(r, j)| r == row && !ks.contains(&j))
                .min_by_key(|f| (free(f) > 1, f.1))
        });
        let Some(&tg) = pick else {
            return (!fails.is_empty()).then_some(());
        };
        let mut best: Option<(usize, Vec<Cell>, F, BTreeSet<Fail>)> = None;
        'moves: for &y in reads.get(&tg).map(|v| v.as_slice()).unwrap_or(&[]) {
            if fixed.contains(&y) {
                continue;
            }
            let run = p.run_of(y);
            let moves = if run.len() > 1 {
                vec![vec![y], run]
            } else {
                vec![vec![y]]
            };
            for mv in moves {
                if mv.iter().any(|c| fixed.contains(c)) {
                    continue;
                }
                let v = p.get(y);
                let e0 = p.values(tg.0)[tg.1];
                p.set_all(&mv, v + F::ONE);
                let a = p.values(tg.0)[tg.1] - e0;
                if a == F::ZERO {
                    p.set_all(&mv, v);
                    continue;
                }
                let nv = v - e0 * a.inverse();
                p.set_all(&mv, nv);
                let mut next = fails.clone();
                p.refresh(&mut next, &mv);
                p.set_all(&mv, v);
                if next.contains(&tg) {
                    continue;
                }
                let dead_end = next.iter().any(|f| {
                    !ks.contains(&f.1)
                        && reads
                            .get(f)
                            .is_none_or(|cs| cs.iter().all(|c| fixed.contains(c) || mv.contains(c)))
                });
                if dead_end {
                    continue;
                }
                if greedy {
                    let score = next.iter().filter(|&&(_, j)| !ks.contains(&j)).count();
                    if best.as_ref().is_none_or(|b| score < b.0) {
                        best = Some((score, mv, nv, next));
                    }
                } else if next
                    .iter()
                    .find(|&&(_, j)| !ks.contains(&j))
                    .is_none_or(|&f| f.0 >= tg.0)
                {
                    best = Some((0, mv, nv, next));
                    break 'moves;
                }
            }
        }
        if let Some((_, mv, nv, next)) = best {
            p.set_all(&mv, nv);
            fails = next;
            fixed.extend(mv);
        } else {
            let (bits, next) = binary_move(p, reads, &fixed, &fails, tg, ks)?;
            fails = next;
            fixed.extend(bits);
        }
    }
}
