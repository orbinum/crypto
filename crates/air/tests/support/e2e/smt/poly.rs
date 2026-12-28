//! `Poly`: a polynomial over KoalaBear, each monomial a sorted list of `Var`s with
//! its nonzero coefficient. `substitute` replaces every variable by a polynomial.

use std::collections::{BTreeMap, BTreeSet};

use orbinum_primitives::F;
use p3_field::PrimeCharacteristicRing;

use super::var::Var;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Poly(pub BTreeMap<Vec<Var>, F>);

impl Poly {
    pub fn constant(c: F) -> Self {
        let mut m = BTreeMap::new();
        if c != F::ZERO {
            m.insert(vec![], c);
        }
        Poly(m)
    }

    pub fn var(v: Var) -> Self {
        Poly(BTreeMap::from([(vec![v], F::ONE)]))
    }

    pub fn add(&self, o: &Self) -> Self {
        let mut m = self.0.clone();
        for (mono, &c) in &o.0 {
            let e = m.entry(mono.clone()).or_insert(F::ZERO);
            *e += c;
            if *e == F::ZERO {
                m.remove(mono);
            }
        }
        Poly(m)
    }

    pub fn neg(&self) -> Self {
        Poly(self.0.iter().map(|(m, &c)| (m.clone(), -c)).collect())
    }

    pub fn sub(&self, o: &Self) -> Self {
        self.add(&o.neg())
    }

    pub fn mul(&self, o: &Self) -> Self {
        let mut m: BTreeMap<Vec<Var>, F> = BTreeMap::new();
        for (ma, &ca) in &self.0 {
            for (mb, &cb) in &o.0 {
                let mut mono: Vec<Var> = ma.iter().chain(mb).copied().collect();
                mono.sort();
                *m.entry(mono).or_insert(F::ZERO) += ca * cb;
            }
        }
        m.retain(|_, c| *c != F::ZERO);
        Poly(m)
    }

    pub fn as_constant(&self) -> Option<F> {
        match self.0.len() {
            0 => Some(F::ZERO),
            1 => self.0.get(&vec![]).copied(),
            _ => None,
        }
    }

    pub fn degree(&self) -> usize {
        self.0.keys().map(Vec::len).max().unwrap_or(0)
    }

    pub fn vars(&self) -> BTreeSet<Var> {
        self.0.keys().flatten().copied().collect()
    }

    pub fn substitute(&self, f: &impl Fn(Var) -> Poly) -> Self {
        let mut m: BTreeMap<Vec<Var>, F> = BTreeMap::new();
        for (mono, &c) in &self.0 {
            let term = mono
                .iter()
                .fold(Poly::constant(c), |acc, &v| acc.mul(&f(v)));
            for (k, v) in term.0 {
                *m.entry(k).or_insert(F::ZERO) += v;
            }
        }
        m.retain(|_, c| *c != F::ZERO);
        Poly(m)
    }
}
