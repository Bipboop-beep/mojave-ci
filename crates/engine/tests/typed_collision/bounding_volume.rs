//! Differential tests for `engine_typed::collision::bounding_volume` (8 functions).

use super::bv_harness::{alloc_stream, setup_bv, write_pt, BvDiffExt};
use super::{object, ret};
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_core::typed::diff::Input;
use engine_typed::collision::bounding_volume;

#[test]
fn bv_create_from_stream() {
    Diff::new(entry!(0x00e9_cab0, bounding_volume::create_from_stream(Ptr) -> u32))
        .bv()
        .inputs(&[Input::Of(&[0, 1, 2, 5, 6, 99])])
        .setup(|e, case| {
            setup_bv(e);
            let kind = case.word(0);
            let stream = alloc_stream(e, 0x0a00_0106, &kind.to_le_bytes());
            e.register(0x00ff_5100, |e, a| {
                super::log(e, 0x51a0, a[0]);
                ret(0x00ab_cd00)
            });
            if kind <= 5 {
                e.mem.set_u32(0x0126_fa7c + 4 * kind, 0x00ff_5100);
            }
            vec![stream]
        })
        .run()
        .assert_same();
}

#[test]
fn bv_save_binary() {
    Diff::new(entry!(0x00e9_cb10, bounding_volume::save_binary(Ptr, Ptr)))
        .bv()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            setup_bv(e);
            let kind = case.word(0);
            let bv = object(e, 0x10);
            super::set_answers(e, bv, kind, [0; 4]);
            let stream = alloc_stream(e, 0x0a00_0106, &[]);
            vec![bv, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn bv_type_base() {
    // 00e9c7c0: NiBoundingVolume::Type
    Diff::new(entry!(
        0x00e9_c7c0,
        bounding_volume::ni_bounding_volume_type(Ptr) -> i32
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        vec![e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();
}

#[test]
fn bv_box_load_save_and_eq() {
    // 00eae5d0: NiBox::LoadBinary
    Diff::new(entry!(
        0x00ea_e5d0,
        bounding_volume::box_load_binary(Ptr, Ptr)
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let bx = e.mem.alloc(0x3c);
        let mut bytes = Vec::new();
        for i in 0..15u32 {
            bytes.extend_from_slice(&(i as f32).to_bits().to_le_bytes());
        }
        let stream = alloc_stream(e, 0x0a00_0106, &bytes);
        vec![bx, stream]
    })
    .run()
    .assert_same();

    // 00eae630: NiBox::SaveBinary
    Diff::new(entry!(
        0x00ea_e630,
        bounding_volume::box_save_binary(Ptr, Ptr)
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let bx = e.mem.alloc(0x3c);
        for i in 0..15u32 {
            e.mem.set_u32(bx + 4 * i, (i as f32 + 0.5).to_bits());
        }
        let stream = alloc_stream(e, 0x0a00_0106, &[]);
        vec![bx, stream]
    })
    .run()
    .assert_same();

    // 00eae520: NiBox::operator== and 00eae556: second half
    Diff::new(entry!(0x00ea_e520, bounding_volume::box_equal(Ptr, Ptr) -> bool))
        .bv()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 5, 11, 12, 14, 15, 16])])
        .setup(|e, case| {
            setup_bv(e);
            let a = e.mem.alloc(0x3c);
            let b = e.mem.alloc(0x3c);
            for i in 0..15u32 {
                let v = (i as f32 + 1.0).to_bits();
                e.mem.set_u32(a + 4 * i, v);
                e.mem.set_u32(b + 4 * i, v);
            }
            let diff_idx = case.word(0);
            if diff_idx < 15 {
                e.mem.set_u32(b + 4 * diff_idx, 99.0f32.to_bits());
            } else if diff_idx == 15 {
                e.mem.set_u32(b + 4 * 2, f32::NAN.to_bits());
            }
            vec![a, b]
        })
        .both_threads()
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00ea_e556,
        bounding_volume::box_equal_axes(Ptr, Ptr, u32) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 6, 9, 10, 11, 12, 13])])
    .setup(|e, case| {
        setup_bv(e);
        let a = e.mem.alloc(0x3c);
        let b = e.mem.alloc(0x3c);
        for i in 0..15u32 {
            let v = (i as f32 + 1.0).to_bits();
            e.mem.set_u32(a + 4 * i, v);
            e.mem.set_u32(b + 4 * i, v);
        }
        let idx = case.word(0);
        if idx < 12 {
            e.mem.set_u32(b + 0x0c + 4 * idx, (-5.0f32).to_bits());
        } else if idx == 12 {
            e.mem.set_u32(b + 0x38, f32::NAN.to_bits());
        }
        vec![a, b, b]
    })
    .both_threads()
    .run()
    .assert_same();
}

#[test]
fn bv_capsule_equal() {
    Diff::new(entry!(
        0x00ea_e690,
        bounding_volume::capsule_equal(Ptr, Ptr) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        setup_bv(e);
        let a = e.mem.alloc(0x1c);
        let b = e.mem.alloc(0x1c);
        write_pt(e, a, [1.0, 2.0, 3.0]);
        write_pt(e, a + 12, [0.0, 1.0, 0.0]);
        e.mem.set_u32(a + 0x18, 2.5f32.to_bits());
        for i in 0..7u32 {
            let w = e.mem.u32(a + 4 * i);
            e.mem.set_u32(b + 4 * i, w);
        }
        match case.word(0) {
            0 => {}
            1 => e.mem.set_u32(b + 4, 9.0f32.to_bits()),
            2 => e.mem.set_u32(b + 0x18, 3.5f32.to_bits()),
            3 => e.mem.set_u32(b + 0x18, f32::NAN.to_bits()),
            _ => {
                e.mem.set_u32(a + 0x18, 0.0f32.to_bits());
                e.mem.set_u32(b + 0x18, (-0.0f32).to_bits());
            }
        }
        vec![a, b]
    })
    .both_threads()
    .run()
    .assert_same();
}
