//! `find_attack`: an `attack` on the constraints `ks` that changes the public
//! values, or `None` once `BUDGET` repair steps are spent.
//!
//! Three passes. First, from the `NEAR` active rows nearest the public values,
//! every start (`starts`) with every change of `DELTAS`, in order. Then `SPREAD`
//! rows spaced over the rest, whole-run starts only: the rounds of one permutation
//! repeat, so a few rows stand for all. Last, the first `GREEDY` near starts again,
//! greedily.
//!
//! `starts` on row `r` of constraint `k`: the cells `k` is the first reader of
//! (the cells it defines), the last first, then a few other cells it reads, each
//! alone (`singles`) and as the part of its run of equal values from the cell
//! onwards and up to it, so a constant register can change from any row.

use std::collections::BTreeSet;

use super::attack::attack;
use super::context::Context;
use super::probe::{Cell, Probe, Probed};
use super::reads::DELTAS;

const BUDGET: usize = 400_000;
const NEAR: usize = 4;
const SPREAD: usize = 12;
const GREEDY: usize = 12;
const OTHERS: usize = 6;

pub fn find_attack<A: Probed>(p: &mut Probe<A>, cx: &Context, ks: &BTreeSet<usize>) -> bool {
    let mut budget = BUDGET;
    let mut near = Vec::new();
    for &k in ks {
        for &r in cx.active[&k].iter().take(NEAR) {
            for s in starts(p, cx, k, r, true) {
                if !near.contains(&s) {
                    near.push(s);
                }
            }
        }
    }
    let mut tries: Vec<(Vec<Cell>, i64, bool)> = Vec::new();
    for d in DELTAS {
        tries.extend(near.iter().map(|s| (s.clone(), d, false)));
    }
    for &k in ks {
        let rest = &cx.active[&k][cx.active[&k].len().min(NEAR)..];
        let stride = rest.len().div_ceil(SPREAD).max(1);
        for &r in rest.iter().step_by(stride) {
            for s in starts(p, cx, k, r, false) {
                tries.extend(DELTAS.iter().map(|&d| (s.clone(), d, false)));
            }
        }
    }
    for s in near.iter().take(GREEDY) {
        tries.extend(DELTAS.iter().map(|&d| (s.clone(), d, true)));
    }
    tries.into_iter().any(|(s, d, greedy)| {
        budget > 0 && attack(p, &cx.reads, ks, &s, d, greedy, &mut budget) == Some(true)
    })
}

fn starts<A: Probed>(
    p: &Probe<A>,
    cx: &Context,
    k: usize,
    r: usize,
    singles: bool,
) -> Vec<Vec<Cell>> {
    let cands = &cx.reads[&(r, k)];
    let defines = |c: &Cell| cx.first.get(c) == Some(&(r, k));
    let mut order: Vec<Cell> = cands.iter().copied().filter(defines).rev().collect();
    order.extend(cands.iter().copied().filter(|c| !defines(c)).take(OTHERS));
    let mut out: Vec<Vec<Cell>> = Vec::new();
    if singles {
        out.extend(order.iter().map(|&c| vec![c]));
    }
    for &c in &order {
        let run = p.run_of(c);
        if run.len() < 2 {
            continue;
        }
        let row = p.row_of(c);
        let from: Vec<Cell> = run
            .iter()
            .copied()
            .filter(|&x| p.row_of(x) >= row)
            .collect();
        let upto: Vec<Cell> = run
            .iter()
            .copied()
            .filter(|&x| p.row_of(x) <= row)
            .collect();
        for part in [from, upto] {
            if part.len() > 1 && !out.contains(&part) {
                out.push(part);
            }
        }
    }
    out
}
