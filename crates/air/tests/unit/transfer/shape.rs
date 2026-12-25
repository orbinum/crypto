//! `Shape`.
//!
//! `shapes`: only 2, 4 and 8 are shapes; `fitting` picks the smallest with room; each
//! shape's height and carry width, and its place in `ALL`.
//!
//! `each_shape_names_its_air`: three distinct names.
//!
//! `carries_fit_their_bits`: a carry in [−(N + 1), N + 1] plus the offset fits
//! `carry_bits` unsigned bits.
//!
//! `columns_and_public_values_follow_each_other`: the carry bits, then BIT, SIB and
//! the range bits; then ROOT_i, NF_i, CM_j, the asset, the fee and the memo hash.
//!
//! `segments_are_inputs_then_outputs_before_the_final_row`: 2N contiguous segments,
//! each input's `2·INPUT_PERMS` rows, each output's `2·OUTPUT_PERMS`, and the final
//! row right after them.

use orbinum_air::transfer::*;
use orbinum_primitives::value::{LIMBS, LIMB_BITS};
use orbinum_primitives::DIGEST_ELEMS as DIGEST;

#[test]
fn shapes() {
    assert_eq!(Shape::of(3), None);
    assert_eq!(Shape::fitting(1, 1), Some(Shape::N2));
    assert_eq!(Shape::fitting(3, 1), Some(Shape::N4));
    assert_eq!(Shape::fitting(2, 7), Some(Shape::N8));
    assert_eq!(Shape::fitting(9, 1), None);
    for (s, rows, cbits) in [
        (Shape::N2, 128, 3),
        (Shape::N4, 256, 4),
        (Shape::N8, 512, 5),
    ] {
        assert_eq!(s.rows(), rows);
        assert_eq!(s.carry_bits(), cbits);
        assert_eq!(Shape::ALL[s.index()], s);
    }
}

#[test]
fn each_shape_names_its_air() {
    let ids = Shape::ALL.map(Shape::air_id);
    assert_eq!(
        ids,
        [
            "orbinum/transfer/v2-n2",
            "orbinum/transfer/v2-n4",
            "orbinum/transfer/v2-n8"
        ]
    );
    for n in [2, 4, 8] {
        assert_eq!(Shape::of(n).map(Shape::notes), Some(n));
    }
}

#[test]
fn carries_fit_their_bits() {
    for s in Shape::ALL {
        let n = s.notes() as i64;
        let off = s.carry_offset() as i64;
        assert_eq!(off, 1 << (s.carry_bits() - 1));
        assert!(-(n + 1) + off >= 0 && n + 1 + off < 1 << s.carry_bits());
    }
}

#[test]
fn columns_and_public_values_follow_each_other() {
    for s in Shape::ALL {
        let n = s.notes();
        assert_eq!(s.bit(), CB + (LIMBS - 1) * s.carry_bits());
        assert_eq!((s.sib(), s.rb()), (s.bit() + 1, s.bit() + 1 + DIGEST));
        assert_eq!(s.pos(), s.rb() + LIMB_BITS);
        assert_eq!(s.num_cols(), s.pos() + 1);
        assert_eq!(
            (s.pv_root(0), s.pv_nf(0), s.pv_cm(0)),
            (0, DIGEST * n, 2 * DIGEST * n)
        );
        assert_eq!(s.pv_root(n - 1) + DIGEST, s.pv_nf(0));
        assert_eq!(s.pv_cm(n - 1) + DIGEST, s.pv_asset());
        assert_eq!(
            (s.pv_fee(), s.pv_memo()),
            (s.pv_asset() + 1, s.pv_asset() + 1 + LIMBS)
        );
        assert_eq!(s.pv_tree(0), s.pv_memo() + 16);
        assert_eq!(s.num_pv(), s.pv_tree(n - 1) + 1);
    }
}

#[test]
fn segments_are_inputs_then_outputs_before_the_final_row() {
    for s in Shape::ALL {
        let segments: Vec<_> = s.segments().collect();
        assert_eq!(segments.len(), 2 * s.notes());
        for (k, seg) in segments.iter().enumerate() {
            let perms = if k < s.notes() {
                INPUT_PERMS
            } else {
                OUTPUT_PERMS
            };
            assert_eq!(seg.len(), 2 * perms);
            assert_eq!(seg.start, if k == 0 { 0 } else { segments[k - 1].end });
        }
        assert_eq!(segments.last().unwrap().end, s.final_row());
        assert_eq!(s.perm_out(0), INPUT_PERMS * s.notes());
        assert!(s.final_row() < s.rows());
    }
}
