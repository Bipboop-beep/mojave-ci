//! The differential test of `engine_typed::animation::old_animation_converter` against the
//! translation in `engine_gamebryo`'s `nioldanimationconverter.rs`: the native
//! `ConvertPathController` runs on the same memory and inputs as its translation, under both x87
//! control words, and the results, the memory written and the calls made are compared.
//!
//! The world: an old path controller with its target, next controller, flags, path and percent
//! data, floats and words; a target node; transform controllers with vtable stand-ins for the
//! virtual calls; the exe's constants the path interpolator's constructor reads.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{old_animation_converter, ANIMATION};

const ONE: u32 = 0x3f80_0000;
/// `-FLT_MAX`, the unset marker.
const LOWEST: u32 = 0xff7f_ffff;

/// The callees the setup doubles.
const GET_CONTROLLER: u32 = 0x00a5_c570;
const REMOVE_CONTROLLER: u32 = 0x00a5_c480;
const SET_CONTROLLERS: u32 = 0x00a5_c000;
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const TABLE_ALLOCATE: u32 = 0x00aa_1070;
const TABLE_FREE: u32 = 0x00aa_10f0;

/// The vtable slots the virtual calls use.
const SLOT_DELETE_THIS: u32 = 0x04;
const SLOT_GET_INTERPOLATOR: u32 = 0xc4;
const SLOT_SET_INTERPOLATOR: u32 = 0xc8;
const SLOT_SET_TARGET: u32 = 0x98;
const SLOT_COLLAPSE: u32 = 0xbc;

/// The old controller's fields.
const OLD_TARGET: u32 = 0x2c;
const NEXT_CONTROLLER: u32 = 0x30;
const OLD_FLAGS: u32 = 0x34;
const OLD_PATH_DATA: u32 = 0x40;
const OLD_PERCENT_DATA: u32 = 0x44;

/// The path interpolator's vtable (`0109720c`) and the transform controller's (`0109687c`).
const PATH_INTERPOLATOR_VTABLE: u32 = 0x0109_720c;
const TRANSFORM_CONTROLLER_VTABLE: u32 = 0x0109_687c;

fn words(e: &mut Engine, at: u32, w: &[u32]) {
    for (i, v) in (0u32..).zip(w) {
        e.mem.set_u32(at.wrapping_add(4 * i), *v);
    }
}

#[test]
fn convert_path_controller_links_the_interpolator() {
    // A target or not; the existing transform controller (none, empty interpolator, used one);
    // the interpolator's allocation; the transform controller's allocation; the old flags
    // (bit 4 refreshes the path's total length); the old next controller.
    Diff::new(entry!(
        0x00a4_2900,
        old_animation_converter::convert_path_controller(Ptr<_>)
    ))
    .family(&ANIMATION)
    .goes_by_address(&[0x00a2_f8c0])
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Flag,
        Input::Of(&[0x00, 0x10, 0x52, 0x7e]),
        Input::Flag,
    ])
    // With both allocations failed the null interpolator's fields overlap the null
    // controller's, and the exe reads the 16-bit word it wrote as a pointer: it stops. A
    // controller with an empty interpolator is reused instead, so it doesn't.
    .expect_stops(|case| case.word(2) == 0 && case.word(3) == 0 && case.word(1) != 1)
    .setup(|e, case| {
        // The path interpolator's constructor reads these constants.
        for page in [
            0x011a_9000u32,
            0x011f_4000,
            0x0101_2000,
            0x0101_5000,
            0x0109_7000,
            0x0109_c000,
        ] {
            e.map(page, 0x1000);
        }
        e.mem.set_u32(0x0101_2054, (-1.0f32).to_bits());
        e.mem.set_u32(0x0101_5f5c, LOWEST);
        words(e, 0x011a_9424, &[0x7f7f_ffff; 3]);
        words(e, 0x011f_4208, &[ONE, 0, 0, 0]);
        e.mem.set_u32(
            PATH_INTERPOLATOR_VTABLE.wrapping_add(SLOT_COLLAPSE),
            0x00ee_4000,
        );
        e.register(0x00ee_4000, |_, _| Ret::default());
        // The transform controller's vtable slots the virtual calls use are stand-ins too.
        e.map(0x0109_6000, 0x1000);
        for slot in [
            SLOT_DELETE_THIS,
            SLOT_GET_INTERPOLATOR,
            SLOT_SET_INTERPOLATOR,
            SLOT_SET_TARGET,
        ] {
            let stand_in = 0x00ee_6000u32.wrapping_add(slot);
            e.mem
                .set_u32(TRANSFORM_CONTROLLER_VTABLE.wrapping_add(slot), stand_in);
            e.register(stand_in, |_, _| Ret::default());
        }
        for (address, step) in [
            (INTERLOCKED_INCREMENT, 1u32),
            (INTERLOCKED_DECREMENT, u32::MAX),
        ] {
            e.register_double(address, move |e, a| {
                let count = e.mem.u32(a[0]).wrapping_add(step);
                e.mem.set_u32(a[0], count);
                count.into_ret()
            });
        }
        e.register(TABLE_FREE, |_, _| Ret::default());
        e.register_double(TABLE_ALLOCATE, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        e.register(REMOVE_CONTROLLER, |_, _| Ret::default());
        e.register(SET_CONTROLLERS, |_, _| Ret::default());

        // Address 0's vtable, for a null controller or interpolator.
        let null_table = e.mem.alloc(0x100);
        for slot in [
            SLOT_DELETE_THIS,
            SLOT_GET_INTERPOLATOR,
            SLOT_SET_INTERPOLATOR,
            SLOT_SET_TARGET,
            SLOT_COLLAPSE,
        ] {
            let stand_in = 0x00ee_5000u32.wrapping_add(slot);
            e.mem.set_u32(null_table.wrapping_add(slot), stand_in);
            e.register(stand_in, |_, _| Ret::default());
        }
        e.map(0, 0x1000);
        e.mem.set_u32(0, null_table);

        let existing = if case.word(1) != 0 {
            let table = e.mem.alloc(0x100);
            for (slot, stand_in) in [
                (SLOT_DELETE_THIS, 0x00ee_4100u32),
                (SLOT_GET_INTERPOLATOR, 0x00ee_4110),
                (SLOT_SET_INTERPOLATOR, 0x00ee_4120),
                (SLOT_SET_TARGET, 0x00ee_4130),
            ] {
                e.mem.set_u32(table.wrapping_add(slot), stand_in);
            }
            let answer = if case.word(1) == 1 { 0u32 } else { 0x9999 };
            e.register_double(0x00ee_4110, move |_, _| answer.into_ret());
            e.register(0x00ee_4100, |_, _| Ret::default());
            e.register_double(0x00ee_4120, |_, _| Ret::default());
            e.register(0x00ee_4130, |_, _| Ret::default());
            let object = e.mem.alloc(0x38);
            e.mem.set_u32(object, table);
            e.mem.set_u32(object.wrapping_add(4), 1);
            object
        } else {
            0
        };
        e.register_double(GET_CONTROLLER, move |_, _| existing.into_ret());

        let interpolator = e.mem.alloc(0x5c);
        let transform = e.mem.alloc(0x38);
        let interpolator_ok = case.word(2) != 0;
        let transform_ok = case.word(3) != 0;
        e.register_double(NI_ALLOCATE, move |_, a| match a[0] {
            0x5c if interpolator_ok => interpolator.into_ret(),
            0x38 if transform_ok => transform.into_ret(),
            _ => 0u32.into_ret(),
        });

        let old = e.mem.alloc(0x64);
        let target = e.mem.alloc(0x20);
        if case.word(0) != 0 {
            e.mem.set_u32(old.wrapping_add(OLD_TARGET), target);
        }
        if case.word(5) != 0 {
            let next = e.mem.alloc(0x38);
            e.mem.set_u32(next.wrapping_add(4), 1);
            e.mem.set_u32(old.wrapping_add(NEXT_CONTROLLER), next);
        }
        e.mem
            .set_u8(old.wrapping_add(OLD_FLAGS), case.word(4) as u8);
        let path = e.mem.alloc(0x18);
        e.mem.set_u32(path.wrapping_add(4), 1);
        e.mem.set_u32(path.wrapping_add(8), 1);
        let percent = e.mem.alloc(0x18);
        e.mem.set_u32(percent.wrapping_add(4), 1);
        e.mem.set_u32(old.wrapping_add(OLD_PATH_DATA), path);
        e.mem.set_u32(old.wrapping_add(OLD_PERCENT_DATA), percent);
        e.mem.set_u32(old.wrapping_add(0x50), 1.5f32.to_bits());
        e.mem.set_u32(old.wrapping_add(0x54), 0x7f80_0002);
        e.mem.set_u16(old.wrapping_add(0x58), 0x1234);
        e.mem.set_u32(old.wrapping_add(0x60), 0x5678);
        vec![old]
    })
    .goes_by_address(&[0x00aa_13e0])
    .goes_by_address(&[0x00aa_1070, 0x00aa_10f0])
    .goes_by_address(&[0x00a5_c480, 0x00a5_d3a0])
    .goes_by_address(&[0x00a6_d220])
    .run()
    .assert_same();
}

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const TRANSFORM_CONTROLLER_RTTI: u32 = 0x011f_36ec;
const TRANSFORM_INTERPOLATOR_RTTI: u32 = 0x011f_3e50;
const LOOK_AT_INTERPOLATOR_RTTI: u32 = 0x011f_3f90;
const NI_OBJECT_NET_RTTI: u32 = 0x011f_4304;
const AV_OBJECT_RTTI: u32 = 0x011f_4280;
const ROLL_CONTROLLER_RTTI: u32 = 0x011f_3f58;
const LOOK_AT_CONTROLLER_RTTI: u32 = 0x011f_3f98;
const PATH_CONTROLLER_RTTI: u32 = 0x011f_3f80;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

fn setup_interlocked(e: &mut Engine) {
    for (address, step) in [
        (INTERLOCKED_INCREMENT, 1u32),
        (INTERLOCKED_DECREMENT, u32::MAX),
    ] {
        e.register_double(address, move |e, a| {
            let count = e.mem.u32(a[0]).wrapping_add(step);
            e.mem.set_u32(a[0], count);
            count.into_ret()
        });
    }
}

fn rtti_object(e: &mut Engine, get_rtti: u32, rtti: u32, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x100);
    e.mem.set_u32(vtable + 8, get_rtti);
    for &(slot, target) in slots {
        e.mem.set_u32(vtable + slot, target);
    }
    e.register_double(get_rtti, move |_, _| rtti.into_ret());
    let obj = e.mem.alloc(0xb0);
    e.mem.set_u32(obj, vtable);
    obj
}

#[test]
fn set_float_and_pos_keys_replace_and_allocate_data() {
    let setup = |offset: u32| {
        move |e: &mut Engine, case: &engine_core::typed::diff::Case| {
            e.map(0x011f_3000, 0x1000);
            setup_interlocked(e);
            let has_data = case.word(0) == 1;
            let count = case.word(1);
            let alloc_ok = case.word(2) == 1;
            e.register_double(0x00aa_13e0, move |e, a| {
                if alloc_ok {
                    e.mem.alloc(a[0]).into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
            e.register(OBJECT_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 4, 0);
                a[0].into_ret()
            });
            let this = e.mem.alloc(0x28);
            e.mem.set_u32(this + offset + 4, 9);
            if has_data {
                let data = e.mem.alloc(0x18);
                e.mem.set_u32(data + 4, 1);
                e.mem.set_u32(this + offset, data);
            }
            vec![this, 0x7000, count, 1]
        }
    };
    Diff::new(entry!(
        0x00a4_2290,
        old_animation_converter::set_float_keys(Ptr, u32, u32, u32)
    ))
    .family(&ANIMATION)
    .family(&engine_typed::scene::SCENE)
    .family(&engine_typed::dispatch::DISPATCH)
    .goes_by_address(&[0x00aa_13e0, 0x00a5_d3a0])
    .inputs(&[Input::Flag, Input::Of(&[0, 3]), Input::Flag])
    .expect_stops(|case| case.word(0) == 0 && case.word(1) > 0 && case.word(2) == 0)
    .setup(setup(0x10))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a4_2460,
        old_animation_converter::set_pos_keys(Ptr, u32, u32, u32)
    ))
    .family(&ANIMATION)
    .family(&engine_typed::scene::SCENE)
    .family(&engine_typed::dispatch::DISPATCH)
    .goes_by_address(&[0x00aa_13e0, 0x00a5_d3a0])
    .inputs(&[Input::Flag, Input::Of(&[0, 3]), Input::Flag])
    .expect_stops(|case| case.word(0) == 0 && case.word(1) > 0 && case.word(2) == 0)
    .setup(setup(0x18))
    .run()
    .assert_same();
}

#[test]
fn look_at_counted_interpolator_setters() {
    let setup = |offset: u32| {
        move |e: &mut Engine, case: &engine_core::typed::diff::Case| {
            e.map(0x011f_3000, 0x1000);
            setup_interlocked(e);
            e.register(0x00ff_2310, |_, _| Ret::default());
            let vt = e.mem.alloc(8);
            e.mem.set_u32(vt + 4, 0x00ff_2310);
            let a = e.mem.alloc(8);
            let b = e.mem.alloc(8);
            e.mem.set_u32(a, vt);
            e.mem.set_u32(a + 4, 1);
            e.mem.set_u32(b, vt);
            e.mem.set_u32(b + 4, 2);
            let pick = |w: u32| match w {
                0 => 0,
                1 => a,
                _ => b,
            };
            let this = e.mem.alloc(0x48);
            e.mem.set_u32(this + offset, pick(case.word(0)));
            vec![this, pick(case.word(1))]
        }
    };
    Diff::new(entry!(
        0x00a4_2310,
        old_animation_converter::set_look_at_translate_interpolator(Ptr, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
    .setup(setup(0x38))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a4_2380,
        old_animation_converter::set_look_at_roll_interpolator(Ptr, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
    .setup(setup(0x3c))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a4_23f0,
        old_animation_converter::set_look_at_scale_interpolator(Ptr, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
    .setup(setup(0x40))
    .run()
    .assert_same();
}

#[test]
fn copy_controller_settings_copies_flags_and_quieted_floats() {
    const FREQS: &[u32] = &[0x7f80_0001, 1.5f32.to_bits()];
    Diff::new(entry!(
        0x00a4_24e0,
        old_animation_converter::copy_controller_settings(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0x0000, 0x0001, 0x0008, 0x0017, 0x001f]),
        Input::Of(&[0x0000, 0xff28, 0xffff]),
        Input::Of(FREQS),
    ])
    .setup(|e, case| {
        let source = e.mem.alloc(0x20);
        let dest = e.mem.alloc(0x20);
        e.mem.set_u16(source + 8, case.word(0) as u16);
        e.mem.set_u16(dest + 8, case.word(1) as u16);
        e.mem.set_u32(source + 0xc, case.word(2));
        e.mem.set_f32(source + 0x14, 2.25);
        e.mem.set_f32(source + 0x18, -3.5);
        vec![source, dest]
    })
    .run()
    .assert_same();
}

#[test]
fn convert_look_at_controller_handles_new_and_existing_controllers() {
    Diff::new(entry!(
        0x00a4_2570,
        old_animation_converter::convert_look_at_controller(Ptr)
    ))
    .goes_by_address(&[0x00a5_c480, 0x00a5_d3a0])
    .family(&ANIMATION)
    .family(&engine_typed::crt::CRT)
    .family(&engine_typed::scene::SCENE)
    .family(&engine_typed::dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag, Input::Of(&[0, 3, 7])])
    .setup(|e, case| {
        e.map(0x011f_3000, 0x2000);
        e.map(0x0101_2000, 0x1000);
        e.map(0x0101_5000, 0x1000);
        e.map(0x0109_6000, 0x7000);
        e.map(0x011a_8000, 0x2000);
        e.mem.set_u32(0x0101_2054, (-1.0f32).to_bits());
        e.mem.set_u32(0x0101_5f5c, LOWEST);
        e.mem.set_u32(0x0109_687c + 0x98, 0x00ff_2502);
        e.mem.set_u32(0x0109_687c + 0xc4, 0x00ff_2510);
        e.mem.set_u32(0x0109_687c + 0xc8, 0x00ff_2501);
        e.mem.set_u32(0x0109_8b0c + 0xbc, 0x00ff_2503);
        e.mem
            .set_u32(PATH_INTERPOLATOR_VTABLE + SLOT_COLLAPSE, 0x00ff_2503);
        e.register(0x00ff_2510, |_, _| 0u32.into_ret());
        super::gamebryo_heap(e);
        setup_interlocked(e);
        e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        e.register(OBJECT_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(0x00a5_c200, |_, a| a[0].into_ret());
        e.register(0x00a5_c380, |_, _| Ret::default());
        e.register(0x00a6_d1f0, |_, a| a[0].into_ret());
        e.register(0x00a6_d450, |_, _| Ret::default());
        e.register(0x00a6_d0a0, |_, _| Ret::default());
        for addr in [
            REMOVE_CONTROLLER,
            0x00ff_2501,
            0x00ff_2502,
            0x00ff_2503,
            0x00ff_2504,
        ] {
            e.register(addr, |_, _| Ret::default());
        }
        super::interp_ctor_env(e);
        e.mem.set_u32(0x0109_6f34 + SLOT_COLLAPSE, 0x00ff_2503);
        let data = e.mem.alloc(0x40);
        let pos_keys = e.mem.alloc(0x30);
        let scale_keys = e.mem.alloc(0x30);
        if case.word(1) == 1 {
            e.mem.set_u16(data + 0xa, 2);
            e.mem.set_u16(data + 0xc, 1);
            e.mem.set_u32(data + 0x20, pos_keys);
            e.mem.set_u32(data + 0x24, 1);
            e.mem.set_u32(data + 0x28, 2);
            e.mem.set_u32(data + 0x2c, scale_keys);
            e.mem.set_u32(data + 0x30, 1);
            e.mem.set_u32(data + 0x34, 2);
        }
        let look_at = rtti_object(
            e,
            0x00ff_2521,
            LOOK_AT_INTERPOLATOR_RTTI,
            &[(0xbc, 0x00ff_2503)],
        );
        let xform_interp = rtti_object(
            e,
            0x00ff_2522,
            TRANSFORM_INTERPOLATOR_RTTI,
            &[(4, 0x00ff_2504)],
        );
        e.mem.set_u32(xform_interp + 0x2c, data);
        e.mem.set_u32(xform_interp + 4, 1);
        let existing_ctrl = rtti_object(
            e,
            0x00ff_2523,
            TRANSFORM_CONTROLLER_RTTI,
            &[
                (0xc4, 0x00ff_2511),
                (0xc8, 0x00ff_2501),
                (0x98, 0x00ff_2502),
            ],
        );
        let mode = case.word(0);
        let ret_interp = if mode == 1 { xform_interp } else { look_at };
        e.register_double(0x00ff_2511, move |_, _| ret_interp.into_ret());
        let target = e.mem.alloc(0x20);
        if mode != 0 {
            e.mem.set_u32(target + 0xc, existing_ctrl);
        }
        let old = e.mem.alloc(0x40);
        let roll_data = e.mem.alloc(0x18);
        e.mem.set_u32(old + 0x2c, target);
        e.mem.set_u32(old + 0x38, roll_data);
        e.mem.set_u16(old + 0x34, case.word(2) as u16);
        vec![old]
    })
    .goes_by_address(&[0x00a6_d220])
    .run()
    .assert_same();
}

#[test]
fn convert_roll_controller_walks_controllers_and_attaches_roll() {
    Diff::new(entry!(
        0x00a4_27e0,
        old_animation_converter::convert_roll_controller(Ptr)
    ))
    .family(&ANIMATION)
    .goes_by_address(&[0x00aa_13e0, 0x00a5_c480, 0x00a5_d3a0])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        e.map(0x011f_3000, 0x2000);
        setup_interlocked(e);
        let alloc_ok = case.word(1) == 1;
        e.register_double(0x00aa_13e0, move |e, a| {
            if alloc_ok {
                e.mem.alloc(a[0]).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(REMOVE_CONTROLLER, |_, _| Ret::default());
        super::interp_ctor_env(e);
        e.mem.set_u32(0x0109_6f34 + SLOT_COLLAPSE, 0x00ff_2704);
        for addr in [0x00ff_2501u32, 0x00ff_2502, 0x00ff_2503] {
            e.register(addr, |_, _| Ret::default());
        }
        for addr in [0x00ff_2701u32, 0x00ff_2703, 0x00ff_2704] {
            e.register(addr, |_, _| Ret::default());
        }
        e.register(0x00ff_2702, |e, a| {
            e.mem.set_f32(a[1], 1.25);
            e.mem.set_f32(a[2], 2.5);
            Ret::default()
        });
        let target = e.mem.alloc(0x10);
        let old = e.mem.alloc(0x40);
        let roll_data = e.mem.alloc(0x18);
        e.mem.set_u32(old + 0x2c, target);
        e.mem.set_u32(old + 0x38, roll_data);
        if case.word(0) == 1 {
            let look_at = rtti_object(
                e,
                0x00ff_2720,
                LOOK_AT_INTERPOLATOR_RTTI,
                &[
                    (0xc0, 0x00ff_2702),
                    (0xc4, 0x00ff_2703),
                    (0xbc, 0x00ff_2704),
                ],
            );
            let unrelated = e.mem.alloc(8);
            let other = rtti_object(e, 0x00ff_2721, unrelated, &[]);
            let ctrl = rtti_object(
                e,
                0x00ff_2722,
                TRANSFORM_CONTROLLER_RTTI,
                &[(0xc4, 0x00ff_2710), (0xcc, 0x00ff_2701)],
            );
            e.register_double(0x00ff_2710, move |_, _| look_at.into_ret());
            e.mem.set_u32(target + 0xc, other);
            e.mem.set_u32(other + 0x30, ctrl);
        }
        vec![old]
    })
    .run()
    .assert_same();
}

#[test]
fn recurse_scene_and_convert_dispatch_old_controllers() {
    Diff::new(entry!(
        0x00a4_2b70,
        old_animation_converter::recurse_scene(Ptr, Ptr)
    ))
    .goes_by_address(&[0x00a5_c480, 0x00a5_d3a0])
    .family(&ANIMATION)
    .family(&engine_typed::crt::CRT)
    .family(&engine_typed::scene::SCENE)
    .family(&engine_typed::dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.map(0x011f_3000, 0x2000);
        e.map(0x0101_2000, 0x1000);
        e.map(0x0101_5000, 0x1000);
        e.map(0x0109_6000, 0x7000);
        e.map(0x011a_8000, 0x2000);
        e.mem.set_u32(0x0101_2054, (-1.0f32).to_bits());
        e.mem.set_u32(0x0101_5f5c, LOWEST);
        e.mem.set_u32(0x0109_687c + 0x98, 0x00ff_2502);
        e.mem.set_u32(0x0109_687c + 0xc4, 0x00ff_2510);
        e.mem.set_u32(0x0109_687c + 0xc8, 0x00ff_2501);
        e.mem.set_u32(0x0109_8b0c + 0xbc, 0x00ff_2503);
        e.mem
            .set_u32(PATH_INTERPOLATOR_VTABLE + SLOT_COLLAPSE, 0x00ff_2503);
        e.register(0x00ff_2510, |_, _| 0u32.into_ret());
        super::gamebryo_heap(e);
        setup_interlocked(e);
        e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        e.register(OBJECT_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(0x00a6_d1f0, |_, a| a[0].into_ret());
        e.register(0x00a6_d450, |_, _| Ret::default());
        e.register(0x00a6_d0a0, |_, _| Ret::default());
        e.register(REMOVE_CONTROLLER, |_, _| Ret::default());
        super::interp_ctor_env(e);
        e.mem.set_u32(0x0109_6f34 + SLOT_COLLAPSE, 0x00ff_2503);
        for addr in [0x00ff_2501u32, 0x00ff_2502, 0x00ff_2503] {
            e.register(addr, |_, _| Ret::default());
        }
        let unrelated = e.mem.alloc(8);
        if case.word(0) == 0 {
            return vec![0x10, 0];
        }
        if case.word(0) == 1 {
            let plain = rtti_object(e, 0x00ff_2b60, unrelated, &[]);
            return vec![0x10, plain];
        }
        e.register(0x00ff_2b01, |_, _| 1u32.into_ret());
        e.register(0x00ff_2b02, |_, _| 0u32.into_ret());
        let node = rtti_object(e, 0x00ff_2b10, AV_OBJECT_RTTI, &[(0xc, 0x00ff_2b01)]);
        let child = rtti_object(e, 0x00ff_2b11, AV_OBJECT_RTTI, &[(0xc, 0x00ff_2b02)]);
        let roll = rtti_object(e, 0x00ff_2b12, ROLL_CONTROLLER_RTTI, &[]);
        let look = rtti_object(e, 0x00ff_2b13, LOOK_AT_CONTROLLER_RTTI, &[]);
        let path = rtti_object(e, 0x00ff_2b14, PATH_CONTROLLER_RTTI, &[]);
        let other = rtti_object(e, 0x00ff_2b15, unrelated, &[]);
        let target = e.mem.alloc(0x20);
        e.mem.set_u32(roll + 0x2c, target);
        e.mem.set_u32(look + 0x2c, target);
        e.mem.set_u32(path + 0x2c, target);
        e.mem.set_u32(node + 0xc, roll);
        e.mem.set_u32(roll + 0x30, other);
        e.mem.set_u32(other + 0x30, look);
        e.mem.set_u32(child + 0xc, path);
        let children = e.mem.alloc(4);
        e.mem.set_u32(children, child);
        e.mem.set_u32(node + 0xa0, children);
        e.mem.set_u16(node + 0xa6, 1);
        vec![0x10, node]
    })
    .goes_by_address(&[0x00a6_d220])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a4_2c80,
        old_animation_converter::convert_controller(Ptr, Ptr)
    ))
    .goes_by_address(&[0x00a5_c480, 0x00a5_d3a0])
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        e.map(0x011f_4000, 0x1000);
        let stream = e.mem.alloc(0xe0);
        e.mem.set_u32(
            stream + 0xd8,
            if case.word(0) == 1 {
                0x0a01_0067
            } else {
                0x0a01_0068
            },
        );
        let object = if case.word(1) == 0 {
            0
        } else {
            let base = e.mem.alloc(8);
            let own = e.mem.alloc(8);
            e.mem.set_u32(own + 4, base);
            if case.word(2) == 1 {
                e.mem.set_u32(base + 4, NI_OBJECT_NET_RTTI);
            }
            rtti_object(e, 0x00ff_2c10, own, &[])
        };
        vec![stream, object]
    })
    .run()
    .assert_same();
}
