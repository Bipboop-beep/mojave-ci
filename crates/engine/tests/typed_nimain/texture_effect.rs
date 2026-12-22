//! Differential tests for `NiTextureEffect` (`00a92710`..`00a93400`).

use super::math_world::{
    all_viewer_doubles, constants, make_pointer_map, make_rtti, make_stream, make_viewer_strings,
    object_world, register_stream_doubles, with_cw, FAKE_STREAM_REG_OBJ, ROUNDING_BY_THREAD,
    WORKER_THREAD,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{texture_effect, NIMAIN};

const FIXED_STRING_FROM_TEXT: u32 = 0x00a5_b690;
const AV_CONSTRUCT: u32 = 0x00a5_aa20;
const AV_DESTRUCT: u32 = 0x00a5_a390;
const AV_UPDATE_WORLD_DATA: u32 = 0x00a6_8c60;
const LIST_REMOVE_ALL: u32 = 0x00b7_1300;
const PLANE_CONSTRUCT: u32 = 0x00a6_9970;
const MATRIX_TRANSPOSE: u32 = 0x0047_68c0;
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const MATRIX_ROTATE: u32 = 0x004b_4500;
const MATRIX_EQ: u32 = 0x004d_9ae0;
const POINT_DIFFERS: u32 = 0x0043_9090;
const PLANE_DIFFERS: u32 = 0x00a9_26b0;
const CLONE_MAP_SET_AT: u32 = 0x00b5_7ea0;
const PLANE_LOAD_BINARY: u32 = 0x00a6_9ac0;
const PLANE_SAVE_BINARY: u32 = 0x00eb_5410;
const NOTHING_STUB: u32 = 0x00a8_9af0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_STRICMP: u32 = 0x00aa_1360;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const NI_SPRINTF: u32 = 0x00a3_05b0;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const HALF_FLOAT: u32 = 0x0101_6248;
const MINUS_HALF_DOUBLE: u32 = 0x0101_1598;
const CONSTRUCT_MATRIX: u32 = 0x011a_9448;
const CONSTRUCT_PLANE_NORMAL: u32 = 0x011a_946c;
const EFFECT_LISTENER: u32 = 0x011f_4748;
const FAKE_SLOT_BASE: u32 = 0x00ff_3300;
const FAKE_READ: u32 = 0x00ff_33e0;
const FAKE_WRITE: u32 = 0x00ff_33e4;
const FAKE_SAVE_LINK: u32 = 0x00ff_33e8;

fn effect_globals(e: &mut Engine) {
    object_world(e);
    constants(e);
    e.map(0x0101_6000, 0x1000);
    e.map(0x011a_9000, 0x1000);
    e.mem.set_f32(HALF_FLOAT, 0.5);
    e.mem.set_f64(MINUS_HALF_DOUBLE, -0.5);
    for i in 0..9u32 {
        e.mem.set_f32(CONSTRUCT_MATRIX + i * 4, (i + 1) as f32);
    }
    e.mem.set_f32(CONSTRUCT_PLANE_NORMAL, 1.0);
}

fn register_projection_doubles(e: &mut Engine) {
    e.register(MATRIX_TRANSPOSE, |e, a| {
        for r in 0..3u32 {
            for c in 0..3u32 {
                let v = e.mem.u32(a[0] + (r * 3 + c) * 4);
                e.mem.set_u32(a[1] + (c * 3 + r) * 4, v);
            }
        }
        a[1].into_ret()
    });
    e.register(MATRIX_MULTIPLY, |e, a| {
        for i in 0..9u32 {
            let v = e.mem.f32(a[0] + i * 4) + e.mem.f32(a[2] + i * 4);
            e.mem.set_f32(a[1] + i * 4, v);
        }
        a[1].into_ret()
    });
    e.register(MATRIX_ROTATE, |e, a| {
        for i in 0..3u32 {
            let v = e.mem.f32(a[0] + i * 4) * e.mem.f32(a[2] + i * 4);
            e.mem.set_f32(a[1] + i * 4, v);
        }
        a[1].into_ret()
    });
}

fn seed_projection_effect(e: &mut Engine, coord_mode: u32) -> u32 {
    let this = e.mem.alloc(0x15c);
    let rot = [
        1.0f32 / 3.0,
        1.0 / 7.0,
        0.9123456,
        -0.4123456,
        1.0 / 11.0,
        0.7777777,
        0.3333333,
        -0.6123456,
        1.0 / 13.0,
    ];
    for (i, v) in rot.into_iter().enumerate() {
        e.mem.set_f32(this + 0x68 + i as u32 * 4, v);
        e.mem.set_f32(this + 0xc4 + i as u32 * 4, v + 0.25);
    }
    e.mem.set_f32(this + 0x8c, 1000.1234);
    e.mem.set_f32(this + 0x90, -0.00012345679);
    e.mem.set_f32(this + 0x94, 0.33333334);
    e.mem.set_f32(this + 0x98, 1.0 / 3.0);
    e.mem.set_f32(this + 0xe8, 1.5);
    e.mem.set_f32(this + 0xec, -2.25);
    e.mem.set_f32(this + 0xf0, 0.75);
    e.mem.set_u32(this + 0x134, coord_mode);
    e.mem.set_f32(this + 0x13c, 1.0 / 3.0);
    e.mem.set_f32(this + 0x140, 1.0 / 7.0);
    e.mem.set_f32(this + 0x144, 1.0 / 11.0);
    e.mem.set_f32(this + 0x148, 0.12345679);
    this
}

#[test]
fn texture_effect_sdm_lookup_and_lifecycle() {
    Diff::new(entry!(0x00a9_27d0, texture_effect::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_27e0, texture_effect::sdm_init()))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            object_world(e);
            let old_block = e.mem.alloc(0x10);
            e.mem.set_u32(old_block, 3);
            if c.word(0) != 0 {
                e.mem.set_u32(0x011f_5e9c, 0x0109_fe10);
                e.mem.set_u32(0x011f_5ea0, old_block + 8);
            }
            e.register(FIXED_STRING_FROM_TEXT, |_, a| (a[0] + 0x100).into_ret());
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_28b0, texture_effect::sdm_shutdown()))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            let handle = e.mem.alloc(0x10) + 8;
            e.mem.set_u32(handle - 8, 2);
            e.mem.set_u32(0x011f_5e9c, handle);
            e.mem.set_u32(0x011f_5ea0, 0);
            e.register(FIXED_STRING_FROM_TEXT, |_, _| 0u32.into_ret());
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_2960,
        texture_effect::find_texture_type(u32, u32) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_STRICMP])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        e.mem.set_u32(0x011f_5e9c, 0x4000);
        e.mem.set_u32(0x011f_5ea0, 0x4100);
        e.register(NI_STRICMP, |_, a| {
            u32::from(a[0] != 0x4100 || a[1] != 0x4200).into_ret()
        });
        let text_slot = e.mem.alloc(4);
        let out_index = e.mem.alloc(4);
        e.mem.set_u32(
            text_slot,
            match c.word(0) {
                0 => 0x4000,
                1 => 0x4200,
                _ => 0x4300,
            },
        );
        vec![text_slot, out_index]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_2710, texture_effect::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[AV_CONSTRUCT, PLANE_CONSTRUCT])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            effect_globals(e);
            e.register(AV_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(PLANE_CONSTRUCT, |_, a| a[0].into_ret());
            vec![e.mem.alloc(0x15c)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_29b0, texture_effect::create_object() -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW, AV_CONSTRUCT, PLANE_CONSTRUCT])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            effect_globals(e);
            let ok = c.word(0) != 0;
            e.register_double(NI_NEW, move |e, a| {
                if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
            });
            e.register(AV_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(PLANE_CONSTRUCT, |_, a| a[0].into_ret());
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_2bd0,
        texture_effect::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[LIST_REMOVE_ALL, AV_DESTRUCT, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        e.register(LIST_REMOVE_ALL, |_, _| Ret::default());
        e.register(AV_DESTRUCT, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        let vt = e.mem.alloc(0x100);
        e.mem.set_u32(vt + 0x04, FAKE_SLOT_BASE + 4);
        e.mem.set_u32(vt + 0xf8, FAKE_SLOT_BASE + 8);
        e.register(FAKE_SLOT_BASE + 4, |_, _| Ret::default());
        e.register(FAKE_SLOT_BASE + 8, |_, _| Ret::default());
        let this = e.mem.alloc(0x15c);
        if c.word(0) != 0 {
            let listener = e.mem.alloc(0x10);
            e.mem.set_u32(listener, vt);
            e.mem.set_u32(EFFECT_LISTENER, listener);
            let tex = e.mem.alloc(0x10);
            e.mem.set_u32(tex, vt);
            e.mem.set_u32(tex + 4, 1);
            e.mem.set_u32(this + 0x124, tex);
        }
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn texture_effect_projection_and_precision() {
    Diff::new(entry!(0x00a9_2c40, texture_effect::update_projection(Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[MATRIX_TRANSPOSE, MATRIX_MULTIPLY, MATRIX_ROTATE])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 2, 3, 4])])
        .setup(|e, c| {
            effect_globals(e);
            register_projection_doubles(e);
            vec![seed_projection_effect(e, c.word(0))]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_2ef0,
        texture_effect::update_world_data(Ptr, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        AV_UPDATE_WORLD_DATA,
        MATRIX_TRANSPOSE,
        MATRIX_MULTIPLY,
        MATRIX_ROTATE,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .setup(|e, _| {
        effect_globals(e);
        register_projection_doubles(e);
        e.register(AV_UPDATE_WORLD_DATA, |_, _| Ret::default());
        vec![seed_projection_effect(e, 2), 0x4444]
    })
    .run()
    .assert_same();

    // Verify 24-bit main-thread precision vs 53-bit worker-thread precision produces distinct plane constant.
    let run_with_cw = |cw: u16| -> u32 {
        let mut e = Engine::new();
        with_cw(cw, || {
            effect_globals(&mut e);
            register_projection_doubles(&mut e);
            let this = seed_projection_effect(&mut e, 2);
            // At 24 bits the dot product loses the unit before the large terms cancel.
            for i in 0..9 {
                e.mem
                    .set_f32(this + 0x68 + 4 * i, if i % 4 == 0 { 1.0 } else { 0.0 });
            }
            let large = 16_777_216.0;
            e.mem.set_f32(this + 0x8c, large);
            e.mem.set_f32(this + 0x90, 1.0);
            e.mem.set_f32(this + 0x94, -large);
            e.mem.set_f32(this + 0x13c, 1.0);
            e.mem.set_f32(this + 0x140, 1.0);
            e.mem.set_f32(this + 0x144, 1.0);
            e.mem.set_f32(this + 0x148, 0.0);
            texture_effect::update_projection(&mut e, Ptr::new(this));
            e.mem.u32(this + 0x158)
        })
    };
    assert_eq!(run_with_cw(MAIN_THREAD), 0.0f32.to_bits());
    assert_eq!(run_with_cw(WORKER_THREAD), 1.0f32.to_bits());
}

#[test]
fn texture_effect_cloning_equality_streaming_and_viewers() {
    Diff::new(entry!(0x00a9_29d0, texture_effect::link_object(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .family(&engine_typed::scene::SCENE)
        .setup(|e, c| {
            object_world(e);
            let vt = e.mem.alloc(0x10);
            e.mem.set_u32(vt + 4, FAKE_SLOT_BASE + 4);
            e.register(FAKE_SLOT_BASE + 4, |_, _| Ret::default());
            let old_tex = e.mem.alloc(0x10);
            e.mem.set_u32(old_tex, vt);
            e.mem.set_u32(old_tex + 4, 1);
            let new_tex = if c.word(0) != 0 {
                let t = e.mem.alloc(0x10);
                e.mem.set_u32(t, vt);
                e.mem.set_u32(t + 4, 1);
                t
            } else {
                0
            };
            let this = e.mem.alloc(0x15c);
            e.mem.set_u32(this + 0x124, old_tex);
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            // The controller and collision links are null. The third ID names the texture.
            super::math_world::stream_links(e, stream, &[], 0, &[0, 0, new_tex], 0);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_2a30,
        texture_effect::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        let mode = c.word(0);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        e.register_double(FAKE_STREAM_REG_OBJ, move |_, _| {
            u32::from(mode != 0).into_ret()
        });
        let vt = e.mem.alloc(0x60);
        e.mem.set_u32(vt + 0x54, FAKE_SLOT_BASE + 0x10);
        e.register(FAKE_SLOT_BASE + 0x10, |_, _| 1u32.into_ret());
        let this = e.mem.alloc(0x15c);
        if mode == 2 {
            let tex = e.mem.alloc(0x10);
            e.mem.set_u32(tex, vt);
            e.mem.set_u32(this + 0x124, tex);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_2a60,
        texture_effect::get_texture_type_viewer_string(u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register(NI_SPRINTF, |_, _| 0u32.into_ret());
        let name = e.mem.alloc(8);
        e.mem.write(name, b"mode\0");
        vec![name, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_2b00,
        texture_effect::get_coord_gen_viewer_string(u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register(NI_SPRINTF, |_, _| 0u32.into_ret());
        let name = e.mem.alloc(8);
        e.mem.write(name, b"coord\0");
        vec![name, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_2f10,
        texture_effect::copy_members(Ptr, Ptr, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[CLONE_MAP_SET_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        let vt = e.mem.alloc(0x10);
        e.mem.set_u32(vt + 4, FAKE_SLOT_BASE + 4);
        e.register(FAKE_SLOT_BASE + 4, |_, _| Ret::default());
        let t1 = e.mem.alloc(0x10);
        let t2 = e.mem.alloc(0x10);
        e.mem.set_u32(t1, vt);
        e.mem.set_u32(t1 + 4, 1);
        e.mem.set_u32(t2, vt);
        e.mem.set_u32(t2 + 4, 1);
        let this = e.mem.alloc(0x15c);
        let dest = e.mem.alloc(0x15c);
        e.mem
            .set_u32(this + 0x124, if c.word(0) == 2 { 0 } else { t1 });
        e.mem
            .set_u32(dest + 0x124, if c.word(0) == 0 { t1 } else { t2 });
        e.mem.set_u8(this + 0x138, 1);
        let cloning = e.mem.alloc(0x10);
        let pmap = make_pointer_map(e, &[]);
        e.mem.set_u32(cloning, pmap);
        e.mem.set_u32(cloning + 4, pmap);
        vec![this, dest, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_3040,
        texture_effect::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[MATRIX_EQ, POINT_DIFFERS, PLANE_DIFFERS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .goes_by_address(&[0x00aa_10f0])
    .setup(|e, c| {
        object_world(e);
        let mode = c.word(0);
        let rtti_a = make_rtti(e, b"NiTextureEffect", 0);
        let rtti_b = make_rtti(e, b"Other", 0);
        let vt_a = e.mem.alloc(0x10);
        let vt_b = e.mem.alloc(0x10);
        e.register_double(FAKE_SLOT_BASE + 0x14, move |_, _| rtti_a.into_ret());
        e.register_double(FAKE_SLOT_BASE + 0x18, move |_, _| rtti_b.into_ret());
        e.mem.set_u32(vt_a + 8, FAKE_SLOT_BASE + 0x14);
        e.mem.set_u32(vt_b + 8, FAKE_SLOT_BASE + 0x18);
        let a = e.mem.alloc(0x15c);
        let b = e.mem.alloc(0x15c);
        e.mem.set_u32(a, vt_a);
        e.mem.set_u32(b, if mode == 0 { vt_b } else { vt_a });
        let model_mat_b = b + 0xc4;
        let model_trans_b = b + 0xe8;
        e.register_double(MATRIX_EQ, move |_, args| {
            u32::from(!(mode == 1 && args[0] == model_mat_b)).into_ret()
        });
        e.register_double(POINT_DIFFERS, move |_, args| {
            u32::from(mode == 2 && args[0] == model_trans_b).into_ret()
        });
        e.register_double(PLANE_DIFFERS, move |_, _| u32::from(mode == 5).into_ret());
        if mode == 3 {
            e.mem.set_u32(b + 0x12c, 9);
        }
        if mode == 4 {
            e.mem.set_u8(b + 0x138, 1);
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_30f0,
        texture_effect::create_clone(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, AV_CONSTRUCT, PLANE_CONSTRUCT, CLONE_MAP_SET_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        effect_globals(e);
        let ok = c.word(0) != 0;
        if !ok {
            e.map(0, 0x15c);
        }
        e.register_double(NI_NEW, move |e, a| {
            if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        e.register(AV_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(PLANE_CONSTRUCT, |_, a| a[0].into_ret());
        let cloning = e.mem.alloc(0x10);
        let pmap = make_pointer_map(e, &[]);
        e.mem.set_u32(cloning, pmap);
        e.mem.set_u32(cloning + 4, pmap);
        vec![e.mem.alloc(0x15c), cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_3140, texture_effect::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .family(&engine_typed::animation::ANIMATION)
        .goes_by_address(&[PLANE_LOAD_BINARY, 0x0043_9090])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0x0401_0000, 0x0a03_0000, 0x1402_0007])])
        .setup(|e, c| {
            object_world(e);
            register_stream_doubles(e);
            e.register(PLANE_LOAD_BINARY, |_, _| Ret::default());
            super::math_world::empty_loader_map(e);
            e.register(0x0043_9090, |_, _| false.into_ret());
            e.register(FAKE_READ, |e, a| {
                if a[2] == 1 {
                    e.mem.set_u8(a[1], 3);
                } else if a[2] == 4 {
                    e.mem.set_u32(a[1], 2);
                }
                a[2].into_ret()
            });
            let stream = make_stream(e, c.word(0), FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            super::math_world::absorb_net_reads(e, stream);
            vec![e.mem.alloc(0x15c), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_32f0, texture_effect::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NOTHING_STUB, PLANE_SAVE_BINARY])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            register_stream_doubles(e);
            e.register(NOTHING_STUB, |_, _| Ret::default());
            e.register(PLANE_SAVE_BINARY, |_, _| Ret::default());
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let this = e.mem.alloc(0x15c);
            e.mem.set_u32(this + 0x124, 0x4567);
            e.mem.set_u8(this + 0x138, 1);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_3400,
        texture_effect::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[ARRAY_SET_AT, NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        all_viewer_doubles(e);
        e.map(0x0109_f000, 0x1000);
        for &label in &[0x0109_ff2cu32, 0x0109_ff04] {
            e.mem.write(label, b"lbl\0");
        }
        let this = e.mem.alloc(0x15c);
        e.mem.set_u32(this + 0x130, 2);
        e.mem.set_u32(this + 0x134, 3);
        e.mem.set_u8(this + 0x138, 1);
        let strings = make_viewer_strings(e, 1, 4);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
