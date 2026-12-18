use super::query_support::{
    register_alloc_stubs, register_ref_release_stubs, FAKE_DTOR, NI_ALLOC, NI_FREE,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::collision::{pick_results, COLLISION};

const PICK_GEOMETRY: u32 = 0x00e9_b4f0;
const IS_NODE: u32 = 0x00ff_5240;
const IS_GEOMETRY: u32 = 0x00ff_5244;
const ARRAY_SET_AT: u32 = 0x00ba_3aa0;

fn make_results(e: &mut Engine, distances: &[f32], size: u16, esize: u16) -> u32 {
    let base = e.mem.alloc(0x20);
    let data = e.mem.alloc(0x40);
    e.mem.set_u32(base + 4, data);
    e.mem.set_u16(base + 0x0a, size);
    e.mem.set_u16(base + 0x0c, esize);
    e.mem.set_u32(base + 0x10, distances.len() as u32);
    for (i, d) in distances.iter().enumerate() {
        let rec = e.mem.alloc(0x44);
        e.mem.set_u32(rec + 0x14, d.to_bits());
        e.mem.set_u32(data + i as u32 * 4, rec);
    }
    base
}

fn make_ref_object(e: &mut Engine, count: u32) -> u32 {
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt + 4, FAKE_DTOR);
    let obj = e.mem.alloc(0x10);
    e.mem.set_u32(obj, vt);
    e.mem.set_u32(obj + 4, count);
    obj
}

#[test]
fn pick_record_array_and_pick_construct() {
    Diff::new(entry!(
        0x00e9_8db0,
        pick_results::record_array_construct(Ptr, u16, u16) -> Ptr
    ))
    .family(&COLLISION)
    .goes_by_address(&[NI_ALLOC])
    .inputs(&[Input::Of(&[0, 1, 8]), Input::Of(&[1, 4])])
    .setup(|e, c| {
        register_alloc_stubs(e, true);
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this + 4, 0xdead);
        vec![this, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_8f20,
        pick_results::pick_construct(Ptr, u32, u32) -> Ptr
    ))
    .family(&COLLISION)
    .goes_by_address(&[NI_ALLOC])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        register_alloc_stubs(e, true);
        register_ref_release_stubs(e);
        let this = e.mem.alloc(0x40);
        for i in 0..0x10u32 {
            e.mem.set_u32(this + i * 4, 0xffff_ffff);
        }
        let max = match c.word(0) {
            0 => 0u32,
            1 => 4u32,
            _ => 0x1234_0008u32,
        };
        vec![this, max, 8]
    })
    .run()
    .assert_same();
}

#[test]
fn pick_results_sort_and_keep_nearest() {
    Diff::new(entry!(
        0x00e9_8b40,
        pick_results::results_sort_by_distance(Ptr)
    ))
    .family(&COLLISION)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let base = match c.word(0) {
            0 => make_results(e, &[], 0, 0),
            1 => make_results(e, &[3.5, 1.0, 2.25, 0.5], 4, 4),
            2 => make_results(e, &[2.0, 1.0, f32::NAN, 1.0], 0, 0),
            _ => {
                let base = make_results(e, &[5.0, 2.0, 1.0], 2, 2);
                let data = e.mem.u32(base + 4);
                let rec = e.mem.alloc(0x44);
                e.mem.set_f32(rec + 0x14, 0.25);
                e.mem.set_u32(data + 8, rec);
                base
            }
        };
        vec![base]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e9_8be0, pick_results::results_keep_nearest(Ptr)))
        .family(&COLLISION)
        .goes_by_address(&[ARRAY_SET_AT])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            e.register(ARRAY_SET_AT, |e, a| {
                let data = e.mem.u32(a[0] + 4);
                let value = e.mem.u32(a[2]);
                e.mem.set_u32(data + a[1] * 4, value);
                Ret::default()
            });
            let base = match c.word(0) {
                0 => make_results(e, &[], 0, 0),
                1 => make_results(e, &[3.0, 1.0, 1.0, f32::NAN, 2.0], 5, 5),
                2 => make_results(e, &[2.0], 0, 4),
                3 => {
                    let base = make_results(e, &[2.0], 1, 4);
                    let data = e.mem.u32(base + 4);
                    e.mem.set_u32(data, 0);
                    e.register(ARRAY_SET_AT, |e, a| {
                        let data = e.mem.u32(a[0] + 4);
                        e.mem.set_u32(data, 0x7777);
                        Ret::default()
                    });
                    base
                }
                _ => {
                    let base = make_results(e, &[5.0, 1.0], 2, 2);
                    e.register(ARRAY_SET_AT, |e, a| {
                        let data = e.mem.u32(a[0] + 4);
                        e.mem.set_u32(data, 0);
                        Ret::default()
                    });
                    base
                }
            };
            vec![base]
        })
        .run()
        .assert_same();
}

#[test]
fn pick_objects_and_destructors() {
    Diff::new(entry!(
        0x00e9_8e20,
        pick_results::pick_objects(Ptr, u32, u32, bool) -> bool
    ))
    .family(&COLLISION)
    .goes_by_address(&[ARRAY_SET_AT, PICK_GEOMETRY])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        e.register(ARRAY_SET_AT, |e, a| {
            let data = e.mem.u32(a[0] + 4);
            let value = e.mem.u32(a[2]);
            e.mem.set_u32(data + a[1] * 4, value);
            Ret::default()
        });
        let case = c.word(0);
        let (pick_type, sort, intersect, valid, ok, append) = match case {
            0 => (0, 0, 1, 2, true, false),
            1 => (1, 0, 1, 2, true, false),
            2 => (1, 1, 1, 2, true, false),
            3 => (1, 0, 0, 2, true, false),
            4 => (1, 0, 1, 1, true, false),
            5 => (1, 0, 1, 2, false, false),
            _ => (0, 0, 1, 0, true, true),
        };
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this, pick_type);
        e.mem.set_u32(this + 4, sort);
        e.mem.set_u32(this + 8, intersect);
        let root = super::object(e, 0xd0);
        let bound = super::query_support::alloc_floats(e, &[2.0, 0.0, 0.0, 1.0]);
        e.mem.set_u32(root + 0x20, bound);
        super::set_slot(e, root, 0xc, IS_NODE);
        super::set_slot(e, root, 0x1c, IS_GEOMETRY);
        e.register(IS_NODE, |_, _| 0u32.into_ret());
        e.register(IS_GEOMETRY, |_, a| a[0].into_ret());
        e.mem.set_u32(this + 0x14, root);
        let data = e.mem.alloc(0x10);
        let r0 = e.mem.alloc(0x44);
        let r1 = e.mem.alloc(0x44);
        e.mem.set_f32(r0 + 0x14, 5.0);
        e.mem.set_f32(r1 + 0x14, 1.0);
        e.mem.set_u32(data, r0);
        e.mem.set_u32(data + 4, r1);
        e.mem.set_u32(this + 0x1c, data);
        e.mem.set_u16(this + 0x22, 2);
        e.mem.set_u16(this + 0x24, 2);
        e.mem.set_u32(this + 0x28, 2);
        e.register_double(PICK_GEOMETRY, move |e, a| {
            if !append {
                e.mem.set_u32(a[2] + 0x28, valid);
            }
            u32::from(ok).into_ret()
        });
        let origin = super::bv_harness::alloc_pt(e, [0.0; 3]);
        let direction = super::bv_harness::alloc_pt(e, [1.0, 0.0, 0.0]);
        vec![this, origin, direction, u32::from(append)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e9_8e90, pick_results::results_destruct(Ptr)))
        .family(&COLLISION)
        .goes_by_address(&[NI_FREE])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            register_alloc_stubs(e, true);
            register_ref_release_stubs(e);
            let this = e.mem.alloc(0x14);
            let data = e.mem.alloc(0x10);
            e.mem.set_u32(this + 4, data);
            if c.word(0) == 1 {
                let shared = make_ref_object(e, 1);
                let kept = make_ref_object(e, 2);
                let rec = e.mem.alloc(0x44);
                e.mem.set_u32(rec, kept);
                e.mem.set_u32(rec + 4, shared);
                let bare = e.mem.alloc(0x44);
                e.mem.set_u32(data, rec);
                e.mem.set_u32(data + 4, 0);
                e.mem.set_u32(data + 8, bare);
                e.mem.set_u16(this + 0x0a, 3);
            } else {
                e.mem.set_u16(this + 0x0a, 0);
            }
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_8fa0, pick_results::pick_destruct(Ptr)))
        .family(&COLLISION)
        .goes_by_address(&[NI_FREE])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            register_alloc_stubs(e, true);
            register_ref_release_stubs(e);
            let this = e.mem.alloc(0x34);
            let root = match c.word(0) {
                0 => 0,
                1 => make_ref_object(e, 1),
                _ => make_ref_object(e, 3),
            };
            e.mem.set_u32(this + 0x14, root);
            e.mem.set_u32(this + 0x1c, 0x4444);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e9_8fd0,
        pick_results::results_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&COLLISION)
    .goes_by_address(&[NI_FREE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        register_alloc_stubs(e, true);
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this + 4, 0x5555);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}
