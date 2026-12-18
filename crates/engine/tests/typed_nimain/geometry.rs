//! Differential tests for `NiGeometry` (`00a5abe0`, `00a5ac90`, `00a7fdb0`..`00a80e70`,
//! `00a9b1c0`), including 24-bit vs 53-bit rounding coverage on `ApplyTransform`.

use super::math_world::{
    all_viewer_doubles, build_pointer_list, make_pointer_map, make_rtti, make_stream,
    make_viewer_strings, object_world, register_stream_doubles, with_cw, FAKE_STREAM_REG_OBJ,
    ROUNDING_BY_THREAD, WORKER_THREAD,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{geometry, NIMAIN};

const LOCK_TAKE: u32 = 0x0040_fbf0;
const PROPERTY_LIST_ADD_HEAD: u32 = 0x0043_9fd0;
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const MATRIX_INVERSE: u32 = 0x004b_46a0;
const AV_SET_COLLISION: u32 = 0x0062_bc90;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const STREAM_READ_SHADER_EXTRA: u32 = 0x00a2_6df0;
const CLONE_MAP_LOOKUP: u32 = 0x00a5_3c30;
const AV_SET_BOUND: u32 = 0x00a5_9dc0;
const AV_UPDATE_PROPS_DOWNWARD: u32 = 0x00a5_a140;
const AV_DESTRUCT: u32 = 0x00a5_a390;
const AV_SET_SELECTIVE: u32 = 0x00a5_a450;
const AV_CONSTRUCT: u32 = 0x00a5_aa20;
const SHADER_GET_NAME: u32 = 0x00a6_2660;
const STREAM_GET_OBJECT: u32 = 0x00a6_3430;
const BOUND_COMPUTE: u32 = 0x00a7_ee30;
const MATRIX_EQ: u32 = 0x004d_9ae0;
const POINT_DIFFERS: u32 = 0x0043_9090;
const STATE_DESTRUCT: u32 = 0x00a8_9890;
const STATE_COPY: u32 = 0x00a8_9900;
const STATE_CONSTRUCT: u32 = 0x00a8_9ab0;
const SHADER_CONSTRUCT: u32 = 0x00a8_f440;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const SHADER_SET_PROGRAM: u32 = 0x00ba_3760;
const SHADER_PROGRAM_GET_NAME: u32 = 0x00cc_0760;

const SHADER_RTTI: u32 = 0x011f_5d08;
const LIGHT_LISTENER_GLOBAL: u32 = 0x011f_4748;
const PROPERTY_LOCK: u32 = 0x011f_42a0;
const PROPERTY_LOCK_COUNT: u32 = 0x011f_42a4;

const FAKE_READ: u32 = 0x00ff_2500;
const FAKE_WRITE: u32 = 0x00ff_2504;
const FAKE_SAVE_LINK: u32 = 0x00ff_2508;
const FAKE_DELETE_THIS: u32 = 0x00ff_250c;
const FAKE_SLOT_BASE: u32 = 0x00ff_2600;

fn register_property_lock(e: &mut Engine) {
    e.mem.set_u32(PROPERTY_LOCK, 0);
    e.mem.set_u32(PROPERTY_LOCK_COUNT, 0);
    e.register(LOCK_TAKE, |e, a| {
        e.mem.set_u32(a[0], 1);
        let cnt = e.mem.u32(a[0] + 4).wrapping_add(1);
        e.mem.set_u32(a[0] + 4, cnt);
        Ret::default()
    });
}

fn make_stub_vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0x140);
    for slot in 0..0x50u32 {
        let addr = FAKE_SLOT_BASE + 4 * slot;
        e.mem.set_u32(vt + 4 * slot, addr);
        e.register(addr, |_, _| Ret::default());
    }
    e.mem.set_u32(vt + 4, FAKE_DELETE_THIS);
    e.register(FAKE_DELETE_THIS, |_, _| Ret::default());
    vt
}

fn fake_slot(byte_offset: u32) -> u32 {
    FAKE_SLOT_BASE + byte_offset
}

fn fill_apply_transform_inputs(e: &mut Engine) -> (u32, u32, u32, u32, u32) {
    let vt = make_stub_vtable(e);
    e.register(fake_slot(0x90), |_, _| 2u32.into_ret());
    let this = e.mem.alloc(0xc4);
    let data = e.mem.alloc(0x40);
    e.mem.set_u32(data, vt);
    let verts = e.mem.alloc(24);
    let norms = e.mem.alloc(24);
    let two_m24 = f32::from_bits(0x3380_0000);
    for (i, v) in [
        1.0f32,
        two_m24,
        two_m24,
        -0.33,
        f32::from_bits(0x4049_0fd0),
        f32::from_bits(0x3fb5_04d5),
    ]
    .iter()
    .enumerate()
    {
        e.mem.set_f32(verts + 4 * i as u32, *v);
    }
    for (i, v) in [0.5773503f32, 0.5773503, -0.5773503, -0.3, 0.7, 0.6480741]
        .iter()
        .enumerate()
    {
        e.mem.set_f32(norms + 4 * i as u32, *v);
    }
    e.mem.set_u32(data + 0x20, verts);
    e.mem.set_u32(data + 0x24, norms);
    e.mem.set_u32(this + 0xb8, data);

    let rot: [f32; 9] = [
        0.8660254,
        -0.3535534,
        0.3535534,
        0.5,
        0.6123724,
        -0.6123724,
        0.0,
        f32::from_bits(0x3f35_04f4),
        f32::from_bits(0x3f35_04f4),
    ];
    for (i, v) in rot.iter().enumerate() {
        e.mem.set_f32(this + 0x34 + 4 * i as u32, *v);
    }
    e.mem.set_f32(this + 0x58, 12.345);
    e.mem.set_f32(this + 0x5c, -7.89);
    e.mem.set_f32(this + 0x60, 4.321);
    e.mem.set_f32(this + 0x64, 1.375);

    let matrix = e.mem.alloc(36);
    let mat: [f32; 9] = [
        1.0,
        1.0,
        1.0,
        -0.2857143,
        0.9998766,
        0.16666667,
        0.11111111,
        -0.22222222,
        1.0555556,
    ];
    for (i, v) in mat.iter().enumerate() {
        e.mem.set_f32(matrix + 4 * i as u32, *v);
    }
    let translation = e.mem.alloc(12);
    e.mem.set_f32(translation, 0.0);
    e.mem.set_f32(translation + 4, -0.125);
    e.mem.set_f32(translation + 8, 0.375);
    (this, matrix, translation, verts, norms)
}

#[test]
fn geometry_thunks_rtti_constructors_destructor_and_render() {
    Diff::new(entry!(0x00a8_0530, geometry::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_fdb0, geometry::set_bound(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[AV_SET_BOUND])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            e.register(AV_SET_BOUND, |_, _| Ret::default());
            vec![0x1000, 0x2000]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_fdc0, geometry::post_link_object(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[0x00a8_9af0])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            e.register(0x00a8_9af0, |_, _| Ret::default());
            vec![e.mem.alloc(0xc4), e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_ff60, geometry::calculate_normals(Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            let vt = make_stub_vtable(e);
            let this = e.mem.alloc(0xc4);
            let data = e.mem.alloc(0x20);
            e.mem.set_u32(data, vt);
            e.mem.set_u32(this + 0xb8, data);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_0540, geometry::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[AV_CONSTRUCT, STATE_CONSTRUCT])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            e.register(AV_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(STATE_CONSTRUCT, |_, a| a[0].into_ret());
            let this = e.mem.alloc(0xc4);
            e.mem.write(this + 0xb8, &[0xcc; 0x0c]);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_04e0,
        geometry::construct_with_data(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[AV_CONSTRUCT, STATE_CONSTRUCT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        e.register(AV_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(STATE_CONSTRUCT, |_, a| a[0].into_ret());
        let this = e.mem.alloc(0xc4);
        let data = if c.word(0) == 0 {
            0
        } else {
            let d = e.mem.alloc(0x20);
            e.mem.set_u32(d + 4, 2);
            d
        };
        vec![this, data]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a8_0580, geometry::destruct(Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[STATE_DESTRUCT, AV_DESTRUCT])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            object_world(e);
            let vt = make_stub_vtable(e);
            e.register(STATE_DESTRUCT, |_, _| Ret::default());
            e.register(AV_DESTRUCT, |_, _| Ret::default());
            let this = e.mem.alloc(0xc4);
            if c.word(0) != 0 {
                let data = e.mem.alloc(0x20);
                e.mem.set_u32(data, vt);
                e.mem.set_u32(data + 4, 1);
                let skin = e.mem.alloc(0x20);
                e.mem.set_u32(skin, vt);
                e.mem.set_u32(skin + 4, 2);
                e.mem.set_u32(this + 0xb8, data);
                e.mem.set_u32(this + 0xbc, skin);
            }
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_b1c0,
        geometry::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STATE_DESTRUCT, AV_DESTRUCT, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        e.register(STATE_DESTRUCT, |_, _| Ret::default());
        e.register(AV_DESTRUCT, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        vec![e.mem.alloc(0xc4), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_0650,
        geometry::only_render_immediate(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let vt = make_stub_vtable(e);
        let this = e.mem.alloc(0xc4);
        let renderer = e.mem.alloc(0x20);
        if c.word(0) != 0 {
            let c1 = e.mem.alloc(0x40);
            let c2 = e.mem.alloc(0x40);
            e.mem.set_u32(c1, vt);
            e.mem.set_u32(c2, vt);
            e.mem.set_u32(c1 + 0x30, c2);
            e.mem.set_u32(this + 0x0c, c1);
        }
        vec![this, renderer]
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_copy_properties_model_data_selective_consistency_and_purge() {
    Diff::new(entry!(
        0x00a5_abe0,
        geometry::clone_property_list(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[LOCK_TAKE, PROPERTY_LIST_ADD_HEAD, 0x00b5_7ea0])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        register_property_lock(e);
        let vt = make_stub_vtable(e);
        let prop_ok = e.mem.alloc(0x20);
        let prop_skip = e.mem.alloc(0x20);
        let clone_ok = e.mem.alloc(0x20);
        for p in [prop_ok, prop_skip, clone_ok] {
            e.mem.set_u32(p, vt);
            e.mem.set_u32(p + 4, 1);
        }
        e.register_double(fake_slot(0x8c), move |_, a| {
            (if a[0] == prop_skip { 7u32 } else { 3 }).into_ret()
        });
        e.register_double(fake_slot(0x48), move |_, _| clone_ok.into_ret());
        e.register(PROPERTY_LIST_ADD_HEAD, |_, _| Ret::default());
        let list = e.mem.alloc(0x0c);
        build_pointer_list(e, list, &[prop_skip, 0, prop_ok]);
        let copy = e.mem.alloc(0xc4);
        let cloning = e.mem.alloc(0x10);
        let pmap = make_pointer_map(e, &[]);
        e.mem.set_u32(cloning, pmap);
        e.mem.set_u32(cloning + 4, pmap);
        vec![0x9999, copy, list, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_ac90,
        geometry::av_object_copy_members(Ptr, Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[LOCK_TAKE, PROPERTY_LIST_ADD_HEAD, 0x00b5_7ea0])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        register_property_lock(e);
        let vt = make_stub_vtable(e);
        e.register(AV_SET_COLLISION, |_, _| Ret::default());
        e.register(PROPERTY_LIST_ADD_HEAD, |_, _| Ret::default());
        let this = e.mem.alloc(0xc4);
        let copy = e.mem.alloc(0xc4);
        e.mem.set_u32(this + 0x30, 0x11);
        for i in 0..0xdu32 {
            e.mem.set_u32(this + 0x34 + 4 * i, i + 1);
        }
        if c.word(0) != 0 {
            let collision = e.mem.alloc(0x20);
            e.mem.set_u32(collision, vt);
            e.mem.set_u32(this + 0x1c, collision);
            let prop = e.mem.alloc(0x20);
            e.mem.set_u32(prop, vt);
            build_pointer_list(e, this + 0x24, &[prop]);
            e.register_double(fake_slot(0x8c), move |_, _| 8u32.into_ret());
            e.register(fake_slot(0x48), |_, _| 0x5555u32.into_ret());
        }
        let cloning = e.mem.alloc(0x10);
        let pmap = make_pointer_map(e, &[]);
        e.mem.set_u32(cloning, pmap);
        e.mem.set_u32(cloning + 4, pmap);
        vec![this, copy, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a8_0680, geometry::set_model_data(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            object_world(e);
            let vt = make_stub_vtable(e);
            let this = e.mem.alloc(0xc4);
            let old_data = e.mem.alloc(0x20);
            e.mem.set_u32(old_data, vt);
            e.mem.set_u32(old_data + 4, 1);
            e.mem.set_u32(this + 0xb8, old_data);
            if c.word(0) == 2 {
                let collision = e.mem.alloc(0x20);
                e.mem.set_u32(collision, vt);
                e.mem.set_u32(this + 0x1c, collision);
            }
            let new_data = if c.word(0) == 0 {
                0
            } else {
                let d = e.mem.alloc(0x20);
                e.mem.set_u32(d, vt);
                d
            };
            vec![this, new_data]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_0820,
        geometry::update_properties_downward(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[AV_UPDATE_PROPS_DOWNWARD, LOCK_TAKE, STATE_COPY])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        register_property_lock(e);
        let vt = make_stub_vtable(e);
        e.register(AV_UPDATE_PROPS_DOWNWARD, |_, _| Ret::default());
        e.register(STATE_COPY, |_, _| Ret::default());
        let this = e.mem.alloc(0xc4);
        e.mem.set_u32(this, vt);
        let alpha = e.mem.alloc(0x20);
        let ignored = e.mem.alloc(0x20);
        let old = e.mem.alloc(0x20);
        for p in [alpha, ignored, old] {
            e.mem.set_u32(p, vt);
            e.mem.set_u32(p + 4, 1);
        }
        e.register_double(fake_slot(0x8c), move |_, a| {
            (if a[0] == ignored { 8u32 } else { 2 }).into_ret()
        });
        build_pointer_list(e, this + 0x24, &[alpha, 0, ignored]);
        e.mem.set_u32(this + 0x9c + 8, old);
        vec![this, 0x3000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_08f0,
        geometry::set_selective_update_flags(Ptr, Ptr, u32, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[AV_SET_SELECTIVE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        e.register(AV_SET_SELECTIVE, |_, _| Ret::default());
        let this = e.mem.alloc(0xc4);
        e.mem.set_u32(this + 0x30, 0x100);
        if c.word(0) != 0 {
            e.mem.set_u32(this + 0xbc, 0x7777);
        }
        let selective = e.mem.alloc(4);
        let rigid = e.mem.alloc(4);
        e.mem.set_u8(rigid, 1);
        vec![this, selective, 1, rigid]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_0930,
        geometry::calculate_consistency(Ptr, u32)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Flag])
    .setup(|e, c| {
        object_world(e);
        let vt = make_stub_vtable(e);
        let this = e.mem.alloc(0xc4);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xb8, data);
        let mode = c.word(0);
        if mode == 1 || mode == 2 {
            let ctrl = e.mem.alloc(0x40);
            e.mem.set_u32(ctrl, vt);
            e.mem.set_u32(this + 0x0c, ctrl);
            e.register_double(fake_slot(0xa0), move |_, _| u32::from(mode == 1).into_ret());
        }
        if mode >= 3 {
            let skin = e.mem.alloc(0x20);
            e.mem
                .set_u32(skin + 0x0c, if mode == 3 { 0 } else { 0x6000 });
            e.mem.set_u32(this + 0xbc, skin);
            if mode >= 4 {
                let listener = e.mem.alloc(0x20);
                e.mem.set_u32(listener, vt);
                e.mem.set_u32(LIGHT_LISTENER_GLOBAL, listener);
                e.register_double(fake_slot(0xa0), move |_, _| {
                    (if mode == 4 { 0u32 } else { 2 }).into_ret()
                });
            }
        }
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a8_09b0, geometry::purge_renderer_data(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[0x00a5_9d30])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let vt = make_stub_vtable(e);
            let this = e.mem.alloc(0xc4);
            e.mem.set_u32(this + 0xb8, 0x4000);
            if c.word(0) != 0 {
                let skin = e.mem.alloc(0x20);
                e.mem.set_u32(skin + 0x0c, 0x4444);
                e.mem.set_u32(this + 0xbc, skin);
            }
            let renderer = e.mem.alloc(0x20);
            e.mem.set_u32(renderer, vt);
            vec![this, renderer]
        })
        .run()
        .assert_same();
}

#[test]
fn geometry_streaming_equality_process_clone_and_viewer_strings() {
    Diff::new(entry!(
        0x00a8_0430,
        geometry::register_streamables(Ptr, Ptr) -> bool
    ))
    .goes_by_address(&[0x00a5_3c30, 0x00cc_0760, 0x00a2_6df0])
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        let vt = make_stub_vtable(e);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let mode = c.word(0);
        e.register_double(FAKE_STREAM_REG_OBJ, move |_, _| {
            u32::from(mode != 0).into_ret()
        });
        let this = e.mem.alloc(0xc4);
        let data = e.mem.alloc(0x20);
        e.mem.set_u32(data, vt);
        e.mem.set_u32(this + 0xb8, data);
        if mode == 2 {
            let skin = e.mem.alloc(0x20);
            e.mem.set_u32(skin, vt);
            e.mem.set_u32(this + 0xbc, skin);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a8_0470, geometry::is_equal(Ptr, Ptr) -> u8))
        .family(&NIMAIN)
        .goes_by_address(&[
            0x00aa_10f0,
            0x00a5_3c30,
            0x00cc_0760,
            0x00a2_6df0,
            MATRIX_EQ,
            POINT_DIFFERS,
        ])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            object_world(e);
            let rtti_a = make_rtti(e, b"NiGeometry", 0);
            let rtti_b = make_rtti(e, b"Other", 0);
            let vt_a = make_stub_vtable(e);
            let vt_b = make_stub_vtable(e);
            e.register_double(0x00ff_2520, move |_, _| rtti_a.into_ret());
            e.register_double(0x00ff_2524, move |_, _| rtti_b.into_ret());
            e.mem.set_u32(vt_a + 8, 0x00ff_2520);
            e.mem.set_u32(vt_b + 8, 0x00ff_2524);
            e.register(MATRIX_EQ, |_, _| 1u32.into_ret());
            e.register(POINT_DIFFERS, |_, _| 0u32.into_ret());
            let mode = c.word(0);
            let this = e.mem.alloc(0xc4);
            let other = e.mem.alloc(0xc4);
            e.mem.set_u32(this, vt_a);
            e.mem.set_u32(other, if mode == 0 { vt_b } else { vt_a });
            let d1 = e.mem.alloc(0x20);
            let d2 = e.mem.alloc(0x20);
            e.mem.set_u32(d1, vt_a);
            e.mem.set_u32(d2, vt_a);
            e.mem.set_u32(this + 0xb8, d1);
            e.mem.set_u32(other + 0xb8, d2);
            let s1 = e.mem.alloc(0x20);
            let s2 = e.mem.alloc(0x20);
            e.mem.set_u32(s1, vt_a);
            e.mem.set_u32(s2, vt_a);
            match mode {
                1 => e.mem.set_u32(this + 0xbc, s1),
                2 => e.mem.set_u32(other + 0xbc, s2),
                3 | 4 => {
                    e.mem.set_u32(this + 0xbc, s1);
                    e.mem.set_u32(other + 0xbc, s2);
                }
                _ => (),
            }
            e.register_double(fake_slot(0x5c), move |_, a| {
                if a[0] == s1 {
                    u32::from(mode != 3)
                } else {
                    u32::from(mode != 5)
                }
                .into_ret()
            });
            vec![this, other]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_0a10, geometry::process_clone(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[
            LOCK_TAKE,
            POINTER_ASSIGN,
            NI_NEW,
            SHADER_CONSTRUCT,
            SHADER_GET_NAME,
            SHADER_SET_PROGRAM,
            0x00a5_3c30,
            0x00cc_0760,
            0x00a2_6df0,
        ])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .expect_stops(|c| c.word(0) == 4)
        .setup(|e, c| {
            object_world(e);
            register_property_lock(e);
            let vt = make_stub_vtable(e);
            let mode = c.word(0);
            let this = e.mem.alloc(0xc4);
            let clone = e.mem.alloc(0xc4);
            e.mem.set_u32(clone, vt);
            let skin = e.mem.alloc(0x20);
            e.mem.set_u32(skin, vt);
            let shader = e.mem.alloc(0x20);
            e.mem.set_u32(shader, vt);
            let name_holder = e.mem.alloc(4);
            e.mem.set_u32(name_holder, 0);
            if mode >= 1 {
                e.mem.set_u32(this + 0xbc, skin);
            }
            if mode >= 2 {
                e.mem.set_u32(this + 0xc0, shader);
            }
            e.register(POINTER_ASSIGN, |_, a| a[0].into_ret());
            e.register_double(NI_NEW, move |e, a| {
                if mode == 4 { 0 } else { e.mem.alloc(a[0]) }.into_ret()
            });
            e.register(SHADER_CONSTRUCT, |_, a| a[0].into_ret());
            e.register_double(SHADER_GET_NAME, move |_, _| name_holder.into_ret());
            e.register(SHADER_PROGRAM_GET_NAME, |_, _| 0x7777u32.into_ret());
            e.register(SHADER_SET_PROGRAM, |_, _| Ret::default());
            e.register_double(fake_slot(8), move |_, _| {
                (if mode == 2 || mode == 4 {
                    SHADER_RTTI
                } else {
                    0x1234
                })
                .into_ret()
            });
            e.register(fake_slot(0x48), |_, _| 0x8888u32.into_ret());
            e.register_double(CLONE_MAP_LOOKUP, move |e, a| {
                if a[1] == this {
                    e.mem.set_u32(a[2], clone);
                    1u32.into_ret()
                } else if mode == 1 {
                    e.mem.set_u32(a[2], 0x9999);
                    1u32.into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            let cloning = e.mem.alloc(0x10);
            let pmap = make_pointer_map(e, &[]);
            e.mem.set_u32(cloning, pmap);
            e.mem.set_u32(cloning + 4, pmap);
            vec![this, cloning]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_0b50, geometry::link_object(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[
            0x00a8_9af0,
            0x0066_b0d0,
            0x00a5_3c30,
            0x00cc_0760,
            0x00a2_6df0,
        ])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            let vt = make_stub_vtable(e);
            let d = e.mem.alloc(0x20);
            let s = e.mem.alloc(0x20);
            e.mem.set_u32(d, vt);
            e.mem.set_u32(s, vt);
            let idx = std::rc::Rc::new(std::cell::Cell::new(0u32));
            let ic = idx.clone();
            e.register_double(STREAM_GET_OBJECT, move |_, _| {
                let n = ic.get();
                ic.set(n + 1);
                match n {
                    0 => 0,
                    1 => d,
                    _ => s,
                }
                .into_ret()
            });
            e.register(0x00a6_3460, |_, _| 0u32.into_ret());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0xc4), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_0bf0, geometry::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[0x0043_9090, 0x00a5_3c30, 0x00cc_0760, 0x00a2_6df0])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            object_world(e);
            register_stream_doubles(e);
            e.register(0x00a6_34b0, |_, _| 0u32.into_ret());
            e.mem.set_u32(0x0109_b220, 0x0109_b228);
            e.register(STREAM_READ_SHADER_EXTRA, |_, _| Ret::default());
            let mode = c.word(0);
            let version = match mode {
                0 => 0x0400_0002,
                1 => 0x1400_0005,
                2 => 0x1401_0001,
                3 => 0x1402_0005,
                _ => 0x1402_0007,
            };
            let reads = std::rc::Rc::new(std::cell::Cell::new(0u32));
            let rc = reads.clone();
            e.register_double(FAKE_READ, move |e, a| {
                let n = rc.get();
                rc.set(n + 1);
                if a[2] == 1 {
                    e.mem.set_u8(a[1], 1);
                } else if a[2] == 4 {
                    e.mem.set_u32(a[1], if mode >= 3 && n == 1 { 2 } else { 0 });
                }
                a[2].into_ret()
            });
            let stream = make_stream(e, version, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let vt = make_stub_vtable(e);
            let this = e.mem.alloc(0xc4);
            e.mem.set_u32(this, vt);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_0db0, geometry::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[0x00a8_9af0, 0x00a5_3c30, 0x00cc_0760, 0x00a2_6df0])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            register_stream_doubles(e);
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let this = e.mem.alloc(0xc4);
            e.mem.set_u32(this + 0xb8, 0x4100);
            e.mem.set_u32(this + 0xbc, 0x4200);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_0e70, geometry::get_viewer_strings(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[
            STRINGS_SET_AT,
            0x00aa_1070,
            0x00a5_3c30,
            0x00cc_0760,
            0x00a2_6df0,
        ])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            object_world(e);
            all_viewer_doubles(e);
            let vt = make_stub_vtable(e);
            let this = e.mem.alloc(0xc4);
            e.mem.set_u32(this + 0xb8, 0x4100);
            if c.word(0) >= 1 {
                let shader = e.mem.alloc(0x20);
                let holder = e.mem.alloc(4);
                let shader_name = e.mem.alloc(8);
                e.mem.set_cstr(shader_name, b"Shader");
                e.mem.set_u32(holder, shader_name);
                e.mem.set_u32(shader, vt);
                e.register_double(fake_slot(8), move |_, _| holder.into_ret());
                e.mem.set_u32(this + 0xc0, shader);
            }
            if c.word(0) >= 2 {
                let skin = e.mem.alloc(0x20);
                let parts = e.mem.alloc(0x10);
                e.mem.set_u32(parts + 8, 5);
                e.mem.set_u32(skin + 0x0c, parts);
                e.mem.set_u32(this + 0xbc, skin);
            }
            let strings = make_viewer_strings(e, 12, 4);
            vec![this, strings]
        })
        .run()
        .assert_same();
}

#[test]
fn geometry_apply_transform_rounding_and_precision_distinction() {
    Diff::new(entry!(
        0x00a7_ff70,
        geometry::apply_transform(Ptr, Ptr, Ptr, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[MATRIX_MULTIPLY, MATRIX_INVERSE, BOUND_COMPUTE])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        e.register(BOUND_COMPUTE, |_, _| Ret::default());
        e.register(MATRIX_INVERSE, |e, a| {
            let inv: [f32; 9] = [
                1.0001234,
                -0.33333334,
                0.14285715,
                0.2857143,
                0.9998766,
                -0.16666667,
                -0.11111111,
                0.22222222,
                0.9444444,
            ];
            for (i, v) in inv.iter().enumerate() {
                e.mem.set_f32(a[1] + 4 * i as u32, *v);
            }
            1u32.into_ret()
        });
        e.register(MATRIX_MULTIPLY, |e, a| {
            let (l, out, r) = (a[0], a[1], a[2]);
            for row in 0..3u32 {
                for col in 0..3u32 {
                    let mut acc = 0.0f32;
                    for k in 0..3u32 {
                        acc += e.mem.f32(l + (row * 3 + k) * 4) * e.mem.f32(r + (k * 3 + col) * 4);
                    }
                    e.mem.set_f32(out + (row * 3 + col) * 4, acc);
                }
            }
            out.into_ret()
        });
        let (this, matrix, translation, _, _) = fill_apply_transform_inputs(e);
        let data = e.mem.u32(this + 0xb8);
        match c.word(1) {
            1 => e.mem.set_u32(data + 0x20, 0),
            2 => e.mem.set_u32(data + 0x24, 0),
            _ => (),
        }
        vec![this, matrix, translation, c.word(0)]
    })
    .run()
    .assert_same();

    let run_once = |cw: u16, model_space: u32| -> [u32; 6] {
        let mut e = Engine::new();
        for (addr, func) in (NIMAIN.funcs)() {
            e.register(addr, func);
        }
        e.register(BOUND_COMPUTE, |_, _| Ret::default());
        e.register(MATRIX_INVERSE, |e, a| {
            let inv: [f32; 9] = [
                1.0001234,
                -0.33333334,
                0.14285715,
                0.2857143,
                0.9998766,
                -0.16666667,
                -0.11111111,
                0.22222222,
                0.9444444,
            ];
            for (i, v) in inv.iter().enumerate() {
                e.mem.set_f32(a[1] + 4 * i as u32, *v);
            }
            1u32.into_ret()
        });
        e.register(MATRIX_MULTIPLY, |e, a| {
            let (l, out, r) = (a[0], a[1], a[2]);
            for row in 0..3u32 {
                for col in 0..3u32 {
                    let mut acc = 0.0f32;
                    for k in 0..3u32 {
                        acc += e.mem.f32(l + (row * 3 + k) * 4) * e.mem.f32(r + (k * 3 + col) * 4);
                    }
                    e.mem.set_f32(out + (row * 3 + col) * 4, acc);
                }
            }
            out.into_ret()
        });
        let (this, matrix, translation, verts, norms) = fill_apply_transform_inputs(&mut e);
        with_cw(cw, || {
            geometry::apply_transform(
                &mut e,
                Ptr::new(this),
                Ptr::new(matrix),
                Ptr::new(translation),
                model_space,
            );
        });
        [
            e.mem.u32(verts),
            e.mem.u32(verts + 4),
            e.mem.u32(verts + 8),
            e.mem.u32(norms),
            e.mem.u32(norms + 4),
            e.mem.u32(norms + 8),
        ]
    };
    assert_ne!(
        run_once(MAIN_THREAD, 0),
        run_once(WORKER_THREAD, 0),
        "world-space ApplyTransform must distinguish 24-bit main and 53-bit worker precision"
    );
    assert_ne!(
        run_once(MAIN_THREAD, 1),
        run_once(WORKER_THREAD, 1),
        "model-space ApplyTransform must distinguish 24-bit main and 53-bit worker precision"
    );
}
