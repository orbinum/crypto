//! `necessity`: every constraint of `air`, and every group in `groups`, searched for
//! an attack over the honest `traces`; a constraint witnessed on one trace is not
//! searched on the next.
//!
//! `Outcome`: `dead`, the constraints no cell of any trace makes fail; `unread`,
//! those every trace finds unread (`Context`); `unwitnessed`, the rest with no
//! attack; `groups`, per group, whether deleting it together has an attack.

use std::collections::BTreeSet;
use std::ops::RangeInclusive;

use orbinum_primitives::F;
use p3_matrix::dense::RowMajorMatrix;

use super::context::context;
use super::probe::{Probe, Probed};
use super::search::find_attack;

#[derive(Debug, PartialEq, Eq)]
pub struct Outcome {
    pub dead: Vec<usize>,
    pub unread: Vec<usize>,
    pub unwitnessed: Vec<usize>,
    pub groups: Vec<bool>,
}

pub fn necessity<A: Probed>(
    air: &A,
    traces: Vec<(RowMajorMatrix<F>, Vec<F>)>,
    groups: &[RangeInclusive<usize>],
) -> Outcome {
    let mut m = 0;
    let mut live = BTreeSet::new();
    let mut witnessed = BTreeSet::new();
    let mut unread: Option<BTreeSet<usize>> = None;
    let mut group_ok = vec![false; groups.len()];
    for (t, pv) in traces {
        let mut p = Probe::new(air, t, pv);
        let all: Vec<usize> = (0..p.height).collect();
        assert!(p.failing(&all).is_empty(), "an honest trace fails");
        m = p.values(0).len();
        let cx = context(&mut p);
        live.extend(cx.active.keys().copied());
        unread = Some(match unread {
            None => cx.unread.clone(),
            Some(u) => u.intersection(&cx.unread).copied().collect(),
        });
        for k in 0..m {
            if witnessed.contains(&k) || cx.unread.contains(&k) || !cx.active.contains_key(&k) {
                continue;
            }
            if find_attack(&mut p, &cx, &BTreeSet::from([k])) {
                witnessed.insert(k);
            }
        }
        for (g, range) in groups.iter().enumerate() {
            let ks: BTreeSet<usize> = range
                .clone()
                .filter(|k| cx.active.contains_key(k))
                .collect();
            if !group_ok[g] && find_attack(&mut p, &cx, &ks) {
                group_ok[g] = true;
            }
        }
    }
    let unread = unread.unwrap_or_default();
    Outcome {
        dead: (0..m).filter(|k| !live.contains(k)).collect(),
        unread: unread
            .iter()
            .copied()
            .filter(|k| !witnessed.contains(k))
            .collect(),
        unwitnessed: (0..m)
            .filter(|k| live.contains(k) && !witnessed.contains(k) && !unread.contains(k))
            .collect(),
        groups: group_ok,
    }
}
