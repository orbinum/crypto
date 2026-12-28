//! `Claims`: a specification checked against an encoded AIR. `cell` and `pv` name a
//! trace cell or public value as the encoding resolved it. `assume` adds what the
//! verifier guarantees outside the AIR (public limbs built from a `u128`); `claim` adds
//! what must hold on every accepted trace; `control` what must not, so a check that
//! answers `unsat` to everything is caught. `honest` fixes every variable to an honest
//! trace's value: the hypotheses must hold on it, so the encoding has not ruled out a
//! trace the AIR accepts (and every merge must agree with it).
//!
//! `run` checks each honest trace, then each claim and control apart. A claim is first
//! tried with the hypotheses near it (those reached from its variables in `DEPTHS`
//! steps, `STEP_MS` each): `unsat` with fewer hypotheses is `unsat` with all of them,
//! and the solver is not lost among constraints the claim does not need. Then, and for a
//! control, with every hypothesis connected to it (the others cannot change its
//! answer). A claim holds when the answer is `unsat`; a control fails when it is `sat`.
//! `Verdict`: one check's name, expected and actual answer, how many hypotheses the last
//! try had, and the time. With `SMT_DUMP` set to a directory, each script is written
//! there before it runs, named after the check and its number of hypotheses.

use std::collections::{BTreeSet, HashMap};
use std::time::{Duration, Instant};

use orbinum_primitives::F;
use p3_field::PrimeField32;

use super::cvc5::solve;
use super::encoded::Encoded;
use super::expr::Expr;
use super::term::{num, P};
use super::var::Var;

pub struct Claims<'a> {
    enc: &'a Encoded,
    assumed: Vec<Expr>,
    checks: Vec<(String, Expr, &'static str)>,
    honest: Vec<(String, String)>,
    component: HashMap<Var, Var>,
    by_var: HashMap<Var, Vec<usize>>,
}

#[derive(Debug)]
pub struct Verdict {
    pub name: String,
    pub expected: &'static str,
    pub answer: String,
    pub hypotheses: usize,
    pub time: Duration,
}

impl<'a> Claims<'a> {
    pub fn new(enc: &'a Encoded) -> Self {
        let mut parent: HashMap<Var, Var> = HashMap::new();
        fn find(p: &HashMap<Var, Var>, mut v: Var) -> Var {
            while let Some(&u) = p.get(&v) {
                v = u;
            }
            v
        }
        for h in &enc.hypotheses {
            let mut it = h.vars.iter();
            if let Some(&first) = it.next() {
                let r = find(&parent, first);
                for &v in it {
                    let s = find(&parent, v);
                    if s != r {
                        parent.insert(s, r);
                    }
                }
            }
        }
        let vars: BTreeSet<Var> = enc.hypotheses.iter().flat_map(|h| h.vars.clone()).collect();
        let component = vars.into_iter().map(|v| (v, find(&parent, v))).collect();
        let mut by_var: HashMap<Var, Vec<usize>> = HashMap::new();
        for (i, h) in enc.hypotheses.iter().enumerate() {
            for &v in &h.vars {
                by_var.entry(v).or_default().push(i);
            }
        }
        Self {
            enc,
            assumed: vec![],
            checks: vec![],
            honest: vec![],
            component,
            by_var,
        }
    }

    pub fn cell(&self, row: usize, col: usize) -> Expr {
        self.var(Var::Cell { row, col })
    }

    pub fn pv(&self, i: usize) -> Expr {
        self.var(Var::Pv(i))
    }

    fn var(&self, v: Var) -> Expr {
        match self.enc.merge.value(v) {
            Some(c) => Expr::num(c.as_canonical_u32() as i128),
            None => {
                let r = self.enc.merge.find(v);
                Expr {
                    smt: r.name(),
                    vars: BTreeSet::from([r]),
                }
            }
        }
    }

    pub fn assume(&mut self, e: Expr) {
        self.assumed.push(e);
    }

    pub fn claim(&mut self, name: impl Into<String>, e: Expr) {
        self.checks.push((name.into(), e, "unsat"));
    }

    pub fn control(&mut self, name: impl Into<String>, e: Expr) {
        self.checks.push((name.into(), e, "sat"));
    }

    pub fn honest(&mut self, name: impl Into<String>, value: impl Fn(Var) -> F) {
        let m = &self.enc.merge;
        for v in m.settled() {
            let want = m.value(v).unwrap_or_else(|| value(m.find(v)));
            assert_eq!(
                value(v),
                want,
                "the honest trace breaks the merge of {}",
                v.name()
            );
        }
        let vars: BTreeSet<Var> = self
            .enc
            .hypotheses
            .iter()
            .flat_map(|h| h.vars.clone())
            .collect();
        let mut s = String::from("(set-logic QF_LIA)\n");
        for v in &vars {
            s += &format!(
                "(declare-const {0} Int)\n(assert (= {0} {1}))\n",
                v.name(),
                value(*v).as_canonical_u32()
            );
        }
        for h in &self.enc.hypotheses {
            for k in &h.fresh {
                s += &format!(
                    "(declare-const {0} Int)\n(assert (<= {1} {0} {2}))\n",
                    k.name,
                    num(k.lo),
                    num(k.hi)
                );
            }
            s += &format!("(assert {})\n", h.smt);
        }
        self.honest.push((name.into(), s + "(check-sat)\n"));
    }

    fn near(&self, goal: &Expr, depth: usize) -> BTreeSet<usize> {
        let mut picked = BTreeSet::new();
        let mut seen: BTreeSet<Var> = goal.vars.clone();
        seen.extend(self.assumed.iter().flat_map(|e| e.vars.iter().copied()));
        let mut frontier: Vec<Var> = seen.iter().copied().collect();
        for _ in 0..depth {
            let mut next = vec![];
            for v in &frontier {
                for &h in self.by_var.get(v).into_iter().flatten() {
                    if picked.insert(h) {
                        for &u in &self.enc.hypotheses[h].vars {
                            if seen.insert(u) {
                                next.push(u);
                            }
                        }
                    }
                }
            }
            if next.is_empty() {
                break;
            }
            frontier = next;
        }
        picked
    }

    fn connected(&self, goal: &Expr) -> BTreeSet<usize> {
        let roots: BTreeSet<Var> = goal
            .vars
            .iter()
            .chain(self.assumed.iter().flat_map(|e| e.vars.iter()))
            .filter_map(|v| self.component.get(v).copied())
            .collect();
        (0..self.enc.hypotheses.len())
            .filter(|&h| {
                self.enc.hypotheses[h]
                    .vars
                    .iter()
                    .next()
                    .is_some_and(|v| roots.contains(&self.component[v]))
            })
            .collect()
    }

    fn script(&self, goal: &Expr, picked: &BTreeSet<usize>) -> String {
        let mut vars: BTreeSet<Var> = goal.vars.clone();
        vars.extend(self.assumed.iter().flat_map(|e| e.vars.iter().copied()));
        vars.extend(
            picked
                .iter()
                .flat_map(|&h| self.enc.hypotheses[h].vars.iter().copied()),
        );
        let mut s = String::from("(set-logic QF_LIA)\n");
        for v in &vars {
            s += &format!(
                "(declare-const {0} Int)\n(assert (<= 0 {0} {1}))\n",
                v.name(),
                P - 1
            );
        }
        for &h in picked {
            let h = &self.enc.hypotheses[h];
            for k in &h.fresh {
                s += &format!(
                    "(declare-const {0} Int)\n(assert (<= {1} {0} {2}))\n",
                    k.name,
                    num(k.lo),
                    num(k.hi)
                );
            }
            s += &format!("(assert {})\n", h.smt);
        }
        for a in &self.assumed {
            s += &format!("(assert {})\n", a.smt);
        }
        s += &format!("(assert {})\n", goal.not().smt);
        s + "(check-sat)\n"
    }

    fn attempt(&self, name: &str, goal: &Expr, expected: &'static str) -> Verdict {
        let t = Instant::now();
        let full = self.connected(goal);
        let mut tries: Vec<(BTreeSet<usize>, Option<u64>)> = vec![];
        if expected == "unsat" {
            for depth in DEPTHS {
                let near = self.near(goal, depth);
                if near.len() < full.len() && tries.last().is_none_or(|(p, _)| p.len() < near.len())
                {
                    tries.push((near, Some(STEP_MS)));
                }
            }
        }
        tries.push((full, None));
        let mut answer = String::new();
        let mut used = 0;
        for (picked, limit) in &tries {
            let script = self.script(goal, picked);
            dump(&format!("{name} {}", picked.len()), &script);
            answer = solve(&script, *limit);
            used = picked.len();
            if answer == expected {
                break;
            }
        }
        Verdict {
            name: name.into(),
            expected,
            answer,
            hypotheses: used,
            time: t.elapsed(),
        }
    }

    pub fn run(&self) -> Vec<Verdict> {
        let jobs = self.honest.len() + self.checks.len();
        let mut out: Vec<Option<Verdict>> = (0..jobs).map(|_| None).collect();
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(4));
        for chunk in (0..jobs).collect::<Vec<_>>().chunks(threads) {
            std::thread::scope(|sc| {
                let handles: Vec<_> = chunk
                    .iter()
                    .map(|&i| {
                        sc.spawn(move || {
                            if let Some((name, script)) = self.honest.get(i) {
                                let t = Instant::now();
                                dump(name, script);
                                let answer = solve(script, None);
                                let hypotheses = self.enc.hypotheses.len();
                                (
                                    i,
                                    Verdict {
                                        name: name.clone(),
                                        expected: "sat",
                                        answer,
                                        hypotheses,
                                        time: t.elapsed(),
                                    },
                                )
                            } else {
                                let (name, goal, expected) = &self.checks[i - self.honest.len()];
                                (i, self.attempt(name, goal, expected))
                            }
                        })
                    })
                    .collect();
                for h in handles {
                    let (i, v) = h.join().unwrap();
                    out[i] = Some(v);
                }
            });
        }
        out.into_iter().map(Option::unwrap).collect()
    }
}

const DEPTHS: [usize; 6] = [1, 2, 3, 4, 6, 8];
const STEP_MS: u64 = 20_000;

fn dump(name: &str, script: &str) {
    if let Ok(dir) = std::env::var("SMT_DUMP") {
        let file = name.replace(|c: char| !c.is_ascii_alphanumeric(), "_");
        std::fs::write(format!("{dir}/{file}.smt2"), script).unwrap();
    }
}
