//! `Term`: a linear polynomial as an integer SMT-LIB term, with the bounds it takes
//! when every variable lies in [0, p), or within its roots when `domains` knows them,
//! and the variables it reads (`of`; `None` when the polynomial is not linear). Coefficients are taken in (−p/2, p/2), so a `Term` equals
//! its polynomial modulo p.
//!
//! `zero`: "the term is a multiple of p", with the fresh multiplier it needs, named
//! `q` and numbered from `next` within its constraint, and bounded by the term's own
//! bounds (`Fresh`). `closed_zero`: the same
//! with no fresh variable, as the few multiples the bounds allow, for an antecedent.
//! `P`: the modulus. `sym`, `num`: a field element as that integer and its SMT-LIB
//! numeral. `root`: the root of `a·x + c`.

use std::collections::{BTreeSet, HashMap};

use orbinum_primitives::F;
use p3_field::{Field, PrimeCharacteristicRing, PrimeField32};

use super::poly::Poly;
use super::var::Var;

pub const P: i128 = F::ORDER_U32 as i128;

pub struct Term {
    pub smt: String,
    pub lo: i128,
    pub hi: i128,
    pub vars: BTreeSet<Var>,
}

pub struct Fresh {
    pub name: String,
    pub lo: i128,
    pub hi: i128,
}

pub fn sym(c: F) -> i128 {
    let v = c.as_canonical_u32() as i128;
    if v > P / 2 {
        v - P
    } else {
        v
    }
}

pub fn num(v: i128) -> String {
    if v < 0 {
        format!("(- {})", -v)
    } else {
        v.to_string()
    }
}

fn constant(c: F) -> Term {
    let v = sym(c);
    Term {
        smt: num(v),
        lo: v,
        hi: v,
        vars: BTreeSet::new(),
    }
}

fn monomial(c: F, vars: &[Var], domains: &HashMap<Var, Vec<F>>) -> Option<Term> {
    match vars {
        [] => Some(constant(c)),
        [x] => {
            let a = sym(c);
            let top = domains.get(x).map_or(P - 1, |d| {
                d.iter()
                    .map(|r| r.as_canonical_u32() as i128)
                    .max()
                    .unwrap()
            });
            let ends = [0, a * top];
            Some(Term {
                smt: format!("(* {} {})", num(a), x.name()),
                lo: *ends.iter().min().unwrap(),
                hi: *ends.iter().max().unwrap(),
                vars: BTreeSet::from([*x]),
            })
        }
        _ => None,
    }
}

pub fn of(p: &Poly, domains: &HashMap<Var, Vec<F>>) -> Option<Term> {
    let terms: Vec<Term> =
        p.0.iter()
            .map(|(m, &c)| monomial(c, m, domains))
            .collect::<Option<_>>()?;
    if terms.is_empty() {
        return Some(constant(F::ZERO));
    }
    Some(Term {
        smt: if terms.len() == 1 {
            terms[0].smt.clone()
        } else {
            format!(
                "(+ {})",
                terms
                    .iter()
                    .map(|t| t.smt.as_str())
                    .collect::<Vec<_>>()
                    .join(" ")
            )
        },
        lo: terms.iter().map(|t| t.lo).sum(),
        hi: terms.iter().map(|t| t.hi).sum(),
        vars: terms.iter().flat_map(|t| t.vars.clone()).collect(),
    })
}

pub fn zero(t: &Term, next: &mut usize) -> (String, Option<Fresh>) {
    let lo = t.lo.div_euclid(P) + i128::from(t.lo.rem_euclid(P) != 0);
    let hi = t.hi.div_euclid(P);
    if lo == hi {
        return (format!("(= {} {})", t.smt, num(lo * P)), None);
    }
    let name = format!("q{next}");
    *next += 1;
    let s = format!("(= {} (* {P} {name}))", t.smt);
    (s, Some(Fresh { name, lo, hi }))
}

pub fn closed_zero(t: &Term) -> String {
    let lo = t.lo.div_euclid(P) + i128::from(t.lo.rem_euclid(P) != 0);
    let hi = t.hi.div_euclid(P);
    if hi - lo > 16 {
        return format!("(= (mod {} {P}) 0)", t.smt);
    }
    let alts: Vec<String> = (lo..=hi)
        .map(|k| format!("(= {} {})", t.smt, num(k * P)))
        .collect();
    match alts.len() {
        0 => "false".into(),
        1 => alts[0].clone(),
        _ => format!("(or {})", alts.join(" ")),
    }
}

pub fn root(a: F, c: F) -> F {
    -c * a.inverse()
}
