//! `binary_move`: a repair of `tg` through the free 0/1 cells it reads, when their
//! coefficients are one unit times powers of two (a range decomposition, a carry's
//! bits). The bits are rewritten to the binary form of the value `tg` needs; no
//! single bit could reach it. `None` if that value has no such form, if `tg` still
//! fails, or if a failure no free cell can repair appears.

use std::collections::{BTreeSet, HashMap, HashSet};

use orbinum_primitives::F;
use p3_field::{Field, PrimeCharacteristicRing, PrimeField32};

use super::probe::{Cell, Fail, Probe, Probed};

pub fn binary_move<A: Probed>(
    p: &mut Probe<A>,
    reads: &HashMap<Fail, Vec<Cell>>,
    fixed: &HashSet<Cell>,
    fails: &BTreeSet<Fail>,
    tg: Fail,
    ks: &BTreeSet<usize>,
) -> Option<(Vec<Cell>, BTreeSet<Fail>)> {
    let free: Vec<Cell> = reads
        .get(&tg)?
        .iter()
        .copied()
        .filter(|c| !fixed.contains(c))
        .filter(|&c| p.get(c) == F::ZERO || p.get(c) == F::ONE)
        .collect();
    if free.len() < 2 {
        return None;
    }
    let e0 = p.values(tg.0)[tg.1];
    let mut coeffs = Vec::new();
    for &c in &free {
        let v = p.get(c);
        p.set(c, v + F::ONE);
        coeffs.push(p.values(tg.0)[tg.1] - e0);
        p.set(c, v);
    }
    let unit = *coeffs.iter().min_by_key(|a| a.as_canonical_u32())?;
    if unit == F::ZERO {
        return None;
    }
    let inv = unit.inverse();
    let mut weight = Vec::new();
    for a in &coeffs {
        let w = (*a * inv).as_canonical_u32();
        if !w.is_power_of_two() {
            return None;
        }
        weight.push(w as u64);
    }
    let current: u64 = free
        .iter()
        .zip(&weight)
        .map(|(&c, &w)| p.get(c).as_canonical_u32() as u64 * w)
        .sum();
    let need = (F::from_u64(current) - e0 * inv).as_canonical_u32() as u64;
    let mut order: Vec<usize> = (0..free.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(weight[i]));
    let mut rest = need;
    let mut values = vec![F::ZERO; free.len()];
    for i in order {
        if rest >= weight[i] {
            rest -= weight[i];
            values[i] = F::ONE;
        }
    }
    if rest != 0 {
        return None;
    }
    let saved: Vec<F> = free.iter().map(|&c| p.get(c)).collect();
    for (&c, &v) in free.iter().zip(&values) {
        p.set(c, v);
    }
    let mut next = fails.clone();
    p.refresh(&mut next, &free);
    let dead_end = next.iter().any(|f| {
        !ks.contains(&f.1)
            && reads
                .get(f)
                .is_none_or(|cs| cs.iter().all(|c| fixed.contains(c) || free.contains(c)))
    });
    if next.contains(&tg) || dead_end {
        for (&c, &v) in free.iter().zip(&saved) {
            p.set(c, v);
        }
        return None;
    }
    Some((free, next))
}
