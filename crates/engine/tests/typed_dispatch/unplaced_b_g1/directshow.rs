//! Differential tests for batches `unplaced-b-005`..`007` (40 DirectShow functions: `009f9980`..`009fe960`).

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::dispatch::unplaced_b_g1::directshow;

use super::{
    alloc_sentinel, make_obj, make_vtable, map_rdata, register_allocator_stubs, register_win_stubs,
    write_wide, DispatchDiff, ROUNDING_BY_THREAD,
};

const VT_FN: u32 = 0x00fe_6000;

fn map_ds_globals(e: &mut Engine) {
    map_rdata(e);
    e.map(0x011f_3000, 0x1000);
    register_allocator_stubs(e, false);
    register_win_stubs(e);
}

#[test]
fn guid_equal_and_media_type_match_diff() {
    Diff::new(entry!(0x009f_9980, directshow::guid_equal(Ptr, Ptr) -> u32))
        .dispatch()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c: &Case| {
            let a = e.mem.alloc(16);
            let b = e.mem.alloc(16);
            for i in 0..16u32 {
                e.mem
                    .set_u8(a + i, (i as u8).wrapping_mul(11).wrapping_add(3));
                e.mem
                    .set_u8(b + i, (i as u8).wrapping_mul(11).wrapping_add(3));
            }
            match c.word(0) {
                0 => {}
                1 => e.mem.set_u8(b, 0xff),
                2 => e.mem.set_u8(b + 1, 0xff),
                3 => e.mem.set_u8(b + 2, 0xff),
                4 => e.mem.set_u8(b + 3, 0xff),
                5 => e.mem.set_u8(b + 7, 0xff),
                6 => e.mem.set_u8(b + 12, 0xff),
                _ => e.mem.set_u8(b + 15, 0xff),
            }
            vec![a, b]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x009f_9a80,
        directshow::media_type_matches_partial(Ptr, Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let a = alloc_sentinel(e, 0x48);
        let b = alloc_sentinel(e, 0x48);
        for off in [0u32, 0x10, 0x2c] {
            for i in 0..4u32 {
                e.mem.set_u32(a + off + i * 4, 0x100 + off + i);
                e.mem.set_u32(b + off + i * 4, 0x100 + off + i);
            }
        }
        let fa = e.mem.alloc(10);
        let fb = e.mem.alloc(10);
        for i in 0..10u32 {
            e.mem.set_u8(fa + i, 0x20 + i as u8);
            e.mem.set_u8(fb + i, 0x20 + i as u8);
        }
        e.mem.set_u32(a + 0x40, 10);
        e.mem.set_u32(b + 0x40, 10);
        e.mem.set_u32(a + 0x44, fa);
        e.mem.set_u32(b + 0x44, fb);
        match c.word(0) {
            0 => {}                        // full match (word + tail bytes)
            1 => e.mem.set_u32(b, 0x9999), // major mismatch
            2 => {
                for i in 0..4u32 {
                    e.mem.set_u32(b + i * 4, 0); // wildcard major
                }
            }
            3 => e.mem.set_u32(b + 0x10, 0x9999), // sub mismatch
            4 => {
                for i in 0..4u32 {
                    e.mem.set_u32(b + 0x2c + i * 4, 0); // wildcard format
                }
            }
            5 => e.mem.set_u32(b + 0x2c, 0x9999), // format mismatch
            6 => e.mem.set_u32(b + 0x40, 6),      // size mismatch
            7 => {
                e.mem.set_u32(a + 0x40, 0);
                e.mem.set_u32(b + 0x40, 0); // size 0 match
            }
            8 => e.mem.set_u8(fb + 2, 0xff), // differ in first word
            _ => e.mem.set_u8(fb + 9, 0xff), // differ in tail byte
        }
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn base_filter_join_and_run_diff() {
    Diff::new(entry!(
        0x009f_9e50,
        directshow::base_filter_join_graph(Ptr, Ptr, Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let this = alloc_sentinel(e, 0x40);
        e.mem.set_u32(this + 0x2c, 0x5100);
        e.mem
            .set_u32(this + 0x30, if c.word(1) != 0 { 0x5200 } else { 0 });
        let vt_sink = make_vtable(e, 0x20, &[(0x8, VT_FN)]);
        let sink = make_obj(e, 0x10, vt_sink);
        let vt_owner = make_vtable(e, 0x20, &[(0x0, VT_FN + 4)]);
        let owner = if c.word(0) == 0 {
            0
        } else {
            make_obj(e, 0x10, vt_owner)
        };
        let ok = c.word(0) == 1;
        e.register_double(VT_FN, |_, _| 0u32.into_ret());
        e.register_double(VT_FN + 4, move |e, a| {
            if ok {
                e.mem.set_u32(a[2], sink);
                0u32.into_ret()
            } else {
                0x8000_4002u32.into_ret()
            }
        });
        let name = if c.word(1) != 0 {
            write_wide(e, "AudioFilter")
        } else {
            0
        };
        vec![this, owner, name]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_b860,
        directshow::base_filter_run(Ptr, u64) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let mode = c.word(0);
        let filter = alloc_sentinel(e, 0x50);
        let this = filter + 0xc;
        let vt_filter = make_vtable(e, 0x30, &[(0x18, VT_FN), (0x1c, VT_FN + 4)]);
        let vt_iface = make_vtable(e, 0x30, &[(0x14, VT_FN + 8)]);
        let vt_pin = make_vtable(e, 0x30, &[(0x1c, VT_FN + 12)]);
        e.mem.set_u32(filter, vt_filter);
        e.mem.set_u32(this, vt_iface);
        e.mem.set_u32(this + 0x2c, 0x5100);
        e.mem.set_u32(
            this + 0x8,
            match mode {
                0 | 1 => 0,
                2 | 3 => 1,
                _ => 2,
            },
        );
        let pin0 = make_obj(e, 0x20, vt_pin);
        let pin1 = make_obj(e, 0x20, vt_pin);
        e.mem.set_u32(pin0 + 0x18, 0);
        e.mem.set_u32(pin1 + 0x18, 0x7777);
        e.register_double(VT_FN, |_, _| 2u32.into_ret());
        e.register_double(VT_FN + 4, move |_, a| {
            if a[1] == 0 { pin0 } else { pin1 }.into_ret()
        });
        e.register_double(VT_FN + 8, move |_, _| {
            if mode == 1 { 0x8000_4005u32 } else { 0 }.into_ret()
        });
        e.register_double(VT_FN + 12, move |_, _| {
            if mode == 3 { 0x8000_4005u32 } else { 0 }.into_ret()
        });
        vec![this, 0x1122_3344, 0x0000_0005]
    })
    .run()
    .assert_same();
}

#[test]
fn base_pin_check_segment_construct_diff() {
    Diff::new(entry!(
        0x009f_a350,
        directshow::base_pin_check_connect(Ptr, Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c: &Case| {
        let this = alloc_sentinel(e, 0x30);
        e.mem.set_u32(this + 0x1c, 1);
        let vt = make_vtable(e, 0x30, &[(0x24, VT_FN)]);
        let pin = make_obj(e, 0x20, vt);
        let dir = c.word(0);
        e.register_double(VT_FN, move |e, a| {
            e.mem.set_u32(a[1], dir);
            0u32.into_ret()
        });
        vec![this, pin]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_a520,
        directshow::base_pin_new_segment(Ptr, u32, u32, u32, u32, f64) -> u32
    ))
    .dispatch()
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c: &Case| {
        let this = alloc_sentinel(e, 0x90);
        let bits: u64 = match c.word(0) {
            0 => 1.375f64.to_bits(),
            1 => (-0.6875f64).to_bits(),
            _ => 0x7ff0_0000_0000_0001u64, // sNaN -> quieted
        };
        let lo = (bits & 0xffff_ffff) as u32;
        let hi = (bits >> 32) as u32;
        vec![this, 10, 20, 30, 40, lo, hi]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_c890,
        directshow::base_pin_construct(Ptr, Ptr, Ptr, Ptr, u32, Ptr, u32) -> Ptr
    ))
    .dispatch()
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let this = alloc_sentinel(e, 0xa0);
        let name = if c.word(0) != 0 {
            write_wide(e, "OutPin")
        } else {
            0
        };
        vec![this, 0, 0x6100, 0x6200, 0x6300, name, 1]
    })
    .run()
    .assert_same();
}

#[test]
fn media_sample_release_time_properties_diff() {
    Diff::new(entry!(
        0x009f_a5f0,
        directshow::media_sample_release(Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let mode = c.word(0);
        let vt_sample = make_vtable(e, 0x40, &[(0x38, VT_FN)]);
        let vt_alloc = make_vtable(e, 0x30, &[(0x20, VT_FN + 4)]);
        let alloc = alloc_sentinel(e, 0x20);
        e.mem.set_u32(alloc + 0xc, vt_alloc);
        let this = make_obj(e, 0x48, vt_sample);
        e.mem.set_u32(this + 0x4, if mode == 1 { 8 } else { 0 });
        e.mem.set_u32(this + 0x18, alloc);
        e.mem.set_u32(
            this + 0x44,
            match mode {
                0 | 1 => 1,
                2 => 3,
                _ => 0,
            },
        );
        e.register_double(VT_FN, |_, _| 0u32.into_ret());
        e.register_double(VT_FN + 4, |_, _| 0u32.into_ret());
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_a680,
        directshow::media_sample_get_time(Ptr, Ptr, Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 0x10, 0x100, 0x110]), Input::Of(&[0, 1])])
    .setup(|e, c: &Case| {
        let this = alloc_sentinel(e, 0x48);
        e.mem.set_u32(this + 0x4, c.word(0));
        e.mem
            .set_u32(this + 0x20, if c.word(1) != 0 { 0xffff_ffff } else { 1234 });
        e.mem.set_u32(this + 0x24, 5);
        e.mem.set_u32(this + 0x28, 5678);
        e.mem.set_u32(this + 0x2c, 6);
        let s = alloc_sentinel(e, 8);
        let t = alloc_sentinel(e, 8);
        vec![this, s, t]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_aa20,
        directshow::media_sample_set_properties(Ptr, u32, Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14,
    ])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let mode = c.word(0);
        let this = alloc_sentinel(e, 0x48);
        e.mem.set_u32(this + 0x4, 0x20);
        e.mem.set_u32(this + 0xc, 0x7000);
        e.mem.set_u32(this + 0x14, 0x200);
        let old_mt = alloc_sentinel(e, 0x48);
        e.mem.set_u32(old_mt + 0x3c, 0);
        e.mem.set_u32(old_mt + 0x40, 0);
        e.mem.set_u32(old_mt + 0x44, 0);
        e.mem
            .set_u32(this + 0x3c, if mode == 10 { old_mt } else { 0 });
        let new_mt = alloc_sentinel(e, 0x48);
        e.mem.set_u32(new_mt + 0x3c, 0);
        e.mem.set_u32(new_mt + 0x40, 0);
        e.mem.set_u32(new_mt + 0x44, 0);
        let prop = alloc_sentinel(e, 0x30);
        e.mem.set_u32(prop, 0x30);
        e.mem.set_u32(prop + 0x4, 7);
        e.mem.set_u32(prop + 0x8, 0x10);
        e.mem.set_u32(prop + 0xc, 0x100);
        e.mem.set_u32(prop + 0x10, 11);
        e.mem.set_u32(prop + 0x14, 12);
        e.mem.set_u32(prop + 0x18, 13);
        e.mem.set_u32(prop + 0x1c, 14);
        e.mem.set_u32(prop + 0x20, 99);
        e.mem.set_u32(prop + 0x24, new_mt);
        e.mem.set_u32(prop + 0x28, 0x7000);
        e.mem.set_u32(prop + 0x2c, 0x200);
        let (size, p) = match mode {
            0 => (2, prop), // size < 4
            1 => (0x30, 0), // null prop
            2 => {
                e.mem.set_u32(prop, 0x34);
                (0x30, prop) // declared > 0x30
            }
            3 => {
                e.mem.set_u32(prop + 0x8, 0x400);
                (0x30, prop) // bad flags
            }
            4 => (0x18, prop), // flag 0x10 & size < 0x20
            5 => {
                e.mem.set_u32(prop + 0x28, 0x8888);
                (0x30, prop) // buffer mismatch
            }
            6 => {
                e.mem.set_u32(prop + 0x2c, 0x100);
                (0x30, prop) // buffer_size mismatch
            }
            7 => {
                e.mem.set_u32(prop + 0xc, 0x300);
                (0x30, prop) // length > buffer_size
            }
            8 => {
                e.mem.set_u32(prop + 0x8, 0x8);
                e.mem.set_u32(prop + 0x24, 0);
                (0x30, prop) // null media_type
            }
            9 => (8, prop),
            12 => {
                e.mem.set_u32(prop + 8, 8);
                e.register_double(0x00fd_f460, |_, _| 0u32.into_ret());
                (0x30, prop)
            }
            13 => {
                e.mem.set_u32(prop + 8, 0);
                (0x18, prop)
            }
            14 => {
                e.mem.set_u32(prop, 4);
                (0x30, prop)
            } // size 8 branch
            10 => {
                e.mem.set_u32(prop + 0x8, 0x18);
                (0x30, prop) // full copy + replace old_mt
            }
            _ => {
                e.mem.set_u32(prop + 0x8, 0x10);
                (0x30, prop) // full without media_type
            }
        };
        vec![this, size, p]
    })
    .run()
    .assert_same();
}

#[test]
fn base_allocator_methods_diff() {
    Diff::new(entry!(
        0x009f_aca0,
        directshow::base_allocator_get_properties(Ptr, Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let obj = alloc_sentinel(e, 0x70);
        let this = obj + 0xc;
        e.mem.set_u32(this + 0x2c, 4);
        e.mem.set_u32(this + 0x34, 4096);
        e.mem.set_u32(this + 0x38, 16);
        e.mem.set_u32(this + 0x3c, 8);
        let out = if c.word(0) == 0 {
            0
        } else {
            alloc_sentinel(e, 0x10)
        };
        vec![this, out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_ad00,
        directshow::base_allocator_get_buffer(Ptr, Ptr, u32, u32, u32) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let mode = c.word(0);
        let obj = alloc_sentinel(e, 0x70);
        let this = obj + 0xc;
        let sample = alloc_sentinel(e, 0x48);
        e.mem.set_u32(sample + 0x1c, 0);
        e.mem.set_u32(this + 0x44, u32::from(mode != 0));
        e.mem
            .set_u32(this + 0x1c, if mode == 1 { sample } else { 0 });
        e.mem.set_u32(this + 0x20, u32::from(mode == 1));
        e.mem.set_u32(this + 0x24, 0x7700);
        e.mem.set_u32(this + 0x28, 0);
        let out = alloc_sentinel(e, 4);
        e.register_double(0x00fd_f1c8, move |e, _| {
            // Wake on wait: put sample onto free list so loop terminates on iteration 2.
            assert_eq!(e.mem.u32(this + 0x28), 1);
            e.mem.set_u32(this + 0x1c, sample);
            e.mem.set_u32(this + 0x20, 1);
            0u32.into_ret()
        });
        vec![this, out, 0, 0, if mode == 2 { 4 } else { 0 }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_ada0,
        directshow::base_allocator_set_notify(Ptr, Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let obj = alloc_sentinel(e, 0x70);
        let this = obj + 0xc;
        let vt = make_vtable(e, 0x20, &[(0x4, VT_FN), (0x8, VT_FN + 4)]);
        let n1 = make_obj(e, 0x10, vt);
        let n2 = make_obj(e, 0x10, vt);
        e.mem
            .set_u32(this + 0x4c, if c.word(0) != 0 { n1 } else { 0 });
        e.register_double(VT_FN, |_, _| 2u32.into_ret());
        e.register_double(VT_FN + 4, |_, _| 0u32.into_ret());
        vec![this, if c.word(1) != 0 { n2 } else { 0 }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_ae30,
        directshow::base_allocator_get_free_count(Ptr, Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let obj = alloc_sentinel(e, 0x70);
        let this = obj + 0xc;
        e.mem.set_u32(this + 0x20, 2 + c.word(0));
        e.mem.set_u32(this + 0x2c, 8);
        e.mem.set_u32(this + 0x30, 5);
        let out = alloc_sentinel(e, 4);
        vec![this, out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_ae90,
        directshow::base_allocator_commit(Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let mode = c.word(0);
        let obj = alloc_sentinel(e, 0x70);
        let this = obj + 0xc;
        let vt_obj = make_vtable(e, 0x20, &[(0x14, VT_FN)]);
        let vt_iface = make_vtable(e, 0x20, &[(0x4, VT_FN + 4)]);
        e.mem.set_u32(obj, vt_obj);
        e.mem.set_u32(this, vt_iface);
        e.mem.set_u32(this + 0x44, u32::from(mode == 0));
        e.mem.set_u32(this + 0x48, u32::from(mode == 1));
        e.register_double(VT_FN, move |_, _| {
            if mode == 3 { 0x8007_000eu32 } else { 0 }.into_ret()
        });
        e.register_double(VT_FN + 4, |_, _| 2u32.into_ret());
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_af50,
        directshow::base_allocator_decommit(Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let mode = c.word(0);
        let obj = alloc_sentinel(e, 0x70);
        let this = obj + 0xc;
        let vt_obj = make_vtable(e, 0x20, &[(0x10, VT_FN)]);
        let vt_iface = make_vtable(e, 0x20, &[(0x8, VT_FN + 4)]);
        e.mem.set_u32(obj, vt_obj);
        e.mem.set_u32(this, vt_iface);
        e.mem.set_u32(this + 0x44, u32::from(mode != 0));
        e.mem.set_u32(this + 0x48, 0);
        e.mem.set_u32(this + 0x20, if mode == 1 { 2 } else { 4 });
        e.mem.set_u32(this + 0x30, 4);
        e.mem.set_u32(obj + 0x30, 0x7800);
        e.mem.set_u32(obj + 0x34, 1);
        e.register_double(VT_FN, |_, _| 0u32.into_ret());
        e.register_double(VT_FN + 4, |_, _| 0u32.into_ret());
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_b050,
        directshow::base_allocator_set_properties(Ptr, Ptr, Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let mode = c.word(0);
        let obj = alloc_sentinel(e, 0x70);
        let this = obj + 0xc;
        e.mem.set_u32(this + 0x44, u32::from(mode == 3));
        e.mem.set_u32(this + 0x20, if mode == 4 { 1 } else { 4 });
        e.mem.set_u32(this + 0x30, 4);
        let req = alloc_sentinel(e, 0x10);
        e.mem.set_u32(req, 4);
        e.mem.set_u32(req + 4, if mode == 5 { 100 } else { 124 });
        e.mem.set_u32(
            req + 8,
            match mode {
                1 => 0,
                2 => 0x2_0000,
                _ => 16,
            },
        );
        e.mem.set_u32(req + 0xc, 4);
        let act = if mode == 0 {
            0
        } else {
            alloc_sentinel(e, 0x10)
        };
        vec![this, req, act]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_c480,
        directshow::base_allocator_release_buffer(Ptr, Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let mode = c.word(0);
        let obj = alloc_sentinel(e, 0x70);
        let this = obj + 0xc;
        let vt_obj = make_vtable(e, 0x20, &[(0x10, VT_FN)]);
        let vt_iface = make_vtable(e, 0x20, &[(0x8, VT_FN + 4)]);
        let vt_notify = make_vtable(e, 0x20, &[(0xc, VT_FN + 8)]);
        let notify = make_obj(e, 0x10, vt_notify);
        e.mem.set_u32(obj, vt_obj);
        e.mem.set_u32(this, vt_iface);
        e.mem.set_u32(this + 0x1c, 0);
        e.mem.set_u32(this + 0x20, 3);
        e.mem.set_u32(this + 0x28, u32::from(mode >= 2));
        e.mem.set_u32(this + 0x30, 4);
        e.mem.set_u32(this + 0x48, u32::from(mode == 3));
        e.mem
            .set_u32(this + 0x4c, if mode >= 2 { notify } else { 0 });
        e.mem.set_u32(obj + 0x30, 0x7800);
        e.mem.set_u32(obj + 0x34, u32::from(mode >= 2));
        let sample = if mode == 0 {
            0
        } else {
            alloc_sentinel(e, 0x48)
        };
        e.register_double(VT_FN, |_, _| 0u32.into_ret());
        e.register_double(VT_FN + 4, |_, _| 0u32.into_ret());
        e.register_double(VT_FN + 8, |_, _| 0u32.into_ret());
        vec![this, sample]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_cc60,
        directshow::mem_allocator_alloc(Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let mode = c.word(0);
        if mode == 3 {
            register_allocator_stubs(e, true);
        }
        let this = alloc_sentinel(e, 0x68);
        e.mem.set_u32(this + 0x28, 0);
        e.mem.set_u32(this + 0x2c, 0);
        e.mem.set_u32(this + 0x38, if mode == 0 { 0 } else { 3 });
        e.mem.set_u32(this + 0x3c, 0);
        e.mem.set_u32(this + 0x40, if mode == 0 { 0 } else { 57 });
        e.mem.set_u32(this + 0x44, 16);
        e.mem.set_u32(this + 0x48, 4);
        e.mem.set_u32(this + 0x4c, u32::from(mode != 1));
        e.mem
            .set_u32(this + 0x60, if mode == 4 { 0x9900 } else { 0 });
        if mode == 2 {
            e.register_double(0x00fd_f114, |_, _| 0u32.into_ret());
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn filter_mapper_and_register_diff() {
    Diff::new(entry!(
        0x009f_b290,
        directshow::filter_mapper_apply(Ptr, Ptr, u32) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let mode = c.word(0);
        let vt_map = make_vtable(
            e,
            0x28,
            &[
                (0xc, VT_FN),
                (0x14, VT_FN + 4),
                (0x18, VT_FN + 8),
                (0x1c, VT_FN + 12),
            ],
        );
        let mapper = make_obj(e, 0x10, vt_map);
        let g = e.mem.alloc(16);
        for i in 0..4u32 {
            e.mem.set_u32(g + i * 4, 0x200 + i);
        }
        let types = alloc_sentinel(e, 16);
        for i in 0..2u32 {
            e.mem.set_u32(types + i * 8, g);
            e.mem.set_u32(types + i * 8 + 4, g);
        }
        let pins = alloc_sentinel(e, 0x48);
        for p in 0..2u32 {
            let base = pins + p * 0x24;
            e.mem.set_u32(base, 0x5100 + p);
            e.mem.set_u32(base + 4, 0);
            e.mem.set_u32(base + 8, p);
            e.mem.set_u32(base + 0xc, 0);
            e.mem.set_u32(base + 0x10, 0);
            e.mem.set_u32(base + 0x14, g);
            e.mem.set_u32(base + 0x18, 0);
            e.mem.set_u32(base + 0x1c, 2);
            e.mem.set_u32(base + 0x20, types);
        }
        let setup = alloc_sentinel(e, 0x18);
        e.mem.set_u32(setup, g);
        e.mem.set_u32(setup + 4, 0x5000);
        e.mem.set_u32(setup + 8, 0x0020_0000);
        e.mem.set_u32(setup + 0xc, 2);
        e.mem.set_u32(setup + 0x10, pins);
        e.register_double(VT_FN, |_, _| 0u32.into_ret());
        e.register_double(VT_FN + 4, move |_, _| {
            if mode == 3 { 0x8000_4005u32 } else { 0 }.into_ret()
        });
        e.register_double(VT_FN + 8, move |_, _| {
            if mode == 4 { 0x8000_4005u32 } else { 0 }.into_ret()
        });
        e.register_double(VT_FN + 12, move |_, _| {
            if mode == 1 { 0x8007_0002u32 } else { 0 }.into_ret()
        });
        let reg = u32::from(mode >= 2);
        vec![if mode == 0 { 0 } else { setup }, mapper, reg]
    })
    .run()
    .assert_same();

    let setup_reg = |e: &mut Engine, mode: u32| -> Vec<u32> {
        map_ds_globals(e);
        let obj = alloc_sentinel(e, 0x40);
        let this = obj + 0x10;
        let vt_obj = make_vtable(e, 0x28, &[(0x20, VT_FN)]);
        let vt_map = make_vtable(
            e,
            0x28,
            &[(0x8, VT_FN + 4), (0xc, VT_FN + 8), (0x1c, VT_FN + 12)],
        );
        e.mem.set_u32(obj, vt_obj);
        let mapper = make_obj(e, 0x10, vt_map);
        let g = e.mem.alloc(16);
        let setup = alloc_sentinel(e, 0x18);
        e.mem.set_u32(setup, g);
        e.mem.set_u32(setup + 4, 0x5000);
        e.mem.set_u32(setup + 8, 1);
        e.mem.set_u32(setup + 0xc, 0);
        e.mem.set_u32(setup + 0x10, 0);
        e.register_double(VT_FN, move |_, _| {
            if mode == 0 { 0u32 } else { setup }.into_ret()
        });
        e.register_double(VT_FN + 4, |_, _| 0u32.into_ret());
        e.register_double(VT_FN + 8, |_, _| 0u32.into_ret());
        e.register_double(VT_FN + 12, move |_, _| {
            if mode == 3 { 0x8007_0002u32 } else { 0 }.into_ret()
        });
        e.register_double(0x00fd_f46c, move |e, a| {
            if mode == 1 {
                0x8000_4005u32.into_ret()
            } else {
                e.mem.set_u32(a[4], mapper);
                0u32.into_ret()
            }
        });
        vec![this]
    };

    Diff::new(entry!(
        0x009f_ba40,
        directshow::base_filter_register(Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(move |e, c: &Case| setup_reg(e, c.word(0)))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_bab0,
        directshow::base_filter_unregister(Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(move |e, c: &Case| setup_reg(e, c.word(0)))
    .run()
    .assert_same();
}

#[test]
fn enum_and_agree_media_types_diff() {
    Diff::new(entry!(
        0x009f_bcc0,
        directshow::enum_media_types_next(Ptr, u32, Ptr, Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let mode = c.word(0);
        let vt_pin = make_vtable(e, 0x40, &[(0x10, VT_FN), (0x34, VT_FN + 4)]);
        let pin = make_obj(e, 0x20, vt_pin);
        let this = alloc_sentinel(e, 0x20);
        e.mem.set_u32(this + 4, 0);
        e.mem.set_u32(this + 8, pin);
        e.mem.set_u32(this + 0xc, 7);
        let types = alloc_sentinel(e, 16);
        let fetched = alloc_sentinel(e, 4);
        e.register_double(VT_FN, move |_, _| {
            if mode == 1 { 8u32 } else { 7u32 }.into_ret()
        });
        e.register_double(VT_FN + 4, |e, a| {
            let pos = a[1];
            if pos >= 2 {
                return 1u32.into_ret();
            }
            assert!(pos < 2);
            e.mem.set_u32(a[2], 0x300 + pos);
            0u32.into_ret()
        });
        if mode == 5 {
            e.register_double(0x00fd_f460, |_, _| 0u32.into_ret());
        }
        match mode {
            0 => vec![this, 2, 0, fetched],
            1 => vec![this, 2, types, fetched],
            2 => vec![this, 2, types, 0],
            3 => vec![this, 2, types, fetched],
            4 => vec![this, 3, types, fetched],
            _ => vec![this, 1, types, fetched],
        }
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_bfc0,
        directshow::base_pin_try_media_types(Ptr, Ptr, Ptr, Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let mode = c.word(0);
        let this_vt = make_vtable(
            e,
            0x50,
            &[
                (0x20, VT_FN + 16),
                (0x24, VT_FN + 20),
                (0x28, VT_FN + 20),
                (0x2c, VT_FN + 20),
                (0x30, VT_FN + 20),
            ],
        );
        let this = make_obj(e, 0x90, this_vt);
        e.mem.set_u32(this + 0x18, 0);
        let recv_vt = make_vtable(
            e,
            0x20,
            &[(4, VT_FN + 24), (8, VT_FN + 24), (0x10, VT_FN + 24)],
        );
        let receiver = make_obj(e, 0x20, recv_vt);
        let enum_vt = make_vtable(e, 0x20, &[(0xc, VT_FN), (0x14, VT_FN + 4)]);
        let enumerator = make_obj(e, 0x10, enum_vt);
        let step_cell = e.mem.alloc(8);
        e.mem.set_u32(step_cell, 0);
        let mt_req = alloc_sentinel(e, 0x48);
        for i in 0..4u32 {
            e.mem.set_u32(mt_req + i * 4, 0x111 + i);
            e.mem.set_u32(mt_req + 0x10 + i * 4, 0);
            e.mem.set_u32(mt_req + 0x2c + i * 4, 0);
        }
        e.register_double(VT_FN + 4, move |_, _| {
            if mode == 0 { 0x8000_4005u32 } else { 0 }.into_ret()
        });
        e.register_double(VT_FN, move |e, a| {
            let s = e.mem.u32(step_cell);
            if s >= 3 {
                return 1u32.into_ret();
            }
            e.mem.set_u32(step_cell, s + 1);
            let mt = alloc_sentinel(e, 0x48);
            e.mem.set_u32(mt + 0x3c, 0);
            e.mem.set_u32(mt + 0x40, 0);
            e.mem.set_u32(mt + 0x44, 0);
            for i in 0..4u32 {
                e.mem
                    .set_u32(mt + i * 4, if s == 0 { 0x999 } else { 0x111 + i });
            }
            e.mem.set_u32(step_cell + 4, a[2]);
            e.mem.set_u32(a[2], mt);
            e.mem.set_u32(a[3], 1);
            0u32.into_ret()
        });
        // Reject the second type with a specific error, then let mode 2 connect.
        e.register_double(VT_FN + 16, move |e, _| {
            let s = e.mem.u32(step_cell);
            if s == 2 {
                let slot = e.mem.u32(step_cell + 4);
                let replacement = e.mem.alloc(0x48);
                e.mem.set_u32(slot, replacement);
                0x8004_020eu32.into_ret()
            } else if mode == 2 {
                0u32.into_ret()
            } else {
                0x8000_4005u32.into_ret()
            }
        });
        e.register_double(VT_FN + 20, |_, _| 0u32.into_ret());
        e.register_double(VT_FN + 24, |_, _| 0u32.into_ret());
        let mt_arg = if mode == 3 { 0 } else { mt_req };
        vec![this, receiver, mt_arg, enumerator]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_c0b0,
        directshow::base_pin_agree_media_type(Ptr, Ptr, Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let mode = c.word(0);
        let this_vt = make_vtable(
            e,
            0x50,
            &[
                (0x20, VT_FN + 16),
                (0x24, VT_FN + 20),
                (0x28, VT_FN + 20),
                (0x2c, VT_FN + 20),
                (0x30, VT_FN + 20),
            ],
        );
        let self_iface_vt = make_vtable(e, 0x40, &[(0x30, VT_FN + 4)]);
        let recv_vt = make_vtable(
            e,
            0x40,
            &[
                (4, VT_FN + 24),
                (8, VT_FN + 24),
                (0x10, VT_FN + 24),
                (0x30, VT_FN),
            ],
        );
        let enum_vt = make_vtable(
            e,
            0x20,
            &[(0x8, VT_FN + 8), (0xc, VT_FN + 12), (0x14, VT_FN + 28)],
        );
        let this = make_obj(e, 0x90, this_vt);
        e.mem.set_u32(this + 0x18, 0);
        e.mem.set_u32(this + 0xc, self_iface_vt);
        e.mem.set_u8(this + 0x26, 0);
        let receiver = make_obj(e, 0x20, recv_vt);
        let enumerator = make_obj(e, 0x10, enum_vt);
        let mt = alloc_sentinel(e, 0x48);
        for i in 0..4u32 {
            e.mem
                .set_u32(mt + i * 4, if mode == 0 { 0x111 + i } else { 0 });
            e.mem
                .set_u32(mt + 0x2c + i * 4, if mode == 0 { 0x222 + i } else { 0 });
        }
        let flag_addr = this + 0x26;
        // The receiver can change which pin supplies the next enumerator.
        e.register_double(VT_FN, move |e, a| {
            if mode == 3 {
                e.mem.set_u8(flag_addr, 1);
            }
            e.mem.set_u32(a[1], enumerator);
            0u32.into_ret()
        });
        e.register_double(VT_FN + 4, move |e, a| {
            e.mem.set_u32(a[1], enumerator);
            0u32.into_ret()
        });
        e.register_double(VT_FN + 8, |_, _| 0u32.into_ret());
        e.register_double(VT_FN + 12, |_, _| 1u32.into_ret());
        e.register_double(VT_FN + 16, |_, _| 0u32.into_ret());
        e.register_double(VT_FN + 20, |_, _| 0u32.into_ret());
        e.register_double(VT_FN + 24, |_, _| 0u32.into_ret());
        e.register_double(VT_FN + 28, move |_, _| {
            if mode == 2 { 0x8004_020eu32 } else { 0 }.into_ret()
        });
        vec![this, receiver, if mode == 1 { 0 } else { mt }]
    })
    .run()
    .assert_same();
}

#[test]
fn wide_strings_lists_and_allocator_factory_diff() {
    Diff::new(entry!(
        0x009f_cff0,
        directshow::wide_string_copy_n(Ptr, Ptr, u32) -> Ptr
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 3, 8])])
    .setup(|e, c: &Case| {
        let src = write_wide(e, "Hello");
        let dst = alloc_sentinel(e, 20);
        vec![dst, src, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_d030,
        directshow::wide_string_cmp(Ptr, Ptr) -> i32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c: &Case| {
        let (sa, sb) = match c.word(0) {
            0 => ("Alpha", "Alpha"),
            1 => ("Alpha", "Alpib"),
            2 => ("Beta", "Alpha"),
            _ => ("Hi", "Hi!"),
        };
        vec![write_wide(e, sa), write_wide(e, sb)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_d080,
        directshow::wide_string_len(Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c: &Case| {
        let s = if c.word(0) == 0 { "" } else { "FalloutNV" };
        vec![write_wide(e, s)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_d1c0,
        directshow::base_list_find(Ptr, Ptr) -> Ptr
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c: &Case| {
        let list = alloc_sentinel(e, 0x18);
        let n2 = alloc_sentinel(e, 0xc);
        e.mem.set_u32(n2, 0);
        e.mem.set_u32(n2 + 4, 0);
        e.mem.set_u32(n2 + 8, 0x2222);
        let n1 = alloc_sentinel(e, 0xc);
        e.mem.set_u32(n1, 0);
        e.mem.set_u32(n1 + 4, n2);
        e.mem.set_u32(n1 + 8, 0x1111);
        e.mem.set_u32(list, if c.word(0) == 0 { 0 } else { n1 });
        let target = match c.word(0) {
            1 => 0x2222,
            _ => 0x9999,
        };
        vec![list, target]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_d2d0,
        directshow::base_list_add_tail_list(Ptr, Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        if c.word(0) == 2 {
            register_allocator_stubs(e, true);
        }
        let dst = alloc_sentinel(e, 0x18);
        e.mem.set_u32(dst, 0);
        e.mem.set_u32(dst + 4, 0);
        e.mem.set_u32(dst + 8, 0);
        e.mem.set_u32(dst + 0xc, 0);
        e.mem.set_u32(dst + 0x10, 0);
        e.mem.set_u32(dst + 0x14, 0);
        let src = alloc_sentinel(e, 0x18);
        let n2 = alloc_sentinel(e, 0xc);
        e.mem.set_u32(n2 + 4, 0);
        e.mem.set_u32(n2 + 8, 0x2222);
        let n1 = alloc_sentinel(e, 0xc);
        e.mem.set_u32(n1 + 4, n2);
        e.mem.set_u32(n1 + 8, 0x1111);
        e.mem.set_u32(src, if c.word(0) == 0 { 0 } else { n1 });
        vec![dst, src]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_d5a0,
        directshow::create_memory_allocator(Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        if c.word(0) == 2 {
            register_allocator_stubs(e, true);
        }
        let mode = c.word(0);
        e.register_double(0x00fd_f0b4, move |_, _| u32::from(mode != 3).into_ret());
        e.mem.set_u32(0x0109_3cf8, VT_FN);
        e.mem.set_u32(0x0109_3d28 + 0xc, VT_FN + 4);
        e.register_double(VT_FN, move |e, a| {
            if mode == 4 {
                return 0x8000_4002u32.into_ret();
            }
            e.mem.set_u32(a[2], a[0]);
            0u32.into_ret()
        });
        e.register_double(VT_FN + 4, |_, _| 0u32.into_ret());
        let out = if c.word(0) == 0 {
            0
        } else {
            alloc_sentinel(e, 4)
        };
        vec![out]
    })
    .run()
    .assert_same();
}

#[test]
fn async_output_pin_and_io_diff() {
    let setup_pin = |e: &mut Engine, mode: u32| -> (u32, u32) {
        map_ds_globals(e);
        let vt_file = make_vtable(
            e,
            0x20,
            &[
                (0xc, VT_FN),
                (0x10, VT_FN + 4),
                (0x8, VT_FN + 24),
                (4, VT_FN + 28),
                (0x14, VT_FN + 32),
                (0x18, VT_FN + 36),
            ],
        );
        let file = make_obj(e, 0x10, vt_file);
        let reader = alloc_sentinel(e, 0x90);
        e.mem.set_u32(reader + 0x18, file);
        e.mem.set_u32(reader + 0x34, 0);
        e.mem.set_u32(reader + 0x38, 0);
        e.mem.set_u32(reader + 0x3c, 0);
        e.mem.set_u32(reader + 0x40, 0);
        e.mem.set_u32(reader + 0x44, 0);
        e.mem.set_u32(reader + 0x48, 0);
        e.mem.set_u32(reader + 0x4c, 0);
        e.mem.set_u32(reader + 0x50, 0);
        e.mem.set_u32(reader + 0x5c, 0);
        e.mem.set_u32(reader + 0x60, 0);
        e.mem.set_u32(reader + 0x64, 0);
        e.mem.set_u32(reader + 0x68, 0x7100);
        e.mem.set_u32(reader + 0x6c, 0x7200);
        e.mem.set_u32(reader + 0x70, 0);
        e.mem.set_u32(reader + 0x74, 0);
        e.mem.set_u32(reader + 0x78, 0x7300);
        e.mem.set_u32(reader + 0x7c, 0x7400);
        e.mem.set_u32(reader + 0x80, 0x7500);
        let pin = alloc_sentinel(e, 0xb0);
        e.mem.set_u32(pin + 0xa4, reader);
        let vt_sample = make_vtable(
            e,
            0x38,
            &[
                (0xc, VT_FN + 8),
                (0x14, VT_FN + 12),
                (0x18, VT_FN + 16),
                (0x30, VT_FN + 20),
            ],
        );
        let sample = make_obj(e, 0x48, vt_sample);
        e.register_double(VT_FN, move |_, _| {
            if mode == 5 { 4000u64 } else { 4096 }.into_ret()
        });
        e.register_double(VT_FN + 4, |_, _| 512u32.into_ret());
        e.register_double(VT_FN + 8, move |e, a| {
            if mode == 3 {
                return 0x8000_4005u32.into_ret();
            }
            e.mem.set_u32(a[1], 0x8000);
            0u32.into_ret()
        });
        e.register_double(VT_FN + 12, move |e, a| {
            if mode == 1 {
                return 0x8000_4005u32.into_ret();
            }
            let end_bytes: u64 = match mode {
                2 => 5000,
                5 => 4096,
                _ => 2048,
            };
            e.mem.set_u64(a[1], 512 * 10_000_000);
            e.mem.set_u64(a[2], end_bytes * 10_000_000);
            0u32.into_ret()
        });
        e.register_double(VT_FN + 16, |_, _| 0u32.into_ret());
        e.register_double(VT_FN + 20, |_, _| 0u32.into_ret());
        e.register_double(VT_FN + 24, |e, a| {
            assert_eq!(a[1], 0x8000);
            e.mem.set_u32(a[4], a[2]);
            0u32.into_ret()
        });
        e.register_double(VT_FN + 28, |_, a| {
            assert_eq!(&a[1..], &[512, 0]);
            0u32.into_ret()
        });
        e.register_double(VT_FN + 32, |_, _| Ret::default());
        e.register_double(VT_FN + 36, |_, _| Ret::default());
        (pin, sample)
    };

    Diff::new(entry!(
        0x009f_d7f0,
        directshow::async_output_pin_request(Ptr, Ptr, u32) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(move |e, c: &Case| {
        let mode = c.word(0);
        let (pin, sample) = setup_pin(e, mode);
        vec![pin, if mode == 0 { 0 } else { sample }, 0xabc]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_d970,
        directshow::async_output_pin_sync_read_aligned(Ptr, Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(move |e, c: &Case| {
        let mode = c.word(0);
        let (pin, sample) = setup_pin(e, mode);
        vec![pin, if mode == 0 { 0 } else { sample }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_daf0,
        directshow::async_output_pin_wait_for_next(Ptr, u32, Ptr, Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(move |e, c: &Case| {
        let mode = c.word(0);
        let (pin, sample) = setup_pin(e, mode);
        let reader = e.mem.u32(pin + 0xa4);
        let req = alloc_sentinel(e, 0x28);
        e.mem.set_u32(req + 0x14, 1024);
        e.mem.set_u32(req + 0x1c, sample);
        e.mem.set_u32(req + 0x20, 0x55);
        e.mem.set_u32(req + 0x24, 0);
        let node = alloc_sentinel(e, 0xc);
        e.mem.set_u32(node, 0);
        e.mem.set_u32(node + 4, 0);
        e.mem.set_u32(node + 8, req);
        e.mem.set_u32(reader + 0x50, node);
        e.mem.set_u32(reader + 0x54, node);
        e.mem.set_u32(reader + 0x58, 1);
        e.register_double(0x00fd_f1c8, move |_, _| {
            if mode == 1 { 0x102u32 } else { 0 }.into_ret()
        });
        let out = if mode == 0 { 0 } else { alloc_sentinel(e, 4) };
        let user = alloc_sentinel(e, 4);
        vec![pin, 500, out, user]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_e090,
        directshow::async_io_length(Ptr, Ptr, Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c: &Case| {
        let vt = make_vtable(e, 0x20, &[(0xc, VT_FN)]);
        let file = make_obj(e, 0x10, vt);
        let this = alloc_sentinel(e, 0x20);
        e.mem.set_u32(this + 0x18, file);
        e.register_double(VT_FN, |_, _| 0x0000_0003_1234_5678u64.into_ret());
        let out = if c.word(0) == 0 {
            0
        } else {
            alloc_sentinel(e, 8)
        };
        let other = alloc_sentinel(e, 8);
        vec![this, out, other]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_e570,
        directshow::async_io_wait_for_next(Ptr, u32, Ptr, Ptr, Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let mode = c.word(0);
        let vt_file = make_vtable(e, 0x20, &[(0xc, VT_FN)]);
        let file = make_obj(e, 0x10, vt_file);
        let this = alloc_sentinel(e, 0x90);
        e.mem.set_u32(this + 0x18, file);
        e.mem.set_u32(this + 0x34, u32::from(mode == 2));
        e.mem.set_u32(this + 0x50, 0);
        e.mem.set_u32(this + 0x54, 0);
        e.mem.set_u32(this + 0x58, 0);
        e.mem.set_u32(this + 0x5c, 0);
        e.mem.set_u32(this + 0x60, 0);
        e.mem.set_u32(this + 0x64, 0);
        e.mem.set_u32(this + 0x6c, 0x7200);
        e.mem.set_u32(this + 0x74, 0);
        if mode >= 4 {
            let req = alloc_sentinel(e, 0x28);
            e.mem.set_u32(req + 0x8, 512);
            e.mem.set_u32(req + 0xc, 0);
            e.mem.set_u32(req + 0x14, 512);
            e.mem.set_u32(req + 0x1c, 0x8100);
            e.mem.set_u32(req + 0x20, 0x8200);
            e.mem.set_u32(req + 0x24, 1);
            let node = alloc_sentinel(e, 0xc);
            e.mem.set_u32(node, 0);
            e.mem.set_u32(node + 4, 0);
            e.mem.set_u32(node + 8, req);
            e.mem.set_u32(this + 0x50, node);
            e.mem.set_u32(this + 0x54, node);
            e.mem.set_u32(this + 0x58, 1);
        }
        e.register_double(VT_FN, move |_, _| {
            if mode == 4 { 1024u64 } else { 2048u64 }.into_ret()
        });
        let tries = e.mem.alloc(4);
        e.mem.set_u32(tries, 0);
        e.register_double(0x00fd_f1c8, move |e, _| {
            let n = e.mem.u32(tries);
            assert!(n < 2, "unexpected retry after timeout");
            e.mem.set_u32(tries, n + 1);
            if mode == 1 || (mode == 3 && n >= 1) {
                0x102u32.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        let s = if mode == 0 { 0 } else { alloc_sentinel(e, 4) };
        let u = alloc_sentinel(e, 4);
        let l = alloc_sentinel(e, 4);
        vec![this, 250, s, u, l]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_e690,
        directshow::async_io_begin_flush(Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let this = alloc_sentinel(e, 0x90);
        let req = alloc_sentinel(e, 0x28);
        let node = alloc_sentinel(e, 0xc);
        e.mem.set_u32(node, 0);
        e.mem.set_u32(node + 4, 0);
        e.mem.set_u32(node + 8, req);
        e.mem.set_u32(this + 0x38, node);
        e.mem.set_u32(this + 0x3c, node);
        e.mem.set_u32(this + 0x40, 1);
        e.mem.set_u32(this + 0x44, 0);
        e.mem.set_u32(this + 0x48, 0);
        e.mem.set_u32(this + 0x4c, 0);
        e.mem.set_u32(this + 0x50, 0);
        e.mem.set_u32(this + 0x54, 0);
        e.mem.set_u32(this + 0x58, 0);
        e.mem.set_u32(this + 0x5c, 0);
        e.mem.set_u32(this + 0x60, 0);
        e.mem.set_u32(this + 0x64, 0);
        e.mem.set_u32(this + 0x68, 0x7100);
        e.mem.set_u32(this + 0x6c, 0x7200);
        e.mem
            .set_u32(this + 0x70, if c.word(0) != 0 { 2 } else { 0 });
        e.mem.set_u32(this + 0x74, 0);
        e.mem.set_u32(this + 0x78, 0x7300);
        e.register_double(0x00fd_f1c8, move |e, _| {
            let cur = e.mem.u32(this + 0x70);
            if cur > 0 {
                e.mem.set_u32(this + 0x70, cur - 1);
            }
            0u32.into_ret()
        });
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009f_e780,
        directshow::async_io_start_thread(Ptr) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let mode = c.word(0);
        let this = alloc_sentinel(e, 0x90);
        e.mem.set_u32(this + 0x7c, 0x7400);
        e.mem
            .set_u32(this + 0x80, if mode == 0 { 0x8888 } else { 0 });
        e.register_double(0x00fd_f124, move |_, _| {
            if mode == 1 { 0x9999u32 } else { 0 }.into_ret()
        });
        e.register_double(0x00fd_f094, move |_, _| {
            if mode == 2 { 5u32 } else { 0x8000_0001u32 }.into_ret()
        });
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x009f_e870, directshow::async_io_destruct(Ptr)))
        .dispatch()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c: &Case| {
            map_ds_globals(e);
            let this = alloc_sentinel(e, 0x90);
            for off in [
                0x38u32, 0x3c, 0x40, 0x44, 0x48, 0x4c, 0x50, 0x54, 0x58, 0x5c, 0x60, 0x64, 0x70,
                0x74, 0x80,
            ] {
                e.mem.set_u32(this + off, 0);
            }
            e.mem.set_u32(this + 0x68, 0x7100);
            e.mem.set_u32(this + 0x6c, 0x7200);
            e.mem.set_u32(this + 0x78, 0x7300);
            e.mem.set_u32(this + 0x7c, 0x7400);
            if c.word(0) != 0 {
                let n2 = alloc_sentinel(e, 0xc);
                e.mem.set_u32(n2 + 4, 0);
                e.mem.set_u32(n2 + 8, 0x6200);
                let n1 = alloc_sentinel(e, 0xc);
                e.mem.set_u32(n1 + 4, n2);
                e.mem.set_u32(n1 + 8, 0x6100);
                e.mem.set_u32(this + 0x50, n1);
                e.mem.set_u32(this + 0x54, n2);
                e.mem.set_u32(this + 0x58, 2);
            }
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x009f_e960,
        directshow::async_io_request(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c: &Case| {
        map_ds_globals(e);
        let mode = c.word(0);
        if mode == 3 {
            register_allocator_stubs(e, true);
        }
        let vt_file = make_vtable(e, 0x20, &[(0x10, VT_FN)]);
        let file = make_obj(e, 0x10, vt_file);
        let this = alloc_sentinel(e, 0x90);
        e.mem.set_u32(this + 0x18, file);
        e.mem.set_u32(this + 0x34, u32::from(mode == 5));
        e.mem.set_u32(this + 0x38, 0);
        e.mem.set_u32(this + 0x3c, 0);
        e.mem.set_u32(this + 0x40, 0);
        e.mem.set_u32(this + 0x44, 0);
        e.mem.set_u32(this + 0x48, 0);
        e.mem.set_u32(this + 0x4c, 0);
        e.mem.set_u32(this + 0x68, 0x7100);
        e.mem.set_u32(this + 0x80, 0x7500);
        e.register_double(VT_FN, |_, _| 512u32.into_ret());
        let (pos, len, buf, aligned) = match mode {
            0 => (513, 512, 0x8000, 1), // bad pos align
            1 => (512, 513, 0x8000, 1), // bad len align
            2 => (512, 512, 0x8001, 1), // bad buf align
            4 => (17, 33, 0x8003, 0),   // unaligned ok
            _ => (512, 512, 0x8000, 1), // aligned ok / alloc fail / flushing fail
        };
        vec![this, pos, 0, len, aligned, buf, 0x9000, 0x42]
    })
    .run()
    .assert_same();
}
