//! `RawUnshield`: a witness in field form. Limbs and carries are free field elements
//! so that soundness tests can build *consistent* malicious traces, where every
//! constraint holds except the guard under test. Honest provers go through
//! `UnshieldWitness`.
//!
//! `change_hidden`: `C(change_owner, change_blinding)`. `tree`: the index of the tree the
//! path climbs, which the nullifier hashes and the public values carry.
//!
//! `call_index`: the index a call witness hashes into `[CALL, index, 0…]`; a
//! free field element here, as the AIR leaves it.
//!
//! `commitment`: the spent note's commitment. `change_is_zero`: every change limb
//! is zero. `call_digest`: `C(view, [CALL, index, 0…])` of a call witness, `None`
//! for a plain one.
//!
//! `public_values`: the public values these inputs imply, for soundness tests.

use alloc::vec::Vec;

use orbinum_primitives::merkle::{self, PathStep};
use orbinum_primitives::value::LIMBS;
use orbinum_primitives::{call, note, Digest, Hasher, DIGEST_ELEMS as DIGEST, F};
use p3_field::{Field, PrimeCharacteristicRing};

use super::layout::NUM_PV;
use crate::common::{bytes_to_limbs16, call_block, header};

#[derive(Clone, Debug)]
pub struct RawUnshield {
    pub sk: Digest,
    pub note: [F; LIMBS],
    pub asset: F,
    pub blinding: Digest,
    pub path: Vec<PathStep>,
    pub tree: u32,
    pub amount: [F; LIMBS],
    pub fee: [F; LIMBS],
    pub change: [F; LIMBS],
    pub carries: [F; LIMBS - 1],
    pub change_hidden: Digest,
    pub recipient: [u8; 32],
    pub memo_hash: [u8; 32],
    pub call_index: Option<F>,
}

impl RawUnshield {
    pub fn commitment(&self, h: &Hasher) -> Digest {
        let owner = note::owner(h, &self.sk);
        h.compress(
            &header(&self.note, self.asset),
            &note::hidden_owner(h, &owner, &self.blinding),
        )
    }

    pub fn change_is_zero(&self) -> bool {
        self.change.iter().all(|x| x.is_zero())
    }

    pub fn call_digest(&self, h: &Hasher) -> Option<Digest> {
        self.call_index
            .map(|i| h.compress(&call::view_key(h, &self.sk), &call_block(i)))
    }

    pub fn public_values(&self) -> Vec<F> {
        let h = Hasher::new();
        let cm = self.commitment(&h);
        let mut pv = Vec::with_capacity(NUM_PV + DIGEST);
        pv.extend(
            self.path
                .iter()
                .fold(cm, |cur, s| merkle::step(&h, &cur, s)),
        );
        pv.extend(note::nullifier(
            &h,
            &cm,
            self.tree,
            merkle::position(&self.path),
            &note::nullifier_key(&h, &self.sk),
        ));
        pv.extend(self.amount);
        pv.extend(self.fee);
        pv.push(self.asset);
        pv.extend(if self.change_is_zero() {
            [F::ZERO; DIGEST]
        } else {
            h.compress(&header(&self.change, self.asset), &self.change_hidden)
        });
        pv.extend(bytes_to_limbs16(&self.recipient));
        pv.extend(bytes_to_limbs16(&self.memo_hash));
        pv.push(F::from_u32(self.tree));
        if let Some(call) = self.call_digest(&h) {
            pv.extend(call);
        }
        pv
    }
}
