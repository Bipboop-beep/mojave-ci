//! Differential tests for `engine_typed::collision::union_bv` (22 functions, including
//! `00a64330`).

use super::bv_harness::{
    alloc_stream, alloc_viewer_strings, setup_bv, write_cstr, BvDiffExt, OOM_FLAG,
};
use super::{object, ret, set_answers};
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_core::typed::diff::Input;
use engine_typed::collision::union_bv::{self, NiPointerArray, NiUnionBV};

fn alloc_union(e: &mut Engine, children: &[u32]) -> u32 {
    let u = e.mem.alloc(0x18);
    e.mem.set_u32(u, 0x010f_1778);
    e.mem.set_u32(u + 4, 0x010f_17ac);
    let cap = children.len().max(2) as u16;
    let base = e.mem.alloc(4 * u32::from(cap));
    let mut non_null = 0u16;
    for (i, &c) in children.iter().enumerate() {
        e.mem.set_u32(base + 4 * i as u32, c);
        if c != 0 {
            non_null += 1;
        }
    }
    e.mem.set_u32(u + 8, base);
    e.mem.set_u16(u + 0xc, cap);
    e.mem.set_u16(u + 0xe, children.len() as u16);
    e.mem.set_u16(u + 0x10, non_null);
    e.mem.set_u16(u + 0x12, 2);
    e.mem.set_u32(u + 0x14, 0xdead_beef);
    u
}

fn setup_dispatch_tables(e: &mut Engine, hit_target: u32) {
    let tbl_test = e.mem.alloc(0x90);
    let tbl_find = e.mem.alloc(0x90);
    let tbl_tri_test = e.mem.alloc(0x18);
    let tbl_tri_find = e.mem.alloc(0x18);
    e.register_double(0x00ff_5200, move |e, a| {
        super::log(e, 0x5200, a[1]);
        ret(u32::from(
            a[1] == hit_target || a.get(3).copied() == Some(hit_target),
        ))
    });
    for i in 0..36u32 {
        e.mem.set_u32(tbl_test + 4 * i, 0x00ff_5200);
        e.mem.set_u32(tbl_find + 4 * i, 0x00ff_5200);
    }
    for i in 0..6u32 {
        e.mem.set_u32(tbl_tri_test + 4 * i, 0x00ff_5200);
        e.mem.set_u32(tbl_tri_find + 4 * i, 0x00ff_5200);
    }
    e.mem.set_u32(0x0126_fa94, tbl_test);
    e.mem.set_u32(0x0126_fa98, tbl_find);
    e.mem.set_u32(0x0126_fa9c, tbl_tri_test);
    e.mem.set_u32(0x0126_faa0, tbl_tri_find);
}

#[test]
fn union_bv_array_and_lifecycle() {
    // 00a64330: array_add_first_empty (null, empty hole, append with room, append with grow)
    Diff::new(entry!(
        0x00a6_4330,
        union_bv::array_add_first_empty(Ptr<NiPointerArray>, Ptr) -> u32
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_bv(e);
        let arr = e.mem.alloc(0x10);
        let elem = e.mem.alloc(4);
        match case.word(0) {
            0 => e.mem.set_u32(elem, 0), // refused -> u32::MAX
            1 => {
                // hole at slot 1
                let base = e.mem.alloc(12);
                e.mem.set_u32(base, 0x1111);
                e.mem.set_u32(base + 4, 0);
                e.mem.set_u32(base + 8, 0x2222);
                e.mem.set_u32(arr + 4, base);
                e.mem.set_u16(arr + 8, 3);
                e.mem.set_u16(arr + 0xa, 3);
                e.mem.set_u16(arr + 0xc, 2);
                e.mem.set_u16(arr + 0xe, 2);
                e.mem.set_u32(elem, 0x3333);
            }
            2 => {
                // room available at end
                let base = e.mem.alloc(16);
                e.mem.set_u32(base, 0x1111);
                e.mem.set_u32(arr + 4, base);
                e.mem.set_u16(arr + 8, 4);
                e.mem.set_u16(arr + 0xa, 1);
                e.mem.set_u16(arr + 0xc, 1);
                e.mem.set_u16(arr + 0xe, 2);
                e.mem.set_u32(elem, 0x4444);
            }
            _ => {
                // full -> grow
                let base = e.mem.alloc(8);
                e.mem.set_u32(base, 0x1111);
                e.mem.set_u32(base + 4, 0x2222);
                e.mem.set_u32(arr + 4, base);
                e.mem.set_u16(arr + 8, 2);
                e.mem.set_u16(arr + 0xa, 2);
                e.mem.set_u16(arr + 0xc, 2);
                e.mem.set_u16(arr + 0xe, 3);
                e.mem.set_u32(elem, 0x5555);
            }
        }
        vec![arr, elem]
    })
    .run()
    .assert_same();

    // 00e9ecc0: Type, 00e9ec90: array dtor, 00e9edd0: construct, 00e9e860: remove_all, 00e9ee20: dtor
    Diff::new(entry!(
        0x00e9_ecc0,
        union_bv::bv_type(Ptr<NiUnionBV>) -> u32
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        vec![alloc_union(e, &[])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_ec90,
        union_bv::bv_array_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_bv(e);
        let arr = e.mem.alloc(0x10);
        let buf = e.mem.alloc(16);
        e.mem.set_u32(arr + 4, buf);
        vec![arr, case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_edd0,
        union_bv::construct(Ptr<NiUnionBV>) -> Ptr<NiUnionBV>
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        vec![e.mem.alloc(0x18)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_e860,
        union_bv::remove_all_bounding_volumes(Ptr<NiUnionBV>)
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_bv(e);
        let u = match case.word(0) {
            0 => alloc_union(e, &[]),
            1 => {
                let c0 = object(e, 0x10);
                let c1 = object(e, 0x10);
                alloc_union(e, &[c0, 0, c1])
            }
            _ => {
                let c0 = object(e, 0x10);
                alloc_union(e, &[c0])
            }
        };
        vec![u]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_ee20,
        union_bv::scalar_deleting_destructor(Ptr<NiUnionBV>, u32) -> Ptr<NiUnionBV>
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1]), Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        let u = if case.word(1) != 0 {
            let c0 = object(e, 0x10);
            alloc_union(e, &[c0, 0])
        } else {
            alloc_union(e, &[])
        };
        vec![u, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn union_bv_copy_clone_create_eq_update_and_io() {
    // 00e9e8c0: equal
    Diff::new(entry!(
        0x00e9_e8c0,
        union_bv::equal(Ptr<NiUnionBV>, Ptr<NiUnionBV>) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        setup_bv(e);
        let c0 = object(e, 0x10);
        let c1 = object(e, 0x10);
        let d0 = object(e, 0x10);
        let d1 = object(e, 0x10);
        let a = alloc_union(e, &[c0, c1]);
        let b = match case.word(0) {
            0 => {
                // wrong type
                let o = object(e, 0x18);
                set_answers(e, o, 2, [0; 4]);
                o
            }
            1 => {
                // size mismatch
                let o = alloc_union(e, &[d0]);
                let vt = super::vtable(e);
                e.mem.set_u32(o, vt);
                set_answers(e, o, 4, [0; 4]);
                o
            }
            2 => {
                // all children equal (slot 0x28 returns 0)
                let o = alloc_union(e, &[d0, d1]);
                let vt = super::vtable(e);
                e.mem.set_u32(o, vt);
                set_answers(e, o, 4, [0; 4]);
                set_answers(e, c0, 0, [0; 4]);
                set_answers(e, c1, 0, [0; 4]);
                o
            }
            3 => {
                // second child differs (slot 0x28 returns 1)
                let o = alloc_union(e, &[d0, d1]);
                let vt = super::vtable(e);
                e.mem.set_u32(o, vt);
                set_answers(e, o, 4, [0; 4]);
                set_answers(e, c0, 0, [0; 4]);
                set_answers(e, c1, 1, [0; 4]);
                o
            }
            _ => {
                // empty unions equal
                let o = alloc_union(e, &[]);
                let vt = super::vtable(e);
                e.mem.set_u32(o, vt);
                set_answers(e, o, 4, [0; 4]);
                return vec![alloc_union(e, &[]), o];
            }
        };
        vec![a, b]
    })
    .run()
    .assert_same();

    // 00e9e930: UpdateWorldData
    Diff::new(entry!(
        0x00e9_e930,
        union_bv::update_world_data(Ptr<NiUnionBV>, Ptr<NiUnionBV>, Ptr)
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        setup_bv(e);
        let n = case.word(0) as usize;
        let mine: Vec<u32> = (0..n).map(|_| object(e, 0x10)).collect();
        let model: Vec<u32> = (0..n).map(|_| object(e, 0x10)).collect();
        vec![
            alloc_union(e, &mine),
            alloc_union(e, &model),
            e.mem.alloc(0x34),
        ]
    })
    .run()
    .assert_same();

    // 00e9ecd0: Copy, 00e9ee60: copy_construct, 00e9eef0: Create, 00e9efb0: Clone
    Diff::new(entry!(
        0x00e9_ecd0,
        union_bv::copy(Ptr<NiUnionBV>, Ptr<NiUnionBV>)
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_bv(e);
        let old = object(e, 0x10);
        let dst = alloc_union(e, &[old]);
        let s0 = object(e, 0x10);
        let s1 = object(e, 0x10);
        let created0 = object(e, 0x10);
        let created1 = object(e, 0x10);
        set_answers(e, s0, created0, [0; 4]);
        set_answers(e, s1, created1, [0; 4]);
        let src = alloc_union(e, &[s0, s1]);
        let vt = super::vtable(e);
        e.mem.set_u32(src, vt);
        set_answers(e, src, if case.word(0) == 0 { 1 } else { 4 }, [0; 4]);
        vec![dst, src]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_ee60,
        union_bv::copy_construct(Ptr<NiUnionBV>, Ptr<NiUnionBV>) -> Ptr<NiUnionBV>
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let s0 = object(e, 0x10);
        let s1 = object(e, 0x10);
        let cl0 = object(e, 0x10);
        let cl1 = object(e, 0x10);
        set_answers(e, s0, cl0, [0; 4]);
        set_answers(e, s1, cl1, [0; 4]);
        vec![e.mem.alloc(0x18), alloc_union(e, &[s0, 0, s1])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_eef0,
        union_bv::create(Ptr<NiUnionBV>) -> Ptr<NiUnionBV>
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_bv(e);
        let s0 = object(e, 0x10);
        let s1 = object(e, 0x10);
        let c0 = object(e, 0x10);
        set_answers(e, s0, if case.word(0) == 0 { c0 } else { 0 }, [0; 4]);
        set_answers(e, s1, c0, [0; 4]);
        vec![alloc_union(e, &[s0, s1])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_efb0,
        union_bv::clone(Ptr<NiUnionBV>) -> Ptr<NiUnionBV>
    ))
    .bv()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        e.mem.set_u32(OOM_FLAG, case.word(0));
        let s0 = object(e, 0x10);
        let cloned = object(e, 0x10);
        set_answers(e, s0, cloned, [0; 4]);
        vec![alloc_union(e, &[s0])]
    })
    .run()
    .assert_same();

    // 00e9ed50: SaveBinary, 00e9f020: LoadBinary, 00e9efe0: load_from_stream, 00e9f0b0: AddViewerStrings
    Diff::new(entry!(
        0x00e9_ed50,
        union_bv::save_binary(Ptr<NiUnionBV>, Ptr)
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        e.mem.set_u32(0x010f_1778 + 0xc, 0x00e9_ecc0);
        let c0 = object(e, 0x10);
        let c1 = object(e, 0x10);
        let u = alloc_union(e, &[c0, 0, c1]);
        vec![u, alloc_stream(e, 0x0a00_0106, &[])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_f020,
        union_bv::load_binary(Ptr<NiUnionBV>, Ptr)
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_bv(e);
        let u = alloc_union(e, &[]);
        // 3 children: kind 1, kind 1 (duplicate pointer skipped), kind 6 (null)
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&3u32.to_le_bytes());
        bytes.extend_from_slice(&1u32.to_le_bytes());
        bytes.extend_from_slice(&if case.word(0) == 0 { 1u32 } else { 2u32 }.to_le_bytes());
        bytes.extend_from_slice(&6u32.to_le_bytes());
        let v1 = object(e, 0x10);
        let v2 = object(e, 0x10);
        e.register_double(0x00ff_5210, move |_, _| ret(v1));
        e.register_double(0x00ff_5214, move |_, _| ret(v2));
        e.mem.set_u32(0x0126_fa7c + 4, 0x00ff_5210);
        e.mem.set_u32(0x0126_fa7c + 8, 0x00ff_5214);
        vec![u, alloc_stream(e, 0x0a00_0106, &bytes)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e9_efe0, union_bv::load_from_stream(Ptr) -> Ptr<NiUnionBV>))
        .bv()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_bv(e);
            e.mem.set_u32(OOM_FLAG, case.word(0));
            e.mem.set_u32(0x010f_1778, 0x00e9_f020);
            vec![alloc_stream(e, 0x0a00_0106, &0u32.to_le_bytes())]
        })
        .expect_stops(|case| case.word(0) != 0)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e9_f0b0,
        union_bv::add_viewer_strings(Ptr<NiUnionBV>, Ptr, Ptr)
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        setup_bv(e);
        let n = case.word(0) as usize;
        let children: Vec<u32> = (0..n).map(|_| object(e, 0x10)).collect();
        let u = alloc_union(e, &children);
        let name = e.mem.alloc(16);
        write_cstr(e, name, b"u");
        let arr = alloc_viewer_strings(e, 0, 0, 4);
        vec![u, name, arr]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

#[test]
fn union_bv_intersection_forwarding() {
    // 00e9e980, 00e9e9e0, 00e9ea70, 00e9eae0, 00e9eb60, 00e9ec10
    Diff::new(entry!(
        0x00e9_e980,
        union_bv::union_other_test_intersect(f32, Ptr<NiUnionBV>, Ptr, Ptr, Ptr) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_bv(e);
        let c0 = object(e, 0x10);
        let c1 = object(e, 0x10);
        let other = object(e, 0x10);
        set_answers(e, c0, 0, [0; 4]);
        set_answers(e, c1, 1, [0; 4]);
        set_answers(e, other, 2, [0; 4]);
        let target = match case.word(0) {
            0 => 0,
            1 => c0,
            _ => c1,
        };
        setup_dispatch_tables(e, target);
        vec![
            0.5f32.to_bits(),
            alloc_union(e, &[c0, c1]),
            e.mem.alloc(12),
            other,
            e.mem.alloc(12),
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_e9e0,
        union_bv::union_union_test_intersect(f32, Ptr<NiUnionBV>, Ptr, Ptr<NiUnionBV>, Ptr) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_bv(e);
        let a0 = object(e, 0x10);
        let a1 = object(e, 0x10);
        let b0 = object(e, 0x10);
        let b1 = object(e, 0x10);
        for v in [a0, a1, b0, b1] {
            set_answers(e, v, 0, [0; 4]);
        }
        let target = match case.word(0) {
            0 => 0,
            1 => b1,
            _ => a1,
        };
        setup_dispatch_tables(e, target);
        vec![
            0.5f32.to_bits(),
            alloc_union(e, &[a0, a1]),
            e.mem.alloc(12),
            alloc_union(e, &[b0, b1]),
            e.mem.alloc(12),
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_ea70,
        union_bv::union_tri_test_intersect(f32, Ptr<NiUnionBV>, u32, u32, u32, u32, u32) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_bv(e);
        let c0 = object(e, 0x10);
        let c1 = object(e, 0x10);
        set_answers(e, c0, 0, [0; 4]);
        set_answers(e, c1, 1, [0; 4]);
        setup_dispatch_tables(e, if case.word(0) == 0 { 0 } else { c1 });
        vec![0.5f32.to_bits(), alloc_union(e, &[c0, c1]), 1, 2, 3, 4, 5]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_eae0,
        union_bv::union_other_find_intersect(
            f32,
            Ptr<NiUnionBV>,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
        ) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_bv(e);
        let c0 = object(e, 0x10);
        let c1 = object(e, 0x10);
        let other = object(e, 0x10);
        set_answers(e, c0, 0, [0; 4]);
        set_answers(e, c1, 1, [0; 4]);
        set_answers(e, other, 2, [0; 4]);
        setup_dispatch_tables(e, if case.word(0) == 0 { 0 } else { c1 });
        vec![
            0.5f32.to_bits(),
            alloc_union(e, &[c0, c1]),
            1,
            other,
            2,
            3,
            4,
            5,
            6,
            7,
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_eb60,
        union_bv::union_union_find_intersect(
            f32,
            Ptr<NiUnionBV>,
            u32,
            Ptr<NiUnionBV>,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
        ) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_bv(e);
        let a0 = object(e, 0x10);
        let b0 = object(e, 0x10);
        let b1 = object(e, 0x10);
        for v in [a0, b0, b1] {
            set_answers(e, v, 0, [0; 4]);
        }
        setup_dispatch_tables(e, if case.word(0) == 0 { 0 } else { b1 });
        vec![
            0.5f32.to_bits(),
            alloc_union(e, &[a0]),
            1,
            alloc_union(e, &[b0, b1]),
            2,
            3,
            4,
            5,
            6,
            7,
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_ec10,
        union_bv::union_tri_find_intersect(
            f32,
            Ptr<NiUnionBV>,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
        ) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_bv(e);
        let c0 = object(e, 0x10);
        let c1 = object(e, 0x10);
        set_answers(e, c0, 0, [0; 4]);
        set_answers(e, c1, 1, [0; 4]);
        setup_dispatch_tables(e, if case.word(0) == 0 { 0 } else { c1 });
        let mut a = vec![0.5f32.to_bits(), alloc_union(e, &[c0, c1])];
        a.extend(1..=10u32);
        a
    })
    .run()
    .assert_same();
}
