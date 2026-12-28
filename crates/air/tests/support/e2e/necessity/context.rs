//! `Context`: what the search knows about one honest trace.
//!
//! `reads`: the cells each (row, constraint) depends on (`reads`). `first`: per
//! cell, the first (row, constraint) that reads it, the one that defines it when
//! the AIR computes the cell from earlier ones. `active`: per constraint, the rows
//! where some cell can make it fail, nearest the public values first, the distance
//! counted breadth-first over shared cells. `unread`: the constraints that, on
//! every active row, read a trace cell no other constraint reads: whatever breaks
//! one is repaired by that cell alone, so no deletion of it is an attack.

use std::collections::hash_map::Entry;
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use super::probe::{Cell, Fail, Probe, Probed};
use super::reads::reads;

pub struct Context {
    pub reads: HashMap<Fail, Vec<Cell>>,
    pub first: HashMap<Cell, Fail>,
    pub active: HashMap<usize, Vec<usize>>,
    pub unread: BTreeSet<usize>,
}

pub fn context<A: Probed>(p: &mut Probe<A>) -> Context {
    let reads = reads(p);
    let mut first: HashMap<Cell, Fail> = HashMap::new();
    let mut readers: HashMap<Cell, usize> = HashMap::new();
    for (&f, cells) in &reads {
        for &c in cells {
            let e = first.entry(c).or_insert(f);
            if f < *e {
                *e = f;
            }
            *readers.entry(c).or_default() += 1;
        }
    }
    let mut active: HashMap<usize, Vec<usize>> = HashMap::new();
    for &(r, j) in reads.keys() {
        active.entry(j).or_default().push(r);
    }
    let dist = distances(&reads);
    for (&j, rows) in active.iter_mut() {
        rows.sort_by_key(|&r| (dist.get(&(r, j)).copied().unwrap_or(usize::MAX), r));
    }
    let unread = active
        .iter()
        .filter(|(&j, rows)| {
            rows.iter().all(|&r| {
                reads[&(r, j)]
                    .iter()
                    .any(|c| matches!(c, Cell::Main(_)) && readers[c] == 1)
            })
        })
        .map(|(&j, _)| j)
        .collect();
    Context {
        reads,
        first,
        active,
        unread,
    }
}

fn distances(reads: &HashMap<Fail, Vec<Cell>>) -> HashMap<Fail, usize> {
    let mut readers: HashMap<Cell, Vec<Fail>> = HashMap::new();
    for (&f, cells) in reads {
        for &c in cells {
            readers.entry(c).or_default().push(f);
        }
    }
    let mut dist: HashMap<Fail, usize> = HashMap::new();
    let mut queue = VecDeque::new();
    for (&f, cells) in reads {
        if cells.iter().any(|c| matches!(c, Cell::Pv(_))) {
            dist.insert(f, 0);
            queue.push_back(f);
        }
    }
    let mut seen: HashSet<Cell> = HashSet::new();
    while let Some(f) = queue.pop_front() {
        let d = dist[&f];
        for &c in &reads[&f] {
            if !seen.insert(c) {
                continue;
            }
            for &g in readers.get(&c).map(|v| v.as_slice()).unwrap_or(&[]) {
                if let Entry::Vacant(e) = dist.entry(g) {
                    e.insert(d + 1);
                    queue.push_back(g);
                }
            }
        }
    }
    dist
}
