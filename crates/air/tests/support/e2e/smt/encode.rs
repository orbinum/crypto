//! `encode`: unrolled constraints as linear integer arithmetic, each variable in
//! [0, p) and each constraint "a multiple of p".
//!
//! 1. `Merge` settles `x = y` and `a·x + c = 0` until nothing changes, and every
//!    constraint is rewritten over the representatives.
//! 2. A constraint whose factors are all `a·x + c` in one variable gives that
//!    variable its roots (`domains`): a bit {0, 1}, a carry {0, 1, 2}. Its
//!    hypothesis bounds it by its least and greatest root too, so the solver's linear
//!    relaxation sees them.
//! 3. Each remaining constraint is encoded exactly when every factor is linear once
//!    split on the known variables: `x = r ⇒ (the factor with x = r)` for each root r.
//!    One factor is one formula, several a disjunction (`exact`).
//! 4. Otherwise, with one factor `L + v·Q` (every nonlinear monomial divisible by
//!    `v`, `L` and `Q` linear), it gives what it implies, `Q ≡ 0 ⇒ L ≡ 0`
//!    (`weakened`): the nonzero flag's `NZ = z·INV` is "z = 0 gives NZ = 0".
//! 5. Anything else is `dropped`.
//!
//! A hypothesis repeated on several rows (registers constant, so the same formula) is
//! kept once: its fresh multipliers are named within it (`q`) until then, and only a
//! kept one's get global names (`k`). Every step keeps or weakens a constraint, never strengthens one: a claim the
//! encoding proves holds on every trace the AIR accepts.

use std::collections::{BTreeSet, HashMap, HashSet};

use orbinum_primitives::F;
use p3_field::{PrimeCharacteristicRing, PrimeField32};

use super::encoded::{Encoded, Hypothesis};
use super::instance::Instance;
use super::merge::Merge;
use super::poly::Poly;
use super::term::{closed_zero, of, root, zero, Fresh};
use super::var::Var;

pub fn encode(instances: Vec<Instance>) -> Encoded {
    let mut merge = Merge::default();
    let mut live = instances;
    loop {
        let mut changed = false;
        for inst in &live {
            if let [f] = inst.factors.as_slice() {
                changed |= settle(&mut merge, f);
            }
        }
        live = live
            .into_iter()
            .filter_map(|i| rewrite(i, &merge))
            .collect();
        if !changed {
            break;
        }
    }

    let mut domains: HashMap<Var, Vec<F>> = HashMap::new();
    for inst in &live {
        if let Some((x, roots)) = roots_of(&inst.factors) {
            let d = domains.entry(x).or_insert_with(|| roots.clone());
            d.retain(|r| roots.contains(r));
        }
    }

    let mut out = Encoded {
        merge,
        hypotheses: vec![],
        exact: 0,
        weakened: 0,
        dropped: vec![],
    };
    let mut next = 0;
    let mut seen = HashSet::new();
    for inst in live {
        if let Some((x, _)) = roots_of(&inst.factors) {
            let d = &domains[&x];
            let alts = d
                .iter()
                .map(|r| format!("(= {} {})", x.name(), r.as_canonical_u32()))
                .collect();
            let mut h = Hypothesis::any(alts, BTreeSet::from([x]), vec![]);
            h.smt = format!(
                "(and (<= {} {} {}) {})",
                d[0].as_canonical_u32(),
                x.name(),
                d[d.len() - 1].as_canonical_u32(),
                h.smt
            );
            if seen.insert(h.smt.clone()) {
                out.hypotheses.push(h);
            }
            out.exact += 1;
            continue;
        }
        let mut f = Formula::default();
        let mut local = 0;
        let alts: Option<Vec<String>> = inst
            .factors
            .iter()
            .map(|p| f.split(p, &domains, &mut local))
            .collect();
        if let Some(alts) = alts {
            let mut h = Hypothesis::any(alts, f.vars, f.fresh);
            if seen.insert(h.smt.clone()) {
                for k in &mut h.fresh {
                    let name = format!("k{next}");
                    next += 1;
                    h.smt = h
                        .smt
                        .replace(&format!(" {})", k.name), &format!(" {name})"));
                    k.name = name;
                }
                out.hypotheses.push(h);
            }
            out.exact += 1;
        } else if let Some(h) = weaken(&inst.factors, &domains) {
            if seen.insert(h.smt.clone()) {
                out.hypotheses.push(h);
            }
            out.weakened += 1;
        } else {
            out.dropped.push((inst.constraint, inst.row));
        }
    }
    out
}

#[derive(Default)]
struct Formula {
    vars: BTreeSet<Var>,
    fresh: Vec<Fresh>,
}

impl Formula {
    fn split(
        &mut self,
        p: &Poly,
        domains: &HashMap<Var, Vec<F>>,
        next: &mut usize,
    ) -> Option<String> {
        if let Some(t) = of(p, domains) {
            let (s, k) = zero(&t, next);
            self.vars.extend(t.vars);
            self.fresh.extend(k);
            return Some(s);
        }
        let x =
            p.0.keys()
                .filter(|m| m.len() > 1)
                .flatten()
                .find(|v| domains.contains_key(v))
                .copied()?;
        self.vars.insert(x);
        let mut cases = Vec::new();
        for &r in &domains[&x] {
            let q = p.substitute(&|v| {
                if v == x {
                    Poly::constant(r)
                } else {
                    Poly::var(v)
                }
            });
            let body = match q.as_constant() {
                Some(c) if c == F::ZERO => "true".to_string(),
                Some(_) => "false".to_string(),
                None => self.split(&q, domains, next)?,
            };
            cases.push(format!(
                "(=> (= {} {}) {body})",
                x.name(),
                r.as_canonical_u32()
            ));
        }
        Some(format!("(and {})", cases.join(" ")))
    }
}

fn settle(merge: &mut Merge, f: &Poly) -> bool {
    if f.degree() != 1 {
        return false;
    }
    let c = f.0.get(&vec![]).copied().unwrap_or(F::ZERO);
    let lin: Vec<(Var, F)> =
        f.0.iter()
            .filter(|(m, _)| m.len() == 1)
            .map(|(m, &a)| (m[0], a))
            .collect();
    match lin.as_slice() {
        [(x, a)] => merge.fix(*x, root(*a, c)),
        [(x, a), (y, b)] if c == F::ZERO && *a == -*b => merge.union(*x, *y),
        _ => false,
    }
}

fn rewrite(mut inst: Instance, merge: &Merge) -> Option<Instance> {
    let mut factors = Vec::with_capacity(inst.factors.len());
    for f in &inst.factors {
        let g = f.substitute(&|v| merge.resolve(v));
        match g.as_constant() {
            Some(c) if c == F::ZERO => return None,
            Some(_) => {}
            None => factors.push(g),
        }
    }
    assert!(
        !factors.is_empty(),
        "constraint {} has no solution on row {}",
        inst.constraint,
        inst.row
    );
    inst.factors = factors;
    Some(inst)
}

fn roots_of(factors: &[Poly]) -> Option<(Var, Vec<F>)> {
    if factors.len() < 2 {
        return None;
    }
    let mut x = None;
    let mut roots = Vec::new();
    for f in factors {
        let vars = f.vars();
        if f.degree() != 1 || vars.len() != 1 {
            return None;
        }
        let v = *vars.iter().next().unwrap();
        if x.is_some_and(|x| x != v) {
            return None;
        }
        x = Some(v);
        let a = f.0[&vec![v]];
        let c = f.0.get(&vec![]).copied().unwrap_or(F::ZERO);
        roots.push(root(a, c));
    }
    roots.sort_by_key(|r| r.as_canonical_u32());
    roots.dedup();
    Some((x?, roots))
}

fn weaken(factors: &[Poly], domains: &HashMap<Var, Vec<F>>) -> Option<Hypothesis> {
    let [f] = factors else { return None };
    let nonlinear: Vec<&Vec<Var>> = f.0.keys().filter(|m| m.len() > 1).collect();
    let v = *nonlinear
        .first()?
        .iter()
        .find(|v| nonlinear.iter().all(|m| m.contains(*v)))?;
    let mut l = Poly::default();
    let mut q = Poly::default();
    for (m, &c) in &f.0 {
        if let Some(at) = m.iter().position(|x| *x == v) {
            let mut rest = m.clone();
            rest.remove(at);
            q.0.insert(rest, c);
        } else {
            l.0.insert(m.clone(), c);
        }
    }
    let (lt, qt) = (of(&l, domains)?, of(&q, domains)?);
    Some(Hypothesis {
        smt: format!("(=> {} {})", closed_zero(&qt), closed_zero(&lt)),
        vars: lt.vars.union(&qt.vars).copied().collect(),
        fresh: vec![],
    })
}
