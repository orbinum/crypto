//! `unroll`: every constraint of an AIR on every row of a trace `rows` high, as
//! `Instance`s. The next row of the last row is the first, as in the quotient.
//! Selectors and periodic columns (each repeating with its own period) become the row's
//! constants; a constraint that is zero
//! on a row is left out.
//!
//! The permutation is left free: a constraint that reads a permutation column other
//! than the input lanes (`0..WIDTH`) and the digest's output lanes (`OUT..OUT + DIGEST`)
//! is left out on every row. Those constraints come first in each AIR: `unroll` asserts
//! that they are a prefix and returns how many. Leaving constraints out only weakens the
//! hypotheses, so a claim that holds without them holds with them.
//!
//! `columns`: the main columns an expression reads, each shared node walked once.

use std::collections::{BTreeSet, HashMap};

use orbinum_air::common::{OUT, P2, WIDTH};
use orbinum_primitives::{DIGEST_ELEMS as DIGEST, F};
use p3_air::{
    get_symbolic_constraints, Air, AirLayout, BaseAir, BaseEntry, BaseLeaf, SymbolicAirBuilder,
    SymbolicExpr, SymbolicExpression,
};
use p3_field::PrimeCharacteristicRing;

use super::instance::Instance;
use super::poly::Poly;
use super::var::Var;

pub fn unroll<A>(air: &A, rows: usize) -> (Vec<Instance>, usize)
where
    A: BaseAir<F> + Air<SymbolicAirBuilder<F>>,
{
    let constraints = get_symbolic_constraints::<F, A>(air, AirLayout::from_air(air));
    let periodic = air.periodic_columns();
    assert!(periodic.iter().all(|c| rows.is_multiple_of(c.len())));
    let free = |c: usize| (WIDTH..P2).contains(&c) && !(OUT..OUT + DIGEST).contains(&c);
    let mut memo = HashMap::new();
    let kept: Vec<bool> = constraints
        .iter()
        .map(|e| !columns(e, &mut memo).into_iter().any(free))
        .collect();
    let left_out = kept.iter().take_while(|k| !**k).count();
    assert!(
        kept[left_out..].iter().all(|k| *k),
        "a constraint after the permutation's reads its internal columns"
    );
    let mut out = Vec::new();
    for (i, e) in constraints.iter().enumerate().skip(left_out) {
        for row in 0..rows {
            let mut factors = Vec::new();
            factor(e, row, rows, &periodic, &mut factors);
            if factors.iter().any(|f| f.as_constant() == Some(F::ZERO)) {
                continue;
            }
            factors.retain(|f| f.as_constant().is_none());
            assert!(
                !factors.is_empty(),
                "constraint {i} is a nonzero constant on row {row}"
            );
            out.push(Instance {
                constraint: i,
                row,
                factors,
            });
        }
    }
    (out, left_out)
}

fn factor(
    e: &SymbolicExpression<F>,
    row: usize,
    rows: usize,
    periodic: &[Vec<F>],
    out: &mut Vec<Poly>,
) {
    match e {
        SymbolicExpr::Mul { x, y, .. } => {
            factor(x, row, rows, periodic, out);
            factor(y, row, rows, periodic, out);
        }
        _ => out.push(poly(e, row, rows, periodic)),
    }
}

fn poly(e: &SymbolicExpression<F>, row: usize, rows: usize, periodic: &[Vec<F>]) -> Poly {
    match e {
        SymbolicExpr::Leaf(leaf) => match leaf {
            BaseLeaf::Variable(v) => match v.entry {
                BaseEntry::Main { offset } => Poly::var(Var::Cell {
                    row: (row + offset) % rows,
                    col: v.index,
                }),
                BaseEntry::Public => Poly::var(Var::Pv(v.index)),
                BaseEntry::Periodic => {
                    let col = &periodic[v.index];
                    Poly::constant(col[row % col.len()])
                }
                BaseEntry::Preprocessed { .. } => panic!("no AIR has preprocessed columns"),
            },
            BaseLeaf::IsFirstRow => Poly::constant(F::from_bool(row == 0)),
            BaseLeaf::IsLastRow => Poly::constant(F::from_bool(row == rows - 1)),
            BaseLeaf::IsTransition => Poly::constant(F::from_bool(row != rows - 1)),
            BaseLeaf::Constant(c) => Poly::constant(*c),
        },
        SymbolicExpr::Add { x, y, .. } => {
            poly(x, row, rows, periodic).add(&poly(y, row, rows, periodic))
        }
        SymbolicExpr::Sub { x, y, .. } => {
            poly(x, row, rows, periodic).sub(&poly(y, row, rows, periodic))
        }
        SymbolicExpr::Neg { x, .. } => poly(x, row, rows, periodic).neg(),
        SymbolicExpr::Mul { x, y, .. } => {
            let a = poly(x, row, rows, periodic);
            if a.as_constant() == Some(F::ZERO) {
                return a;
            }
            a.mul(&poly(y, row, rows, periodic))
        }
    }
}

pub fn columns(
    e: &SymbolicExpression<F>,
    memo: &mut HashMap<usize, BTreeSet<usize>>,
) -> BTreeSet<usize> {
    let key = e as *const _ as usize;
    if let Some(c) = memo.get(&key) {
        return c.clone();
    }
    let c = match e {
        SymbolicExpr::Leaf(BaseLeaf::Variable(v)) => match v.entry {
            BaseEntry::Main { .. } => BTreeSet::from([v.index]),
            _ => BTreeSet::new(),
        },
        SymbolicExpr::Leaf(_) => BTreeSet::new(),
        SymbolicExpr::Add { x, y, .. }
        | SymbolicExpr::Sub { x, y, .. }
        | SymbolicExpr::Mul { x, y, .. } => {
            let mut c = columns(x, memo);
            c.extend(columns(y, memo));
            c
        }
        SymbolicExpr::Neg { x, .. } => columns(x, memo),
    };
    memo.insert(key, c.clone());
    c
}
