//! Differential tests for `engine_typed::collision::pick_query` (9 functions).

use super::bv_harness::{alloc_pt, setup_bv, write_pt, BvDiffExt, OOM_FLAG};
use super::{object, ret, set_answers, set_slot, words};
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_core::typed::diff::Input;
use engine_typed::collision::pick_query;

#[test]
fn pick_query_sdm_and_record_pool() {
    // 00e99300: sdm_construct (count 0 -> registers, count > 0 -> skips)
    Diff::new(entry!(0x00e9_9300, pick_query::sdm_construct(Ptr) -> Ptr))
        .bv()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            setup_bv(e);
            e.map(0x0127_0000, 0x1000);
            e.mem.set_u32(0x0126_fa60, case.word(0));
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();

    // 00e98ff0: sdm_init (cold vs already built) & 00e99260: sdm_shutdown (built vs cleared)
    Diff::new(entry!(0x00e9_8ff0, pick_query::sdm_init()))
        .bv()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_bv(e);
            e.mem.set_u8(0x0126_fa5c, case.word(0) as u8);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_9260, pick_query::sdm_shutdown()))
        .bv()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_bv(e);
            e.mem.set_u8(0x0126_fa5c, case.word(0) as u8);
            if case.word(0) != 0 {
                for addr in [0x0126_fa94u32, 0x0126_fa98, 0x0126_fa9c, 0x0126_faa0] {
                    let entry = e.mem.alloc(0x18);
                    e.mem.set_u32(addr, entry);
                }
            }
            vec![]
        })
        .run()
        .assert_same();

    // 00e99330: pick_record_add (reuse existing, alloc with room, alloc + grow, OOM)
    Diff::new(entry!(0x00e9_9330, pick_query::pick_record_add(u32, u32) -> u32))
        .bv()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            setup_bv(e);
            let pool = e.mem.alloc(0x18);
            match case.word(0) {
                0 => {
                    // handed_out < length -> reuse existing record
                    let arr = e.mem.alloc(8);
                    let rec = e.mem.alloc(0x44);
                    e.mem.set_u32(arr, rec);
                    e.mem.set_u32(pool + 4, arr);
                    e.mem.set_u16(pool + 8, 2);
                    e.mem.set_u16(pool + 0xa, 1);
                    e.mem.set_u16(pool + 0xc, 1);
                    e.mem.set_u16(pool + 0xe, 2);
                    e.mem.set_u32(pool + 0x10, 0);
                }
                1 => {
                    // handed_out == length < capacity -> alloc without grow
                    let arr = e.mem.alloc(16);
                    e.mem.set_u32(pool + 4, arr);
                    e.mem.set_u16(pool + 8, 4);
                    e.mem.set_u16(pool + 0xa, 0);
                    e.mem.set_u16(pool + 0xe, 2);
                    e.mem.set_u32(pool + 0x10, 0);
                }
                2 => {
                    // handed_out == length == capacity -> alloc + grow
                    let arr = e.mem.alloc(4);
                    e.mem.set_u32(pool + 4, arr);
                    e.mem.set_u16(pool + 8, 1);
                    e.mem.set_u16(pool + 0xa, 1);
                    e.mem.set_u16(pool + 0xe, 3);
                    e.mem.set_u32(pool + 0x10, 1);
                }
                _ => {
                    // OOM
                    e.mem.set_u32(OOM_FLAG, 1);
                    let arr = e.mem.alloc(16);
                    e.mem.set_u32(pool + 4, arr);
                    e.mem.set_u16(pool + 8, 4);
                    e.mem.set_u16(pool + 0xa, 0);
                    e.mem.set_u16(pool + 0xe, 2);
                    e.mem.set_u32(pool + 0x10, 0);
                }
            }
            let primary = e.mem.alloc(8);
            e.mem.set_u32(primary + 4, 3);
            vec![pool, primary]
        })
        .run()
        .assert_same();
}

#[test]
fn pick_query_traversal() {
    // 00e9c490: pick_object, 00e9c680: pick_switch_node, 00e9c6f0: pick_node
    Diff::new(entry!(
        0x00e9_c490,
        pick_query::pick_object(Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .setup(|e, case| {
        setup_bv(e);
        let origin = alloc_pt(e, [0.0, 0.0, 0.0]);
        let dir = alloc_pt(e, [1.0, 0.0, 0.0]);
        let pick = e.mem.alloc(0x40);
        let arr = e.mem.alloc(16);
        e.mem.set_u32(pick + 0x18 + 4, arr);
        e.mem.set_u16(pick + 0x18 + 8, 4);
        e.mem.set_u16(pick + 0x18 + 0xe, 2);
        let mode = case.word(0);
        if mode == 0 {
            return vec![origin, dir, pick, 0]; // null object
        }
        let obj = object(e, 0xd0);
        let sphere = e.mem.alloc(16);
        words(e, sphere, &[2.0f32.to_bits(), 0, 0, 1.0f32.to_bits()]);
        e.mem.set_u32(obj + 0x20, sphere);
        write_pt(e, obj + 0x8c, [3.0, 0.0, 0.0]);
        set_slot(e, obj, 0x0c, 0x00ff_5240); // IsNode -> 0 by default
        set_slot(e, obj, 0x1c, 0x00ff_5240); // IsTriBasedGeom -> 0 by default
        e.register(0x00ff_5240, |_, _| ret(0));
        match mode {
            1 => {
                // app-culled
                e.mem.set_u8(pick + 0x11, 1);
                e.mem.set_u8(obj + 0x30, 1);
            }
            2 => {
                // node with bit 21 set -> skipped
                set_slot(e, obj, 0x0c, 0x00ff_5244);
                e.register_double(0x00ff_5244, move |_, _| ret(obj));
                e.mem.set_u32(obj + 0x30, 1 << 21);
            }
            3 => {
                // ray misses bound, no bit 13
                words(e, sphere, &[0, 10.0f32.to_bits(), 0, 0.5f32.to_bits()]);
            }
            4 => {
                // ray misses bound, node has bit 13 -> enters pick_node -> find-first bound-only
                words(e, sphere, &[0, 10.0f32.to_bits(), 0, 0.5f32.to_bits()]);
                set_slot(e, obj, 0x0c, 0x00ff_5244);
                e.register_double(0x00ff_5244, move |_, _| ret(obj));
                e.mem.set_u32(obj + 0x30, 1 << 13);
                e.mem.set_u32(pick, 1);
                e.mem.set_u32(pick + 8, 0);
            }
            5 => {
                // first_class flag + RTTI 011f4a48 in front of ray
                e.mem.set_u8(0x0126_fa65, 1);
                set_slot(e, obj, 0x08, 0x00ff_5248);
                e.register(0x00ff_5248, |_, _| ret(0x011f_4a48));
            }
            6 => {
                // first_class flag + behind ray -> false
                e.mem.set_u8(0x0126_fa65, 1);
                write_pt(e, obj + 0x8c, [-3.0, 0.0, 0.0]);
                set_slot(e, obj, 0x08, 0x00ff_5248);
                e.register(0x00ff_5248, |_, _| ret(0x011f_4a48));
            }
            7 => {
                // second_class flag + RTTI 011f5f64 + intersect type 1 (writes hit point)
                e.mem.set_u8(0x0126_fa64, 1);
                e.mem.set_u32(pick + 8, 1);
                set_slot(e, obj, 0x08, 0x00ff_524c);
                e.register(0x00ff_524c, |_, _| ret(0x011f_5f64));
            }
            _ => {
                // neither class -> false
                set_slot(e, obj, 0x08, 0x00ff_5240);
            }
        }
        vec![origin, dir, pick, obj]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_c680,
        pick_query::pick_switch_node(Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        setup_bv(e);
        let origin = alloc_pt(e, [0.0, 0.0, 0.0]);
        let dir = alloc_pt(e, [1.0, 0.0, 0.0]);
        let pick = e.mem.alloc(0x40);
        let node = object(e, 0xd0);
        let child = object(e, 0xd0);
        set_slot(e, child, 0x0c, 0x00ff_5250);
        set_slot(e, child, 0x1c, 0x00ff_5250);
        e.register(0x00ff_5250, |_, _| ret(0));
        let children = e.mem.alloc(8);
        e.mem.set_u32(children, 0);
        e.mem.set_u32(children + 4, child);
        e.mem.set_u32(node + 0xa0, children);
        e.mem.set_u16(node + 0xa6, 2);
        match case.word(0) {
            0 => e.mem.set_u32(node + 0xb0, (-1i32) as u32), // negative index
            1 => {
                // pick_is_done -> true
                e.mem.set_u32(node + 0xb0, 1);
                e.mem.set_u32(pick, 1);
                e.mem.set_u32(pick + 4, 1);
                e.mem.set_u32(pick + 0x28, 1);
            }
            2 => e.mem.set_u32(node + 0xb0, 5), // past size
            3 => e.mem.set_u32(node + 0xb0, 0), // null child
            _ => e.mem.set_u32(node + 0xb0, 1), // valid active child
        }
        vec![origin, dir, pick, node]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_c6f0,
        pick_query::pick_node(Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_bv(e);
        let origin = alloc_pt(e, [0.0, 0.0, 0.0]);
        let dir = alloc_pt(e, [1.0, 0.0, 0.0]);
        let pick = e.mem.alloc(0x40);
        let arr = e.mem.alloc(16);
        e.mem.set_u32(pick + 0x18 + 4, arr);
        e.mem.set_u16(pick + 0x18 + 8, 4);
        e.mem.set_u16(pick + 0x18 + 0xe, 2);
        let node = object(e, 0xd0);
        let c0 = object(e, 0xd0);
        set_slot(e, c0, 0x0c, 0x00ff_5250);
        set_slot(e, c0, 0x1c, 0x00ff_5250);
        e.register(0x00ff_5250, |_, _| ret(0));
        let children = e.mem.alloc(8);
        e.mem.set_u32(children, 0);
        e.mem.set_u32(children + 4, c0);
        e.mem.set_u32(node + 0xa0, children);
        e.mem.set_u16(node + 0xa6, 2);
        match case.word(0) {
            0 => {
                // bound-only find-first shortcut
                e.mem.set_u32(pick, 1);
                e.mem.set_u32(pick + 8, 0);
            }
            1 => {
                // switch node RTTI chain -> pick_switch_node
                e.mem.set_u32(pick + 8, 1);
                let rtti = e.mem.alloc(8);
                e.mem.set_u32(rtti + 4, 0x011f_5eb4);
                set_slot(e, node, 0x08, 0x00ff_5254);
                e.register_double(0x00ff_5254, move |_, _| ret(rtti));
                e.mem.set_u32(node + 0xb0, 1);
            }
            2 => {
                // normal node, pick_is_done during loop
                e.mem.set_u32(pick, 1);
                e.mem.set_u32(pick + 4, 1);
                e.mem.set_u32(pick + 0x28, 1);
                e.mem.set_u32(pick + 8, 1);
                set_answers(e, node, 0, [0; 4]);
            }
            _ => {
                // normal node walking null + valid child
                e.mem.set_u32(pick + 8, 1);
                set_answers(e, node, 0, [0; 4]);
            }
        }
        vec![origin, dir, pick, node]
    })
    .run()
    .assert_same();
}

#[test]
fn pick_query_ray_bound_and_box_fit() {
    // 00eada70: ray_hits_bound (default sphere, inside, towards hit, towards miss, away)
    Diff::new(entry!(
        0x00ea_da70,
        pick_query::ray_hits_bound(Ptr, Ptr, Ptr) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        setup_bv(e);
        let holder = e.mem.alloc(0x24);
        let (use_sphere, origin, dir) = match case.word(0) {
            0 => (false, [0.5, 0.0, 0.0], [1.0, 0.0, 0.0]), // default sphere, inside
            1 => (true, [0.2, 0.2, 0.0], [1.0, 0.0, 0.0]),  // inside
            2 => (true, [-3.0, 0.2, 0.0], [1.0, 0.0, 0.0]), // towards, hits
            3 => (true, [-3.0, 2.0, 0.0], [1.0, 0.0, 0.0]), // towards, misses
            _ => (true, [3.0, 0.0, 0.0], [1.0, 0.0, 0.0]),  // away
        };
        if use_sphere {
            let s = e.mem.alloc(16);
            words(e, s, &[0, 0, 0, 1.0f32.to_bits()]);
            e.mem.set_u32(holder + 0x20, s);
        }
        vec![holder, alloc_pt(e, origin), alloc_pt(e, dir)]
    })
    .both_threads()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ea_da70,
        pick_query::ray_hits_bound(Ptr, Ptr, Ptr) -> bool
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let holder = e.mem.alloc(0x24);
        let s = e.mem.alloc(16);
        words(
            e,
            s,
            &[
                0.3f32.to_bits(),
                (-0.7f32).to_bits(),
                1.1f32.to_bits(),
                1.3f32.to_bits(),
            ],
        );
        e.mem.set_u32(holder + 0x20, s);
        vec![
            holder,
            alloc_pt(e, [-2.7, 0.4, 0.8]),
            alloc_pt(e, [0.89, -0.31, 0.13]),
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();

    // 00eadf30: fit_box_from_points (flat vs full 3D + ROUNDING_BY_THREAD)
    Diff::new(entry!(
        0x00ea_df30,
        pick_query::fit_box_from_points(Ptr, u32, Ptr)
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_bv(e);
        let bx = e.mem.alloc(0x3c);
        match case.word(0) {
            0 => {
                // single point (all extents <= 0 -> smallest extent 0.1)
                vec![bx, 1, alloc_pt(e, [1.0, 2.0, 3.0])]
            }
            1 => {
                // flat in Z
                let pts = e.mem.alloc(36);
                write_pt(e, pts, [0.0, 0.0, 1.0]);
                write_pt(e, pts + 12, [4.0, 1.0, 1.0]);
                write_pt(e, pts + 24, [2.0, -3.0, 1.0]);
                vec![bx, 3, pts]
            }
            _ => {
                // full 3D -> eigen decomposition
                let pts = e.mem.alloc(48);
                write_pt(e, pts, [-1.0, 0.5, 0.2]);
                write_pt(e, pts + 12, [2.3, -1.1, 0.9]);
                write_pt(e, pts + 24, [0.4, 3.2, -1.5]);
                write_pt(e, pts + 36, [-0.7, -0.3, 2.8]);
                vec![bx, 4, pts]
            }
        }
    })
    .both_threads()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ea_df30,
        pick_query::fit_box_from_points(Ptr, u32, Ptr)
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let bx = e.mem.alloc(0x3c);
        let pts = e.mem.alloc(48);
        write_pt(e, pts, [-1.3, 0.7, 0.19]);
        write_pt(e, pts + 12, [2.11, -1.37, 0.83]);
        write_pt(e, pts + 24, [0.43, 3.17, -1.49]);
        write_pt(e, pts + 36, [-0.67, -0.29, 2.71]);
        vec![bx, 4, pts]
    })
    .rounding_by_thread()
    .run()
    .assert_same();
}
