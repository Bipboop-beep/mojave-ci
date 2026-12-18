//! Differential tests for `NiSpotLight` (`gamebryo-035`, 12 functions).

use super::math_world::{
    all_viewer_doubles, make_rtti, make_stream, make_viewer_strings, object_world, pool_world,
    register_stream_doubles, FAKE_STREAM_REG_OBJ, ROUNDING_BY_THREAD,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{spot_light, NIMAIN};

const SPOT_LIGHT_RTTI: u32 = 0x011f_5ec4;
const SPOT_LIGHT_SIZE: u32 = 0x114;
const FIELD_WORLD_DIR: u32 = 0xfc;
const FIELD_OUTER_SPOT_ANGLE: u32 = 0x108;
const FIELD_INNER_SPOT_ANGLE: u32 = 0x10c;
const FIELD_SPOT_EXPONENT: u32 = 0x110;
const SIGNALLING_NAN: u32 = 0x7f80_0001;

const LOCK_TAKE: u32 = 0x0040_fbf0;
const COLORS_DIFFER: u32 = 0x0043_9090;
const MATRIX_EQ: u32 = 0x004d_9ae0;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const AV_DESTRUCT: u32 = 0x00a5_a390;
const STREAM_GET_OBJECT: u32 = 0x00a6_3430;
const STREAM_GET_COUNT: u32 = 0x00a6_3460;
const POINT_LIGHT_CONSTRUCT: u32 = 0x00a7_d670;
const POINT_LIGHT_COPY_MEMBERS: u32 = 0x00a7_d6a0;
const NOTHING_STUB: u32 = 0x00a8_9af0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const LIST_REMOVE_ALL: u32 = 0x00b7_1300;
const FAKE_READ: u32 = 0x00ff_7340;
const FAKE_WRITE: u32 = 0x00ff_7344;
const FAKE_SAVE_LINK: u32 = 0x00ff_7348;
const FAKE_RTTI: u32 = 0x00ff_734c;

fn setup_world(e: &mut Engine) {
    object_world(e);
    all_viewer_doubles(e);
    register_stream_doubles(e);
    e.mem.set_cstr(0x5151_0230, b"NiSpotLight");
    e.mem.set_u32(SPOT_LIGHT_RTTI, 0x5151_0230);
    e.mem.set_cstr(0x0109_cce0, b"m_kWorldDir");
    e.mem.set_cstr(0x010a_02cc, b"m_fOuterSpotAngle");
    e.mem.set_cstr(0x010a_02b8, b"m_fInnerSpotAngle");
    e.mem.set_cstr(0x010a_02a8, b"m_fSpotExponent");
    e.register(POINT_LIGHT_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(POINT_LIGHT_COPY_MEMBERS, |_, _| Ret::default());
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(NI_FREE, |_, _| Ret::default());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(AV_DESTRUCT, |_, _| Ret::default());
    e.register(LIST_REMOVE_ALL, |_, _| Ret::default());
    e.register(LOCK_TAKE, |_, _| Ret::default());
    e.register(POINTER_ASSIGN, |_, _| Ret::default());
    e.register(NOTHING_STUB, |_, _| Ret::default());
    e.register(MATRIX_EQ, |_, _| 1u32.into_ret());
    e.register(COLORS_DIFFER, |_, _| 0u32.into_ret());
    e.register(STREAM_GET_COUNT, |_, _| 0u32.into_ret());
    e.register(STREAM_GET_OBJECT, |_, _| 0u32.into_ret());
    e.register(FAKE_READ, |_, a| a[2].into_ret());
    e.register(FAKE_WRITE, |_, a| a[2].into_ret());
    e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
}

#[test]
fn spot_light_rtti_and_thunks() {
    Diff::new(entry!(0x00a9_4d50, spot_light::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_4c60, spot_light::link_object(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[LOCK_TAKE, POINTER_ASSIGN, NOTHING_STUB])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            setup_world(e);
            pool_world(e, 1);
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(SPOT_LIGHT_SIZE), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_4c70,
        spot_light::register_streamables(Ptr, Ptr) -> u8
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let ans = c.word(0);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        e.register_double(FAKE_STREAM_REG_OBJ, move |_, _| ans.into_ret());
        vec![e.mem.alloc(SPOT_LIGHT_SIZE), stream]
    })
    .run()
    .assert_same();
}

#[test]
fn spot_light_construct_copy_clone_create_and_destructor() {
    Diff::new(entry!(0x00a9_4ce0, spot_light::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[POINT_LIGHT_CONSTRUCT])
        .control_words(ROUNDING_BY_THREAD)
        .setup(|e, _| {
            setup_world(e);
            vec![e.mem.alloc(SPOT_LIGHT_SIZE)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_4c00, spot_light::copy_members(Ptr, Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[POINT_LIGHT_COPY_MEMBERS])
        .control_words(ROUNDING_BY_THREAD)
        .setup(|e, _| {
            setup_world(e);
            let src = e.mem.alloc(SPOT_LIGHT_SIZE);
            let dst = e.mem.alloc(SPOT_LIGHT_SIZE);
            e.mem.set_f32(src + FIELD_WORLD_DIR, 0.25);
            e.mem.set_u32(src + FIELD_WORLD_DIR + 4, SIGNALLING_NAN);
            e.mem.set_f32(src + FIELD_WORLD_DIR + 8, -0.75);
            e.mem.set_f32(src + FIELD_OUTER_SPOT_ANGLE, 0.5);
            e.mem.set_u32(src + FIELD_INNER_SPOT_ANGLE, SIGNALLING_NAN);
            e.mem.set_f32(src + FIELD_SPOT_EXPONENT, 2.5);
            vec![src, dst, 0x99]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_4dd0,
        spot_light::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, POINT_LIGHT_CONSTRUCT, POINT_LIGHT_COPY_MEMBERS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let src = e.mem.alloc(SPOT_LIGHT_SIZE);
        e.mem.set_f32(src + FIELD_SPOT_EXPONENT, 3.0);
        if c.word(0) == 0 {
            e.map(0, 0x180);
            e.register(NI_NEW, |_, _| 0u32.into_ret());
        }
        vec![src, 0x55]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_4e20, spot_light::create_object() -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW, POINT_LIGHT_CONSTRUCT])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_world(e);
            if c.word(0) == 0 {
                e.register(NI_NEW, |_, _| 0u32.into_ret());
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_4d60,
        spot_light::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[LOCK_TAKE, AV_DESTRUCT, LIST_REMOVE_ALL, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        pool_world(e, 1);
        vec![e.mem.alloc(SPOT_LIGHT_SIZE), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn spot_light_is_equal_stream_io_and_viewer_strings() {
    Diff::new(entry!(0x00a9_4c80, spot_light::is_equal(Ptr, Ptr) -> bool))
        .family(&NIMAIN)
        .goes_by_address(&[COLORS_DIFFER, MATRIX_EQ, NI_FREE])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            setup_world(e);
            let rtti = make_rtti(e, b"NiSpotLight", 0);
            e.register_double(FAKE_RTTI, move |_, _| rtti.into_ret());
            let vt = e.mem.alloc(0x20);
            e.mem.set_u32(vt + 8, FAKE_RTTI);
            let a = e.mem.alloc(SPOT_LIGHT_SIZE);
            let b = e.mem.alloc(SPOT_LIGHT_SIZE);
            e.mem.set_u32(a, vt);
            e.mem.set_u32(b, vt);
            e.mem.set_f32(a + 0xc4, 1.0);
            e.mem
                .set_f32(b + 0xc4, if c.word(0) == 1 { 1.0 } else { 0.5 });
            e.mem.set_f32(a + FIELD_OUTER_SPOT_ANGLE, 0.5);
            e.mem.set_f32(b + FIELD_OUTER_SPOT_ANGLE, 0.5);
            e.mem.set_f32(a + FIELD_SPOT_EXPONENT, 1.0);
            e.mem.set_f32(b + FIELD_SPOT_EXPONENT, 1.0);
            e.mem.set_f32(a + FIELD_INNER_SPOT_ANGLE, 0.25);
            e.mem.set_f32(b + FIELD_INNER_SPOT_ANGLE, 0.25);
            match c.word(1) {
                0 => {}
                1 => e.mem.set_f32(b + FIELD_OUTER_SPOT_ANGLE, 0.6),
                2 => e.mem.set_f32(b + FIELD_SPOT_EXPONENT, 2.0),
                3 => e.mem.set_f32(b + FIELD_INNER_SPOT_ANGLE, 0.1),
                _ => {
                    e.mem.set_u32(a + FIELD_INNER_SPOT_ANGLE, 0x7fc0_0001);
                    e.mem.set_u32(b + FIELD_INNER_SPOT_ANGLE, 0x7fc0_0001);
                }
            }
            vec![a, b]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_4e40, spot_light::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[COLORS_DIFFER, POINTER_ASSIGN])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_world(e);
            let ver = if c.word(0) == 0 {
                0x1402_0004
            } else {
                0x1402_0005
            };
            let stream = make_stream(e, ver, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(SPOT_LIGHT_SIZE), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_4ee0, spot_light::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NOTHING_STUB, NI_ALLOC, NI_FREE])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            setup_world(e);
            let stream = make_stream(e, 0x1402_0005, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(SPOT_LIGHT_SIZE), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_4f70,
        spot_light::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, ARRAY_SET_AT])
    .control_words(ROUNDING_BY_THREAD)
    .setup(|e, _| {
        setup_world(e);
        let light = e.mem.alloc(SPOT_LIGHT_SIZE);
        e.mem.set_f32(light + FIELD_OUTER_SPOT_ANGLE, 0.5);
        e.mem
            .set_u32(light + FIELD_INNER_SPOT_ANGLE, SIGNALLING_NAN);
        e.mem.set_f32(light + FIELD_SPOT_EXPONENT, 2.0);
        let strings = make_viewer_strings(e, 4, 4);
        vec![light, strings]
    })
    .run()
    .assert_same();
}
