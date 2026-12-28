//! `reads`: for every (row, constraint) pair, the cells whose change makes it fail.
//! Each cell gets 1, 2 and −1 added in turn (`DELTAS`), so a cell a constraint
//! reads only through a power or a product (a bit check, a range) is still seen.

use std::collections::{BTreeSet, HashMap};

use orbinum_primitives::F;
use p3_field::PrimeCharacteristicRing;

use super::probe::{Cell, Fail, Probe, Probed};

pub const DELTAS: [i64; 3] = [1, 2, -1];

pub fn delta(d: i64) -> F {
    if d >= 0 {
        F::from_u64(d as u64)
    } else {
        -F::from_u64((-d) as u64)
    }
}

pub fn reads<A: Probed>(p: &mut Probe<A>) -> HashMap<Fail, Vec<Cell>> {
    let mut map: HashMap<Fail, Vec<Cell>> = HashMap::new();
    for c in p.cells() {
        let v = p.get(c);
        let mut seen = BTreeSet::new();
        for d in DELTAS {
            p.set(c, v + delta(d));
            seen.extend(p.failing(&p.rows_of(c)));
        }
        p.set(c, v);
        for f in seen {
            map.entry(f).or_default().push(c);
        }
    }
    map
}
