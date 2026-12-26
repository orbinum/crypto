//! `Encoded`: what `encode` gives: the merged variables, the hypotheses, and how
//! many constraints were encoded exactly, weakened, or dropped (constraint, row).
//! `Hypothesis`: one assertion, the variables it reads and the fresh multipliers it
//! declares; `any`: the disjunction of its alternatives.

use std::collections::BTreeSet;

use super::merge::Merge;
use super::term::Fresh;
use super::var::Var;

pub struct Encoded {
    pub merge: Merge,
    pub hypotheses: Vec<Hypothesis>,
    pub exact: usize,
    pub weakened: usize,
    pub dropped: Vec<(usize, usize)>,
}

pub struct Hypothesis {
    pub smt: String,
    pub vars: BTreeSet<Var>,
    pub fresh: Vec<Fresh>,
}

impl Hypothesis {
    pub fn any(alts: Vec<String>, vars: BTreeSet<Var>, fresh: Vec<Fresh>) -> Self {
        let smt = if alts.len() == 1 {
            alts.into_iter().next().unwrap()
        } else {
            format!("(or {})", alts.join(" "))
        };
        Self { smt, vars, fresh }
    }
}
