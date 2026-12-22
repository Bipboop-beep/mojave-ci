//! Differential tests for the 59 scene, math, splatter and container functions
//! in `engine_typed::scene::unplaced_a_004`.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::scene::{unplaced_a_004 as u4, SCENE};
use engine_typed::{
    ai, animation, cell_refs, crt, culling, dispatch, draw_f, extra_data, forms, game_update,
    garbage, interface, multibound, nimain, pathing, scripts, shader, sky,
};

use super::{map_page, patterned, ROUNDING_BY_THREAD};

const TRANSFORM_POINTS_FN: u32 = 0x011a_a050;
const GET_USER_NAME_IAT: u32 = 0x00fd_f014;
const USER_NAME_BUF: u32 = 0x011c_5fa0;
const FMT_PERCENT_S: u32 = 0x0101_9f08;
const FMT_COMPUTER_NAME: u32 = 0x0101_ffa8;
const COMPONENT_SCALE_ADDR: u32 = 0x011c_6294;
const DEFAULT_F30: u32 = 0x0101_6248;
const DEFAULT_F34: u32 = 0x0101_7870;
const DEFAULT_F38: u32 = 0x0101_b2d0;
const DEFAULT_F3C: u32 = 0x0101_ffc0;

const FRUSTUM_LOCAL_CTOR: u32 = 0x0062_40d0;
const FIND_BY_NAME_47A520: u32 = 0x0047_a520;
const ENTRY_OBJECT_717E50: u32 = 0x0071_7e50;

const SPLATTER_ENABLED: u32 = 0x011c_77e8;
const SPLATTER_FADE_FLAG: u32 = 0x011c_77e9;
const SPLATTER_FADE_TIME: u32 = 0x011c_77ec;
const SPLATTER_COUNT: u32 = 0x011c_77dc;
const SPLATTER_TEXTURES: u32 = 0x011c_7804;
const SPLATTER_ROOT: u32 = 0x011c_7810;
const SPLATTER_CAMERA: u32 = 0x011c_781c;
const SPLATTER_W_RADIUS: u32 = 0x0118_9500;
const SPLATTER_H_RADIUS: u32 = 0x0118_9504;
const SPLATTER_SECOND_LAYER: u32 = 0x011f_941e;

const DBL_SCALE_SIGNED: u32 = 0x0102_29b8;
const DBL_SCALE_UNSIGNED: u32 = 0x0102_29c0;
const DBL_ONE: u32 = 0x0101_2070;
const DBL_ZERO: u32 = 0x0101_2060;
const DBL_HALF: u32 = 0x0101_1588;
const DBL_MINUS_HALF: u32 = 0x0101_1598;
const FLT_HALF: u32 = 0x0101_6248;
const FLT_MINUS_HALF: u32 = 0x0102_295c;
const FLT_FAR: u32 = 0x0102_2958;
const FLT_CAMERA_Z: u32 = 0x0102_2960;

const SPD_TAG_GLOBAL: u32 = 0x011c_7830;
const SPD_TAG_LITERAL: u32 = 0x0102_2a18;
const SPLATTER_UPDATE_ENABLED: u32 = 0x011c_7834;
const SPLATTER_NODE_OWNER: u32 = 0x011c_786c;
const SPLATTER_RUNNING_TOTAL: u32 = 0x011c_7828;
const FRAME_TIMER_GLOBAL: u32 = 0x011f_6394;
const SETTING_FADE: u32 = 0x011c_fc2c;
const SETTING_FLARE_A: u32 = 0x011c_eeb4;
const SETTING_FLARE_B: u32 = 0x011c_f6a8;
const DBL_RATE_DIVISOR: u32 = 0x0102_28a0;
const SETTING_LIMIT: u32 = 0x011c_f2b8;
const SETTING_DURATION: u32 = 0x011c_fd4c;
const ROOT_NAME_LITERAL: u32 = 0x0102_28a8;
const MAKE_SPLATTER_NODE: u32 = 0x004e_08a0;

const LINK_NODE_559A70: u32 = 0x0055_9a70;
const MAP_CLEAR_438AF0: u32 = 0x0043_8af0;
const INVALID_LINK_INDEX: u32 = 0x0109_6320;
const FIND_TRANSFORM_LINK: u32 = 0x0043_b3b0;

const OPERATOR_NEW: u32 = 0x0040_1000;
const NI_ALLOCATE: u32 = 0x00aa_13e0;

fn install_splatter_constants(e: &mut Engine) {
    for addr in [
        SPLATTER_ENABLED,
        SPLATTER_W_RADIUS,
        SPLATTER_SECOND_LAYER,
        DBL_SCALE_SIGNED,
        DBL_ONE,
        DBL_HALF,
        FLT_HALF,
        FLT_MINUS_HALF,
        SPD_TAG_LITERAL,
        FRAME_TIMER_GLOBAL,
        SETTING_FADE,
        SETTING_FLARE_A,
        SETTING_FLARE_B,
        SETTING_LIMIT,
        SETTING_DURATION,
        0x011c_e918,
        0x011c_e284,
        0x011c_ede8,
        0x011c_faa0,
        0x011c_f9a4,
        0x011c_f980,
        0x011c_fae0,
        0x011c_f920,
        0x011c_eca0,
        0x011c_efe4,
        0x011c_f2c4,
        0x011c_77f4,
        0x011f_426c,
        0x011a_9478,
    ] {
        map_page(e, addr);
    }
    e.set_global::<f64>(DBL_SCALE_SIGNED, 2.0f64.powi(-31));
    e.set_global::<f64>(DBL_SCALE_UNSIGNED, 2.0f64.powi(-32));
    e.set_global::<f64>(DBL_ONE, 1.0);
    e.set_global::<f64>(DBL_ZERO, 0.0);
    e.set_global::<f64>(DBL_HALF, 0.5);
    e.set_global::<f64>(DBL_MINUS_HALF, -0.5);
    e.set_global::<f32>(FLT_HALF, 0.5);
    e.set_global::<f32>(FLT_MINUS_HALF, -0.5);
    e.set_global::<f32>(FLT_FAR, 10000.0);
    e.set_global::<f32>(FLT_CAMERA_Z, 1.00001);
    e.set_global::<f64>(DBL_RATE_DIVISOR, 0.4);
    e.mem.write(SPD_TAG_LITERAL, b"SPD\0");
    e.mem.write(ROOT_NAME_LITERAL, b"ScreenSplatterRoot\0");
}

#[test]
fn vtable_destructor_4b0530() {
    Diff::new(entry!(0x004b_0530, u4::vtable_destructor_4b0530(Ptr)))
        .family(&SCENE)
        .setup(|e, _| vec![patterned(e, 0x10)])
        .run()
        .assert_same();
}

#[test]
fn transform_points_dispatch() {
    const TARGET_FN: u32 = 0x0303_0100;
    Diff::new(entry!(
        0x004b_4a10,
        u4::transform_points_dispatch(u16, u32, u32, u32) -> u32
    ))
    .family(&SCENE)
    .inputs(&[Input::Of(&[0, 3, 0xffff, 0x7654_ffff])])
    .setup(|e, case| {
        map_page(e, TRANSFORM_POINTS_FN);
        e.set_global::<u32>(TRANSFORM_POINTS_FN, TARGET_FN);
        let count = case.word(0);
        let expected = [count & 0xffff, 0x1001, 0x2002, 0x3003];
        e.register_double(TARGET_FN, move |_, a| {
            assert_eq!(a, expected);
            a[0].wrapping_mul(17)
                .wrapping_add(a[1] ^ a[2] ^ a[3])
                .into_ret()
        });
        vec![count, 0x1001, 0x2002, 0x3003]
    })
    .run()
    .assert_same();
}

#[test]
fn report_user_computer_name() {
    Diff::new(entry!(0x004b_4a30, u4::report_user_computer_name(u32)))
        .family(&SCENE)
        .family(&leaf::LEAVES)
        .family_with_doubles(&forms::FORMS)
        .family_with_doubles(&crt::CRT)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            for addr in [USER_NAME_BUF, FMT_PERCENT_S, FMT_COMPUTER_NAME] {
                map_page(e, addr);
            }
            e.mem.write(FMT_PERCENT_S, b"%s\0");
            e.mem.write(FMT_COMPUTER_NAME, b"Computer Name: %s\0");
            let ok = case.word(0);
            e.register_double(GET_USER_NAME_IAT, move |e, a| {
                if ok != 0 {
                    e.mem.write(a[0], b"CourierSix\0");
                    e.mem.set_u32(a[1], 11);
                    1u32.into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register_double(0x00ec_623a, |e, a| {
                assert_eq!(&a[1..], &[FMT_COMPUTER_NAME, USER_NAME_BUF]);
                e.mem.write(a[0], b"Computer Name: CourierSix\0");
                25u32.into_ret()
            });
            let text = patterned(e, 0x20);
            e.mem.write(text, b"HeaderLine\0");
            vec![text]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_four_floats_quiet() {
    const X_BITS: &[u32] = &[
        1.375f32.to_bits(),
        (-0.625f32).to_bits(),
        0x7f80_0001,
        0x8000_0000,
    ];
    Diff::new(entry!(0x004b_4d10, u4::copy_four_floats_quiet(Ptr, Ptr) -> Ptr))
        .family(&SCENE)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(X_BITS), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            // A partial overlap must not overwrite an unread lane.
            let buf = patterned(e, 0x14);
            let (src, dst) = match case.word(1) {
                0 => (buf, patterned(e, 0x10)),
                1 => (buf, buf),
                2 => (buf, buf + 4),
                _ => (buf + 4, buf),
            };
            e.mem.set_u32(src, case.word(0));
            e.mem.set_u32(src + 4, (-2.3333333f32).to_bits());
            e.mem.set_u32(src + 8, 0x7f80_0007);
            e.mem.set_u32(src + 12, 4.125f32.to_bits());
            vec![src, dst]
        })
        .run()
        .assert_same();
}

#[test]
fn store_four_floats_raw() {
    const X_BITS: &[u32] = &[
        1.375f32.to_bits(),
        (-0.33333334f32).to_bits(),
        0x7f80_0001,
        0xff80_0003,
    ];
    Diff::new(entry!(
        0x004b_4d50,
        u4::store_four_floats_raw(Ptr, f32, f32, f32, f32) -> Ptr
    ))
    .family(&SCENE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(X_BITS)])
    .setup(|e, case| {
        vec![
            patterned(e, 0x10),
            case.word(0),
            (-2.625f32).to_bits(),
            0x7f80_0005,
            0.125f32.to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn load_four_lane_floats() {
    Diff::new(entry!(0x004b_4db0, u4::load_four_lane_floats(Ptr, Ptr) -> Ptr))
        .family(&SCENE)
        .family(&dispatch::DISPATCH)
        .family(&cell_refs::CELL_REFS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let src = patterned(e, 0x10);
            if case.word(0) == 0 {
                e.mem.set_f32(src, 1.375);
                e.mem.set_f32(src + 4, -2.625);
                e.mem.set_f32(src + 8, 0.33333334);
                e.mem.set_f32(src + 12, -7.125);
            } else {
                e.mem.set_u32(src, 0x7f80_0001);
                e.mem.set_u32(src + 4, 0x8000_0000);
                e.mem.set_f32(src + 8, 123.456);
                e.mem.set_f32(src + 12, -0.000125);
            }
            vec![patterned(e, 0x10), src]
        })
        .run()
        .assert_same();
}

#[test]
fn scale_vec3_zero_w() {
    const SCALES: &[u32] = &[0.33333334f32.to_bits(), (-1.75f32).to_bits(), 0x7f80_0001];
    const XS: &[u32] = &[1.375f32.to_bits(), (-4.625f32).to_bits(), 0.1f32.to_bits()];
    Diff::new(entry!(0x004b_4e50, u4::scale_vec3_zero_w(Ptr, Ptr) -> Ptr))
        .family(&SCENE)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(SCALES), Input::Of(XS), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            map_page(e, COMPONENT_SCALE_ADDR);
            e.mem.set_u32(COMPONENT_SCALE_ADDR, case.word(0));
            let src = patterned(e, 0x14);
            // Each lane reads its component and scale after the previous store.
            let dst = match case.word(2) {
                0 => patterned(e, 0x10),
                1 => src + 4,
                _ => COMPONENT_SCALE_ADDR,
            };
            e.mem.set_u32(src, case.word(1));
            e.mem.set_f32(src + 4, -2.142857);
            e.mem.set_f32(src + 8, 9.777778);
            vec![dst, src]
        })
        .run()
        .assert_same();
}

#[test]
fn motion_get_mass() {
    Diff::new(entry!(0x004b_4ea0, u4::motion_get_mass(Ptr) -> Ret))
        .family(&SCENE)
        .family(&dispatch::DISPATCH)
        .family(&engine_typed::havok::HAVOK)
        .control_words(ROUNDING_BY_THREAD)
        // No inverse mass, one whose reciprocal is inexact, and one that is not a number.
        .inputs(&[Input::Of(&[0, 0x3e99_999a, 0xc12b_3333, 0x7fa1_2345])])
        .setup(|e, case| {
            let body = patterned(e, 0x100);
            let motion = patterned(e, 0x100);
            e.mem.set_u32(motion + 0xcc, case.word(0));
            e.mem.set_u32(body + 0xe0, motion);
            vec![body]
        })
        .run()
        .assert_same();
}

#[test]
fn motion_position_from_part() {
    Diff::new(entry!(0x004b_4ec0, u4::motion_position_from_part(Ptr) -> Ptr))
        .family(&SCENE)
        .family(&dispatch::DISPATCH)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            let body = patterned(e, 0x100);
            let part = patterned(e, 0x80);
            e.mem.set_u32(body + 0xe0, part);
            vec![body]
        })
        .run()
        .assert_same();
}

#[test]
fn member_position_at_10() {
    Diff::new(entry!(0x004b_4ee0, u4::member_position_at_10(Ptr) -> Ptr))
        .family(&SCENE)
        .family(&dispatch::DISPATCH)
        .family(&leaf::LEAVES)
        .setup(|e, _| vec![patterned(e, 0x80)])
        .run()
        .assert_same();
}

#[test]
fn motion_member_at_10() {
    Diff::new(entry!(0x004b_4f00, u4::motion_member_at_10(Ptr) -> Ptr))
        .family(&SCENE)
        .family(&dispatch::DISPATCH)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            let body = patterned(e, 0x100);
            let part = patterned(e, 0x40);
            e.mem.set_u32(body + 0xe0, part);
            vec![body]
        })
        .run()
        .assert_same();
}

#[test]
fn member_at_10() {
    Diff::new(entry!(0x004b_4f20, u4::member_at_10(Ptr) -> Ptr))
        .family(&SCENE)
        .family(&leaf::LEAVES)
        .setup(|e, _| vec![patterned(e, 0x20)])
        .run()
        .assert_same();
}

#[test]
fn construct_physics_bounds() {
    Diff::new(entry!(0x004b_4f40, u4::construct_physics_bounds(Ptr) -> Ptr))
        .family(&SCENE)
        .family(&leaf::LEAVES)
        .family(&cell_refs::CELL_REFS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            for addr in [DEFAULT_F30, DEFAULT_F34, DEFAULT_F38, DEFAULT_F3C] {
                map_page(e, addr);
            }
            if case.word(0) == 0 {
                e.mem.set_f32(DEFAULT_F30, 0.5);
                e.mem.set_f32(DEFAULT_F34, 0.3);
                e.mem.set_f32(DEFAULT_F38, 250.0);
                e.mem.set_f32(DEFAULT_F3C, 0.95);
            } else {
                e.mem.set_u32(DEFAULT_F30, 0x7f80_0001);
                e.mem.set_f32(DEFAULT_F34, -0.375);
                e.mem.set_f32(DEFAULT_F38, 123.625);
                e.mem.set_u32(DEFAULT_F3C, 0x7f80_0009);
            }
            vec![patterned(e, 0x48)]
        })
        .run()
        .assert_same();
}

#[test]
fn vec4_default_construct() {
    Diff::new(entry!(0x004b_4fa0, u4::vec4_default_construct(Ptr) -> Ptr))
        .family(&SCENE)
        .control_words(ROUNDING_BY_THREAD)
        .setup(|e, _| vec![patterned(e, 0x10)])
        .run()
        .assert_same();
}

#[test]
fn vec4_zero_fill() {
    Diff::new(entry!(0x004b_4fc0, u4::vec4_zero_fill(Ptr) -> Ptr))
        .family(&SCENE)
        .control_words(ROUNDING_BY_THREAD)
        .setup(|e, _| vec![patterned(e, 0x10)])
        .run()
        .assert_same();
}

#[test]
fn vec4_store_quiet() {
    const X_BITS: &[u32] = &[
        1.375f32.to_bits(),
        (-0.625f32).to_bits(),
        0x7f80_0001,
        0xff80_0002,
    ];
    Diff::new(entry!(
        0x004b_4ff0,
        u4::vec4_store_quiet(Ptr, f32, f32, f32, f32) -> Ptr
    ))
    .family(&SCENE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(X_BITS)])
    .setup(|e, case| {
        vec![
            patterned(e, 0x10),
            case.word(0),
            (-3.125f32).to_bits(),
            0x7f80_0004,
            0.33333334f32.to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn clear_first_word_after_self() {
    Diff::new(entry!(0x004b_5020, u4::clear_first_word_after_self(Ptr) -> Ptr))
        .family(&SCENE)
        .family(&leaf::LEAVES)
        .setup(|e, _| vec![patterned(e, 0x10)])
        .run()
        .assert_same();
}

const ASIN_INPUTS: &[u32] = &[
    0xbf60_0000, // -0.875
    0xbeaa_aaab, // -0.33333334
    0x0000_0000, // 0.0
    0x3ec0_0000, // 0.375
    0x3f36_6666, // 0.7125
    0x3f7f_f972, // 0.9999
    0x7f80_0001,
];

const ATAN2_Y_INPUTS: &[u32] = &[
    0x3fb0_0000, // 1.375
    0xbf20_0000, // -0.625
    0x3eaa_aaab, // 0.33333334
    0x7f80_0001,
];

const ATAN2_X_INPUTS: &[u32] = &[
    0xc008_0000, // -2.125
    0x3f40_0000, // 0.75
    0xbdcc_cccd, // -0.1
];

fn install_asin(e: &mut Engine) {
    e.register_double(0x00ec_9610, |_, a| {
        use engine_core::abi::Arg;
        f64::take(a, &mut 0).asin().into_ret()
    });
}

#[test]
fn asinf_outer() {
    Diff::new(entry!(0x004b_5510, u4::asinf_outer(f32) -> f32))
        .family(&SCENE)
        .family_with_doubles(&crt::CRT)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(ASIN_INPUTS)])
        .setup(|e, case| {
            install_asin(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn asinf_inner() {
    Diff::new(entry!(0x004b_5530, u4::asinf_inner(f32) -> f32))
        .family(&SCENE)
        .family_with_doubles(&crt::CRT)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(ASIN_INPUTS)])
        .setup(|e, case| {
            install_asin(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

fn install_atan2(e: &mut Engine) {
    e.register_double(0x00ec_9760, |_, a| {
        use engine_core::abi::Arg;
        let mut i = 0;
        let y = f64::take(a, &mut i);
        y.atan2(f64::take(a, &mut i)).into_ret()
    });
}

#[test]
fn atan2f_outer() {
    Diff::new(entry!(0x004b_5570, u4::atan2f_outer(f32, f32) -> f32))
        .family(&SCENE)
        .family_with_doubles(&crt::CRT)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(ATAN2_Y_INPUTS), Input::Of(ATAN2_X_INPUTS)])
        .setup(|e, case| {
            install_atan2(e);
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn atan2f_inner() {
    Diff::new(entry!(0x004b_5590, u4::atan2f_inner(f32, f32) -> f32))
        .family(&SCENE)
        .family_with_doubles(&crt::CRT)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(ATAN2_Y_INPUTS), Input::Of(ATAN2_X_INPUTS)])
        .setup(|e, case| {
            install_atan2(e);
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn matrix3_element() {
    Diff::new(entry!(0x004b_55c0, u4::matrix3_element(Ptr, u32, u32) -> f32))
        .family(&SCENE)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let mat = patterned(e, 0x24);
            let vals: [u32; 9] = [
                1.125f32.to_bits(),
                (-2.375f32).to_bits(),
                0.33333334f32.to_bits(),
                4.625f32.to_bits(),
                0x7f80_0001,
                (-6.875f32).to_bits(),
                7.25f32.to_bits(),
                (-8.5f32).to_bits(),
                9.125f32.to_bits(),
            ];
            for (i, bits) in vals.into_iter().enumerate() {
                e.mem.set_u32(mat + (i as u32) * 4, bits);
            }
            vec![mat, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

fn make_scene_node(e: &mut Engine, vtable: u32, children: &[u32]) -> u32 {
    let node = patterned(e, 0xb0);
    e.mem.set_u32(node, vtable);
    let buf = if children.is_empty() {
        0
    } else {
        let arr = patterned(e, (children.len() as u32) * 4);
        for (i, &c) in children.iter().enumerate() {
            e.mem.set_u32(arr + (i as u32) * 4, c);
        }
        arr
    };
    e.mem.set_u32(node + 0xa0, buf);
    e.mem.set_u16(node + 0xa4, children.len() as u16);
    e.mem.set_u16(node + 0xa6, children.len() as u16);
    node
}

#[test]
fn find_shader_property_forward() {
    const NODE_VT: u32 = 0x0304_0000;
    const GEOM_VT: u32 = 0x0304_0100;
    const SELF_FN: u32 = 0x0304_1000;
    const NULL_FN: u32 = 0x0304_1010;
    Diff::new(entry!(0x004b_55e0, u4::find_shader_property_forward(u32) -> u32))
        .family(&SCENE)
        .family(&leaf::LEAVES)
        .family(&dispatch::DISPATCH)
        .family_with_doubles(&cell_refs::CELL_REFS)
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            map_page(e, NODE_VT);
            e.mem.set_u32(NODE_VT + 0xc, SELF_FN);
            e.mem.set_u32(NODE_VT + 0x18, NULL_FN);
            e.mem.set_u32(GEOM_VT + 0xc, NULL_FN);
            e.mem.set_u32(GEOM_VT + 0x18, SELF_FN);
            e.register(SELF_FN, |_, a| a[0].into_ret());
            e.register(NULL_FN, |_, _| 0u32.into_ret());
            let geom_bad = make_scene_node(e, GEOM_VT, &[]);
            let geom_good = make_scene_node(e, GEOM_VT, &[]);
            let geom_none = make_scene_node(e, GEOM_VT, &[]);
            let prop_bad = patterned(e, 0x24);
            e.mem.set_u32(prop_bad + 0x1c, 7);
            let prop_high = patterned(e, 0x24);
            e.mem.set_u32(prop_high + 0x1c, 13);
            let prop_good = patterned(e, 0x24);
            e.mem.set_u32(prop_good + 0x1c, 10);
            let mode = case.word(0);
            e.register_double(0x00a5_9d30, move |_, a| {
                if a[0] == geom_bad {
                    if mode == 3 { prop_high } else { prop_bad }.into_ret()
                } else if a[0] == geom_good {
                    prop_good.into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            let root = match mode {
                0 => make_scene_node(e, NODE_VT, &[]),
                1 => make_scene_node(e, NODE_VT, &[0, geom_none, geom_bad, geom_good]),
                2 => {
                    let sub = make_scene_node(e, NODE_VT, &[geom_good]);
                    make_scene_node(e, NODE_VT, &[sub, geom_bad])
                }
                3 => make_scene_node(e, NODE_VT, &[geom_bad]),
                _ => {
                    let empty_sub = make_scene_node(e, NODE_VT, &[]);
                    make_scene_node(e, NODE_VT, &[empty_sub, geom_none])
                }
            };
            vec![root]
        })
        .run()
        .assert_same();
}

#[test]
fn find_shader_property_backward() {
    const NODE_VT: u32 = 0x0305_0000;
    const GEOM_VT: u32 = 0x0305_0100;
    const SELF_FN: u32 = 0x0305_1000;
    const NULL_FN: u32 = 0x0305_1010;
    Diff::new(entry!(0x004b_5710, u4::find_shader_property_backward(u32) -> u32))
        .family(&SCENE)
        .family(&leaf::LEAVES)
        .family(&dispatch::DISPATCH)
        .family(&multibound::MULTIBOUND)
        .family_with_doubles(&cell_refs::CELL_REFS)
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            map_page(e, NODE_VT);
            e.mem.set_u32(NODE_VT + 0xc, SELF_FN);
            e.mem.set_u32(NODE_VT + 0x18, NULL_FN);
            e.mem.set_u32(GEOM_VT + 0xc, NULL_FN);
            e.mem.set_u32(GEOM_VT + 0x18, SELF_FN);
            e.register(SELF_FN, |_, a| a[0].into_ret());
            e.register(NULL_FN, |_, _| 0u32.into_ret());
            let geom_direct = make_scene_node(e, GEOM_VT, &[]);
            let geom_nested = make_scene_node(e, GEOM_VT, &[]);
            let prop_ok = patterned(e, 0x24);
            e.mem.set_u32(prop_ok + 0x1c, 12);
            let prop_bad = patterned(e, 0x24);
            e.mem.set_u32(prop_bad + 0x1c, 5);
            let mode = case.word(0);
            e.register_double(0x00a5_9d30, move |_, a| {
                if (a[0] == geom_nested && mode == 1) || (a[0] == geom_direct && mode == 2) {
                    prop_ok.into_ret()
                } else {
                    prop_bad.into_ret()
                }
            });
            let root = match mode {
                0 => make_scene_node(e, NODE_VT, &[]),
                1 => {
                    let sub = make_scene_node(e, NODE_VT, &[geom_nested]);
                    make_scene_node(e, NODE_VT, &[0, geom_direct, sub])
                }
                2 => {
                    let sub = make_scene_node(e, NODE_VT, &[geom_nested]);
                    make_scene_node(e, NODE_VT, &[geom_direct, sub])
                }
                _ => {
                    let empty = make_scene_node(e, NODE_VT, &[]);
                    make_scene_node(e, NODE_VT, &[empty])
                }
            };
            vec![root]
        })
        .run()
        .assert_same();
}

#[test]
fn test_point_in_frustum() {
    const RADII: &[u32] = &[2.375f32.to_bits(), 0x7f80_0001];
    Diff::new(entry!(
        0x004b_61d0,
        u4::test_point_in_frustum(u32, u32, u32, u32, f32) -> u8
    ))
    .family(&SCENE)
    .family(&ai::AI)
    .family(&sky::SKY)
    .family_with_doubles(&dispatch::DISPATCH)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(RADII)])
    .setup(|e, case| {
        let mode = case.word(0);
        e.register(FRUSTUM_LOCAL_CTOR, |e, a| {
            for off in (0..0x10).step_by(4) {
                e.mem.set_u32(a[0] + off, 0);
            }
            a[0].into_ret()
        });
        e.register_double(0x004b_5ff0, move |_, _| (mode == 2).into_ret());
        let camera = if mode == 0 { 0 } else { patterned(e, 0x40) };
        vec![
            1.25f32.to_bits(),
            (-3.625f32).to_bits(),
            7.125f32.to_bits(),
            camera,
            case.word(1),
        ]
    })
    .goes_by_address(&[0x0062_40d0])
    .run()
    .assert_same();
}

#[test]
fn lookup_text_key_time() {
    Diff::new(entry!(
        0x004b_6220,
        u4::lookup_text_key_time(u32, u32, u32) -> f64
    ))
    .family(&SCENE)
    .family_with_doubles(&dispatch::DISPATCH)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .family_with_doubles(&interface::INTERFACE)
    .family_with_doubles(&animation::ANIMATION)
    .family_with_doubles(&forms::FORMS)
    .family(&crt::CRT)
    .family(&pathing::PATHING)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        let mode = case.word(0);
        let obj = if mode == 0 { 0 } else { patterned(e, 0x20) };
        let ctrl = patterned(e, 0x10);
        let seq = patterned(e, 0x10);
        let keys = patterned(e, 0x10);
        let entries = patterned(e, 24);
        e.mem.set_f32(entries, 0.25);
        e.mem.set_f32(entries + 8, 0.875);
        e.mem.set_f32(entries + 16, 1.375);

        let key_null = patterned(e, 8);
        let key_miss = patterned(e, 8);
        let key_hit = patterned(e, 8);
        let str_miss = patterned(e, 0x10);
        e.mem.write(str_miss, b"EndMove\0");
        let str_hit = patterned(e, 0x10);
        e.mem.write(str_hit, b"HitStart\0");
        e.mem.set_u32(key_null, 0);
        e.mem.set_u32(key_miss, str_miss);
        e.mem.set_u32(key_hit, str_hit);
        e.mem.set_u32(entries + 4, key_null);
        e.mem.set_u32(entries + 12, key_miss);
        e.mem.set_u32(entries + 20, key_hit);

        e.register_double(0x0043_b230, move |_, _| ctrl.into_ret());
        e.register_double(0x0065_3270, move |_, _| {
            if mode == 1 { 0 } else { ctrl }.into_ret()
        });
        e.register_double(0x0043_8170, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
        e.register_double(0x0043_81b0, |e, a| {
            e.mem.set_u32(a[0], 0);
            Ret::default()
        });
        e.register_double(FIND_BY_NAME_47A520, move |_, _| {
            if mode == 2 { 0 } else { seq }.into_ret()
        });
        e.register_double(0x0070_0300, move |_, _| keys.into_ret());
        e.register_double(0x0049_5f30, move |e, a| {
            e.mem.set_u32(a[1], 3);
            entries.into_ret()
        });
        e.register(ENTRY_OBJECT_717E50, |_, a| (a[0] + 4).into_ret());
        e.register_double(0x0043_b1b0, |e, a| e.mem.u32(e.mem.u32(a[0])).into_ret());

        let name = patterned(e, 0x10);
        e.mem.write(name, b"Attack\0");
        let text = patterned(e, 0x10);
        match mode {
            3 => e.mem.write(text, b"\0"),
            5 => e.mem.write(text, b"NoMatch\0"),
            _ => e.mem.write(text, b"hit\0"),
        }
        vec![obj, name, text]
    })
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn splatter_init() {
    Diff::new(entry!(0x004d_eb30, u4::splatter_init()))
        .family_with_doubles(&SCENE)
        .family_with_doubles(&game_update::GAME_UPDATE)
        .family_with_doubles(&cell_refs::CELL_REFS)
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&culling::CULLING)
        .family(&leaf::LEAVES)
        .family_with_doubles(&animation::ANIMATION)
        .family_with_doubles(&nimain::NIMAIN)
        .family_with_doubles(&sky::SKY)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            install_splatter_constants(e);
            let mode = case.word(0);
            let enabled = u8::from(mode != 0);
            let second_layer = u8::from(mode == 2);
            e.set_global::<u8>(SPLATTER_SECOND_LAYER, second_layer);
            e.set_global::<u32>(SPLATTER_CAMERA, 0);
            e.set_global::<u32>(SPLATTER_ROOT, 0);
            e.set_global::<u32>(SPLATTER_COUNT, 7);

            let flag_slot = patterned(e, 4);
            e.mem.set_u8(flag_slot, enabled);
            let fade_slot = patterned(e, 4);
            e.mem.set_f32(fade_slot, 0.375);
            let renderer = patterned(e, 0x20);
            let path0 = patterned(e, 0x10);
            e.mem.write(path0, b"blood0.dds\0");

            e.register_double(0x0040_4eb0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            e.register_double(0x0040_4ee0, |_, _| Ret::default());
            e.register_double(0x0040_8d60, move |_, _| flag_slot.into_ret());
            e.register_double(0x0040_3e20, move |_, _| fade_slot.into_ret());
            e.register_double(0x0040_3df0, move |_, _| path0.into_ret());
            e.register_double(0x0043_c4b0, move |_, _| renderer.into_ret());
            e.register_double(0x004d_ee10, move |_, _| {
                if mode == 2 { 1366u32 } else { 1280u32 }.into_ret()
            });
            e.register_double(0x004d_ee70, move |_, _| {
                if mode == 2 { 768u32 } else { 720u32 }.into_ret()
            });
            let failed_allocation = match mode {
                3 => 2,
                4 => 1,
                _ => 0,
            };
            let count = e.mem.alloc(4);
            e.mem.set_u32(count, 0);
            e.register_double(NI_ALLOCATE, move |e, a| {
                let n = e.mem.u32(count) + 1;
                e.mem.set_u32(count, n);
                if n == failed_allocation {
                    return 0u32.into_ret();
                }
                patterned(e, a[0]).into_ret()
            });
            e.register_double(0x00a7_12f0, |_, a| a[0].into_ret());
            e.register_double(0x00a5_ecb0, |_, a| a[0].into_ret());
            e.register_double(0x0066_b0d0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            e.register_double(0x0044_0460, |_, _| Ret::default());
            e.register_double(0x0043_d410, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                a[0].into_ret()
            });
            e.register_double(0x00a5_9c60, |_, _| Ret::default());
            e.register_double(0x00a7_01b0, |_, _| Ret::default());
            e.register_double(0x00a7_1b70, |e, a| {
                for off in (0..0x1c).step_by(4) {
                    e.mem.set_u32(a[0] + off, 0);
                }
                a[0].into_ret()
            });
            e.register_double(0x00a6_faf0, |_, _| Ret::default());
            e.register_double(0x0063_fb70, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn splatter_load_texture() {
    Diff::new(entry!(0x004d_eed0, u4::splatter_load_texture(Ptr, u8) -> bool))
        .family(&SCENE)
        .family_with_doubles(&sky::SKY)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 255])])
        .setup(|e, case| {
            map_page(e, SPLATTER_TEXTURES);
            e.register_double(0x0063_fb70, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            let path = patterned(e, 0x10);
            e.mem.write(path, b"tex.dds\0");
            vec![path, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn splatter_set_fade_time() {
    const FADES: &[u32] = &[1.375f32.to_bits(), (-0.25f32).to_bits(), 0x7f80_0001];
    Diff::new(entry!(0x004d_ef00, u4::splatter_set_fade_time(f32, u8) -> bool))
        .family(&SCENE)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(FADES), Input::Of(&[0, 1, 7])])
        .setup(|e, case| {
            map_page(e, SPLATTER_FADE_TIME);
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn splatter_shutdown() {
    Diff::new(entry!(0x004d_ef20, u4::splatter_shutdown()))
        .family_with_doubles(&SCENE)
        .family(&leaf::LEAVES)
        .family_with_doubles(&garbage::GARBAGE)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            map_page(e, SPLATTER_ENABLED);
            let root = patterned(e, 0xb0);
            let cam = patterned(e, 0x20);
            e.set_global::<u8>(SPLATTER_ENABLED, case.word(0) as u8);
            e.set_global::<u32>(SPLATTER_ROOT, root);
            e.set_global::<u32>(SPLATTER_CAMERA, cam);
            e.set_global::<u32>(SPLATTER_TEXTURES, 0x1111);
            e.set_global::<u32>(SPLATTER_TEXTURES + 4, 0x2222);
            e.set_global::<u32>(SPLATTER_TEXTURES + 8, 0x3333);
            e.register_double(0x004d_ffa0, |e, a| {
                e.mem.set_u32(a[0], 0);
                Ret::default()
            });
            e.register_double(0x0066_b0d0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn node_clear_temp_effects() {
    Diff::new(entry!(0x004d_ef90, u4::node_clear_temp_effects(Ptr)))
        .family(&SCENE)
        .family_with_doubles(&garbage::GARBAGE)
        .setup(|e, _| {
            e.register_double(0x004d_ffa0, |e, a| {
                e.mem.set_u32(a[0], 0);
                Ret::default()
            });
            vec![patterned(e, 0xb0)]
        })
        .run()
        .assert_same();
}

#[test]
fn splatter_reset() {
    Diff::new(entry!(0x004d_efb0, u4::splatter_reset()))
        .family(&SCENE)
        .family(&leaf::LEAVES)
        .family_with_doubles(&garbage::GARBAGE)
        .family_with_doubles(&game_update::GAME_UPDATE)
        .family_with_doubles(&sky::SKY)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            install_splatter_constants(e);
            let root = patterned(e, 0xb0);
            e.set_global::<u8>(SPLATTER_ENABLED, case.word(0) as u8);
            e.set_global::<u8>(SPLATTER_SECOND_LAYER, case.word(1) as u8);
            e.set_global::<u32>(SPLATTER_ROOT, root);
            e.set_global::<u32>(SPLATTER_COUNT, 9);
            e.set_global::<f32>(SPLATTER_FADE_TIME, 2.5);
            e.set_global::<u8>(SPLATTER_FADE_FLAG, 1);
            let path = patterned(e, 0x10);
            e.mem.write(path, b"reset.dds\0");
            e.register_double(0x004d_ffa0, |e, a| {
                e.mem.set_u32(a[0], 0);
                Ret::default()
            });
            e.register_double(0x0040_3df0, move |_, _| path.into_ret());
            e.register_double(0x0063_fb70, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn splatter_build_geometry() {
    const NODE_VT: u32 = 0x0306_0000;
    const ATTACH_FN: u32 = 0x0306_1000;
    Diff::new(entry!(
        0x004d_f040,
        u4::splatter_build_geometry(u32, f32, f32) -> Ptr
    ))
    .family_with_doubles(&SCENE)
    .family_with_doubles(&crt::CRT)
    .family_with_doubles(&dispatch::DISPATCH)
    .family_with_doubles(&forms::FORMS)
    .family(&pathing::PATHING)
    .family_with_doubles(&nimain::NIMAIN)
    .family_with_doubles(&shader::SHADER)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .family_with_doubles(&game_update::GAME_UPDATE)
    .family(&leaf::LEAVES)
    .control_words(ROUNDING_BY_THREAD)
    // Empty geometry also covers null array allocations. Later cases fail
    // the node, first shape/property, or second shape/property allocation.
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]), Input::Flag])
    .expect_stops(|case| matches!(case.word(0), 4 | 6 | 8))
    .setup(|e, case| {
        install_splatter_constants(e);
        map_page(e, NODE_VT);
        e.mem.set_u32(NODE_VT + 0xdc, ATTACH_FN);
        e.register(ATTACH_FN, |_, _| Ret::default());

        let mode = case.word(0);
        let count = match mode {
            0 | 3 => 0,
            1 => 1,
            _ => 2,
        };
        let second = case.word(1) != 0 || mode >= 7;
        e.set_global::<u8>(SPLATTER_SECOND_LAYER, u8::from(second));
        e.set_global::<f32>(SPLATTER_W_RADIUS, 0.875);
        e.set_global::<f32>(SPLATTER_H_RADIUS, 0.5);
        e.set_global::<u32>(SPLATTER_TEXTURES, 0x1010);
        e.set_global::<u32>(SPLATTER_TEXTURES + 4, 0x2020);
        e.set_global::<u32>(SPLATTER_TEXTURES + 8, 0x3030);

        let setting_val = patterned(e, 4);
        e.mem.set_f32(setting_val, 0.375);
        e.register_double(0x0040_3e20, move |e, a| {
            let v = match a[0] {
                0x011c_faa0 => 0.45f32,
                0x011c_f9a4 => 0.15,
                0x011c_f980 => 1.75,
                0x011c_fae0 => 0.625,
                0x011c_f920 => 2.25,
                0x011c_eca0 => 1.125,
                0x011c_efe4 => 0.5,
                _ => 0.225,
            };
            e.mem.set_f32(setting_val, v);
            setting_val.into_ret()
        });
        e.register_double(OPERATOR_NEW, move |e, a| {
            if mode == 3 { 0u32 } else { patterned(e, a[0]) }.into_ret()
        });
        let mut allocation = 0;
        e.register_double(NI_ALLOCATE, move |e, a| {
            allocation += 1;
            if mode == allocation + 3 {
                0u32
            } else {
                patterned(e, a[0])
            }
            .into_ret()
        });
        e.register_double(0x00a5_ecb0, |e, a| {
            e.mem.set_u32(a[0], NODE_VT);
            a[0].into_ret()
        });
        let rng_state = patterned(e, 4);
        e.register_double(0x00a7_4410, move |e, a| {
            assert_eq!(e.mem.u32(rng_state), count * 5);
            assert_eq!(a[1], count * 4);
            a[0].into_ret()
        });
        e.register_double(0x00b8_1200, |_, a| a[0].into_ret());
        e.register_double(0x0043_9410, |_, _| Ret::default());
        e.register_double(0x00b5_7e30, |_, _| Ret::default());
        e.register_double(0x0066_b0d0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register_double(0x0047_6be0, move |e, a| {
            assert_eq!(a[0], rng_state);
            let draws = [
                0x9eca_5913u32,
                0x1133_4455,
                0xd895_71ac,
                0x724a_9871,
                0xef2a_6598,
                0x2fee_36aa,
                0x8181_bb12,
                0x5347_091f,
                0xc974_6835,
                0x1862_abcd,
            ];
            let i = e.mem.u32(rng_state);
            e.mem.set_u32(rng_state, i + 1);
            draws[i as usize].into_ret()
        });
        e.mem.set_u32(rng_state, 0);
        e.register_double(0x0047_6c00, move |_, _| rng_state.into_ret());
        e.register_double(0x0047_6b70, |_, a| {
            let lo = f32::from_bits(a[0]);
            let hi = f32::from_bits(a[1]);
            f64::from(lo + (hi - lo) * 0.375).into_ret()
        });
        vec![count, 1.375f32.to_bits(), 0.625f32.to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn matrix3_set_identity() {
    Diff::new(entry!(0x004d_fdd0, u4::matrix3_set_identity(Ptr)))
        .family(&SCENE)
        .control_words(ROUNDING_BY_THREAD)
        .setup(|e, _| vec![patterned(e, 0x24)])
        .run()
        .assert_same();
}

#[test]
fn point2_add() {
    const AX_BITS: &[u32] = &[1.375f32.to_bits(), (-0.33333334f32).to_bits(), 0x7f80_0001];
    const BX_BITS: &[u32] = &[
        (-2.625f32).to_bits(),
        0.1f32.to_bits(),
        0x4049_0fdb, // 3.1415927
    ];
    Diff::new(entry!(0x004d_fe30, u4::point2_add(Ptr, Ptr, Ptr) -> Ptr))
        .family(&SCENE)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(AX_BITS), Input::Of(BX_BITS)])
        .setup(|e, case| {
            let a = patterned(e, 8);
            let b = patterned(e, 8);
            e.mem.set_u32(a, case.word(0));
            e.mem.set_f32(a + 4, -4.3333335);
            e.mem.set_u32(b, case.word(1));
            e.mem.set_f32(b + 4, 1.7777778);
            vec![a, patterned(e, 8), b]
        })
        .run()
        .assert_same();
}

#[test]
fn splatter_set_property_texture() {
    Diff::new(entry!(
        0x004d_fe80,
        u4::splatter_set_property_texture(Ptr, u32, Ptr)
    ))
    .family_with_doubles(&SCENE)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register_double(0x0066_b0d0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        vec![patterned(e, 0x80), case.word(0), patterned(e, 0x10)]
    })
    .run()
    .assert_same();
}

#[test]
fn random_signed_unit() {
    Diff::new(entry!(0x004d_fea0, u4::random_signed_unit() -> f32))
        .family(&SCENE)
        .family_with_doubles(&forms::FORMS)
        .family_with_doubles(&dispatch::DISPATCH)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[
            0,
            1,
            0x1234_5678,
            0x7fff_ffff,
            0x8000_0001,
            0xffff_ffff,
        ])])
        .setup(|e, case| {
            install_splatter_constants(e);
            let rng = patterned(e, 0x10);
            let raw = case.word(0);
            e.register_double(0x0047_6c00, move |_, _| rng.into_ret());
            e.register_double(0x0047_6be0, move |_, _| raw.into_ret());
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn rng_signed_unit() {
    Diff::new(entry!(0x004d_fec0, u4::rng_signed_unit(Ptr) -> f32))
        .family(&SCENE)
        .family_with_doubles(&dispatch::DISPATCH)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[
            0,
            1,
            0x1234_5678,
            0x7fff_ffff,
            0x8000_0001,
            0xffff_ffff,
        ])])
        .setup(|e, case| {
            install_splatter_constants(e);
            let raw = case.word(0);
            e.register_double(0x0047_6be0, move |_, _| raw.into_ret());
            vec![patterned(e, 0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn random_chance() {
    const CHANCES: &[u32] = &[
        0.125f32.to_bits(),
        0.5f32.to_bits(),
        0.875f32.to_bits(),
        0x7f80_0001,
    ];
    Diff::new(entry!(0x004d_ff00, u4::random_chance(f32) -> bool))
        .family(&SCENE)
        .family_with_doubles(&forms::FORMS)
        .family_with_doubles(&dispatch::DISPATCH)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(CHANCES)])
        .setup(|e, case| {
            install_splatter_constants(e);
            let rng = patterned(e, 0x10);
            e.register_double(0x0047_6c00, move |_, _| rng.into_ret());
            e.register_double(0x0047_6be0, |_, _| 0x8000_0000u32.into_ret());
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn rng_chance() {
    const CHANCES: &[u32] = &[
        0.25f32.to_bits(),
        0.5f32.to_bits(),
        0.75f32.to_bits(),
        0x7f80_0001,
    ];
    Diff::new(entry!(0x004d_ff20, u4::rng_chance(Ptr, f32) -> bool))
        .family(&SCENE)
        .family_with_doubles(&dispatch::DISPATCH)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[
            Input::Of(&[0x4000_0000, 0x8000_0000, 0xc000_0000]),
            Input::Of(CHANCES),
        ])
        .setup(|e, case| {
            install_splatter_constants(e);
            let raw = case.word(0);
            e.register_double(0x0047_6be0, move |_, _| raw.into_ret());
            vec![patterned(e, 0x10), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn rng_unit() {
    Diff::new(entry!(0x004d_ff60, u4::rng_unit(Ptr) -> f32))
        .family(&SCENE)
        .family_with_doubles(&dispatch::DISPATCH)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[
            0,
            1,
            0x1234_5678,
            0x7fff_ffff,
            0x8000_0001,
            0xffff_ffff,
        ])])
        .setup(|e, case| {
            install_splatter_constants(e);
            let raw = case.word(0);
            e.register_double(0x0047_6be0, move |_, _| raw.into_ret());
            vec![patterned(e, 0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn spd_tag_create() {
    Diff::new(entry!(0x004e_0050, u4::spd_tag_create()))
        .family(&SCENE)
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&cell_refs::CELL_REFS)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            install_splatter_constants(e);
            let ok = case.word(0);
            e.register_double(OPERATOR_NEW, move |e, a| {
                if ok != 0 { patterned(e, a[0]) } else { 0 }.into_ret()
            });
            e.register_double(0x0043_8170, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                a[0].into_ret()
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn spd_tag_destroy() {
    Diff::new(entry!(0x004e_00d0, u4::spd_tag_destroy()))
        .family(&SCENE)
        .family_with_doubles(&forms::FORMS)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            map_page(e, SPD_TAG_GLOBAL);
            let tag = if case.word(0) != 0 {
                patterned(e, 4)
            } else {
                0
            };
            e.set_global::<u32>(SPD_TAG_GLOBAL, tag);
            e.register_double(0x004b_9900, |_, a| a[0].into_ret());
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn splatter_update_frame() {
    const OWNER_VT: u32 = 0x0307_0000;
    const DETACH_AT_FN: u32 = 0x0307_1000;
    Diff::new(entry!(0x004e_0110, u4::splatter_update_frame()))
        .family_with_doubles(&SCENE)
        .family(&leaf::LEAVES)
        .family(&dispatch::DISPATCH)
        .family(&scripts::SCRIPTS)
        .family(&animation::ANIMATION)
        .family_with_doubles(&game_update::GAME_UPDATE)
        .family_with_doubles(&forms::FORMS)
        .family(&draw_f::DRAW_F)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            install_splatter_constants(e);
            map_page(e, OWNER_VT);
            e.mem.set_u32(OWNER_VT + 0xf0, DETACH_AT_FN);
            e.register(DETACH_AT_FN, |e, a| {
                let children = e.mem.u32(a[0] + 0xa0);
                assert_eq!(a[1], 1);
                e.mem.set_u32(children + 4 * a[1], 0);
                Ret::default()
            });
            let mode = case.word(0);
            e.set_global::<u8>(SPLATTER_UPDATE_ENABLED, u8::from(mode != 0));
            e.set_global::<u32>(SPLATTER_RUNNING_TOTAL, 12);
            e.set_global::<u32>(SPD_TAG_GLOBAL, SPD_TAG_LITERAL);
            e.set_global::<f32>(
                FRAME_TIMER_GLOBAL + 0xc,
                if mode == 3 { 0.08125 } else { 0.375 },
            );

            // Three child nodes: expired, fading (ratio >= threshold), and young (ratio < threshold), plus null slot.
            let n_expired = patterned(e, 0x20);
            let n_fading = patterned(e, 0x20);
            let n_young = patterned(e, 0x20);
            let e_expired = patterned(e, 0x20);
            let e_fading = patterned(e, 0x20);
            let e_young = patterned(e, 0x20);

            // timer fields live at extra + 0xc (rotate_of returns extra + 0xc)
            e.mem.set_f32(e_expired + 0xc, 1.75);
            e.mem.set_f32(e_expired + 0x10, 2.0);
            e.mem.set_f32(e_expired + 0x14, 1.0);
            e.mem.set_u32(e_expired + 0x18, 4);

            e.mem.set_f32(e_fading + 0xc, 1.125);
            e.mem.set_f32(e_fading + 0x10, 2.0);
            e.mem.set_f32(e_fading + 0x14, 1.0);
            e.mem.set_u32(e_fading + 0x18, 3);

            e.mem.set_f32(e_young + 0xc, 0.125);
            e.mem.set_f32(e_young + 0x10, 2.5);
            e.mem.set_f32(e_young + 0x14, 1.0);
            e.mem.set_u32(e_young + 0x18, 2);

            let owner = if mode == 3 {
                make_scene_node(e, OWNER_VT, &[])
            } else {
                make_scene_node(e, OWNER_VT, &[0, n_expired, n_fading, n_young])
            };
            e.set_global::<u32>(SPLATTER_NODE_OWNER, owner);

            e.register_double(0x00a5_bdd0, move |_, a| {
                if a[0] == n_expired {
                    e_expired
                } else if a[0] == n_fading {
                    e_fading
                } else {
                    e_young
                }
                .into_ret()
            });
            e.register_double(0x00a5_9c60, |_, _| Ret::default());
            e.register_double(0x0043_d410, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                a[0].into_ret()
            });

            let setting_val = patterned(e, 4);
            e.register_double(0x0040_3e20, move |e, a| {
                let v = match a[0] {
                    SETTING_FADE => 0.5f32,
                    SETTING_FLARE_A => 0.75,
                    _ => 1.25,
                };
                e.mem.set_f32(setting_val, v);
                setting_val.into_ret()
            });
            e.register_double(0x004d_e8a0, |_, _| Ret::default());
            e.register_double(0x004d_e8b0, |_, _| Ret::default());
            e.register_double(0x004d_e8c0, |_, _| Ret::default());
            e.register_double(0x004d_e8d0, move |_, _| {
                if mode == 2 { 1.0f64 } else { 0.625f64 }.into_ret()
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn spd_tag_get() {
    Diff::new(entry!(0x004e_0320, u4::spd_tag_get() -> u32))
        .family(&SCENE)
        .inputs(&[Input::Of(&[0, 0x1234_5678, 0xdead_beef])])
        .setup(|e, case| {
            map_page(e, SPD_TAG_GLOBAL);
            e.set_global::<u32>(SPD_TAG_GLOBAL, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn splatter_add() {
    const ROOT_VT: u32 = 0x0308_0000;
    const ATTACH_FN: u32 = 0x0308_1000;
    Diff::new(entry!(0x004e_0330, u4::splatter_add(u32, u32)))
        .family_with_doubles(&SCENE)
        .family_with_doubles(&multibound::MULTIBOUND)
        .family(&extra_data::EXTRA_DATA)
        .family_with_doubles(&game_update::GAME_UPDATE)
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&nimain::NIMAIN)
        .family_with_doubles(&cell_refs::CELL_REFS)
        .family(&leaf::LEAVES)
        .family_with_doubles(&shader::SHADER)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            install_splatter_constants(e);
            map_page(e, ROOT_VT);
            e.mem.set_u32(ROOT_VT + 0xdc, ATTACH_FN);
            e.register(ATTACH_FN, |_, _| Ret::default());

            let mode = case.word(0);
            e.set_global::<u8>(SPLATTER_UPDATE_ENABLED, u8::from(mode != 0));
            e.set_global::<u32>(
                SPLATTER_RUNNING_TOTAL,
                match mode {
                    1 => 10,
                    3 => 8,
                    _ => 3,
                },
            );
            e.set_global::<u32>(SPD_TAG_GLOBAL, SPD_TAG_LITERAL);
            let root = patterned(e, 0x40);
            e.mem.set_u32(root, ROOT_VT);
            e.set_global::<u32>(SPLATTER_NODE_OWNER, root);

            let limit_slot = patterned(e, 4);
            e.mem.set_u32(limit_slot, 10);
            e.register_double(0x0043_d4d0, move |_, _| limit_slot.into_ret());
            let dur_slot = patterned(e, 4);
            e.mem.set_f32(dur_slot, 3.625);
            e.register_double(0x0040_3e20, move |_, _| dur_slot.into_ret());

            let node = patterned(e, 0x40);
            e.register_double(MAKE_SPLATTER_NODE, move |_, a| {
                assert_eq!(a[0], if mode == 3 { 2 } else { 5 });
                node.into_ret()
            });
            e.register_double(NI_ALLOCATE, move |e, a| {
                if mode == 4 { 0 } else { patterned(e, a[0]) }.into_ret()
            });
            e.register_double(0x00a7_b440, |e, a| {
                e.mem.set_u32(a[0] + 8, a[1]);
                a[0].into_ret()
            });
            e.register_double(0x00a5_bca0, |_, _| Ret::default());
            e.register_double(0x0043_8170, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                a[0].into_ret()
            });
            e.register_double(0x00a5_b950, |_, _| Ret::default());
            e.register_double(0x0043_81b0, |e, a| {
                e.mem.set_u32(a[0], 0);
                Ret::default()
            });
            e.register_double(0x00b8_1420, |_, _| Ret::default());
            e.register_double(0x0043_d410, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                a[0].into_ret()
            });
            e.register_double(0x00a5_9c60, |_, _| Ret::default());

            let duration = if mode == 2 {
                2.375f32.to_bits()
            } else {
                (-0.5f32).to_bits()
            };
            vec![5, duration]
        })
        .goes_by_address(&[0x004e_08a0])
        .run()
        .assert_same();
}

#[test]
fn splatter_extra_data_construct() {
    Diff::new(entry!(
        0x004e_04e0,
        u4::splatter_extra_data_construct(Ptr, Ptr) -> Ptr
    ))
    .family(&SCENE)
    .family_with_doubles(&nimain::NIMAIN)
    .setup(|e, _| {
        map_page(e, SPD_TAG_GLOBAL);
        e.set_global::<u32>(SPD_TAG_GLOBAL, SPD_TAG_LITERAL);
        e.register_double(0x00a7_b440, |e, a| {
            e.mem.set_u32(a[0] + 8, a[1]);
            a[0].into_ret()
        });
        let vals = patterned(e, 0x10);
        e.mem.set_f32(vals, 0.25);
        e.mem.set_f32(vals + 4, 2.75);
        e.mem.set_f32(vals + 8, 1.0);
        e.mem.set_u32(vals + 12, 6);
        vec![patterned(e, 0x1c), vals]
    })
    .run()
    .assert_same();
}

#[test]
fn list_push_item() {
    Diff::new(entry!(0x004e_d8c0, u4::list_push_item(Ptr, Ptr)))
        .family(&SCENE)
        .family_with_doubles(&dispatch::DISPATCH)
        .setup(|e, _| {
            let node = patterned(e, 0x10);
            e.register_double(0x0049_fa80, move |_, _| node.into_ret());
            e.register(LINK_NODE_559A70, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            let item = patterned(e, 4);
            e.mem.set_u32(item, 0xface_b00c);
            vec![patterned(e, 0x10), item]
        })
        .goes_by_address(&[0x0055_9a70])
        .run()
        .assert_same();
}

trait MapDestructorCases {
    fn map_destructor(self) -> Diff;
}

impl MapDestructorCases for Diff {
    fn map_destructor(self) -> Diff {
        self.family(&SCENE)
            .family_with_doubles(&dispatch::DISPATCH)
            .inputs(&[Input::Flag])
            .setup(|e, case| {
                e.register(MAP_CLEAR_438AF0, |e, a| {
                    e.mem.set_u32(a[0] + 0xc, 0);
                    Ret::default()
                });
                e.register_double(0x00aa_10f0, |e, a| {
                    if a[0] != 0 {
                        e.mem.set_u32(a[0], 0xdead_b000);
                    }
                    Ret::default()
                });
                let map = patterned(e, 0x14);
                let buckets = if case.word(0) != 0 {
                    patterned(e, 0x10)
                } else {
                    0
                };
                e.mem.set_u32(map + 8, buckets);
                vec![map]
            })
    }
}

#[test]
fn map_destruct_31f4() {
    Diff::new(entry!(0x004e_d9d0, u4::map_destruct_31f4(Ptr)))
        .map_destructor()
        .goes_by_address(&[0x0043_8af0])
        .run()
        .assert_same();
}

#[test]
fn map_base_destruct_3254() {
    Diff::new(entry!(0x004e_da30, u4::map_base_destruct_3254(Ptr)))
        .map_destructor()
        .goes_by_address(&[0x0043_8af0])
        .run()
        .assert_same();
}

#[test]
fn map_destruct_3214() {
    Diff::new(entry!(0x004e_dad0, u4::map_destruct_3214(Ptr)))
        .map_destructor()
        .goes_by_address(&[0x0043_8af0])
        .run()
        .assert_same();
}

#[test]
fn map_base_destruct_3274() {
    Diff::new(entry!(0x004e_db30, u4::map_base_destruct_3274(Ptr)))
        .map_destructor()
        .goes_by_address(&[0x0043_8af0])
        .run()
        .assert_same();
}

#[test]
fn wading_water_map_destruct() {
    Diff::new(entry!(0x004e_dbd0, u4::wading_water_map_destruct(Ptr)))
        .map_destructor()
        .goes_by_address(&[0x0043_8af0])
        .run()
        .assert_same();
}

#[test]
fn wading_water_map_base_destruct() {
    Diff::new(entry!(0x004e_dc30, u4::wading_water_map_base_destruct(Ptr)))
        .map_destructor()
        .goes_by_address(&[0x0043_8af0])
        .run()
        .assert_same();
}

#[test]
fn texture_type_array_destruct() {
    Diff::new(entry!(0x004e_dc60, u4::texture_type_array_destruct(Ptr)))
        .family(&SCENE)
        .family_with_doubles(&dispatch::DISPATCH)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register_double(0x004e_de70, |e, a| {
                if a[0] != 0 {
                    e.mem.set_u32(a[0], 0xdead_a001);
                }
                Ret::default()
            });
            let arr = patterned(e, 0x10);
            let buf = if case.word(0) != 0 {
                patterned(e, 0x10)
            } else {
                0
            };
            e.mem.set_u32(arr + 4, buf);
            vec![arr]
        })
        .run()
        .assert_same();
}

#[test]
fn filter_mode_array_destruct() {
    Diff::new(entry!(0x004e_dcc0, u4::filter_mode_array_destruct(Ptr)))
        .family(&SCENE)
        .family_with_doubles(&dispatch::DISPATCH)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register_double(0x004e_de70, |e, a| {
                if a[0] != 0 {
                    e.mem.set_u32(a[0], 0xdead_a002);
                }
                Ret::default()
            });
            let arr = patterned(e, 0x10);
            let buf = if case.word(0) != 0 {
                patterned(e, 0x10)
            } else {
                0
            };
            e.mem.set_u32(arr + 4, buf);
            vec![arr]
        })
        .run()
        .assert_same();
}

#[test]
fn controllers_clear_object_links() {
    const LEAF_VT: u32 = 0x0309_0000;
    const NULL_FN: u32 = 0x0309_1000;
    Diff::new(entry!(
        0x004f_05c0,
        u4::controllers_clear_object_links(Ptr, u32)
    ))
    .family(&SCENE)
    .family_with_doubles(&dispatch::DISPATCH)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .family_with_doubles(&animation::ANIMATION)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        map_page(e, INVALID_LINK_INDEX);
        e.set_global::<u16>(INVALID_LINK_INDEX, 0xffff);
        map_page(e, LEAF_VT);
        e.mem.set_u32(LEAF_VT + 0xc, NULL_FN);
        e.register(NULL_FN, |_, _| 0u32.into_ret());

        let c1 = patterned(e, 0x20);
        let c2 = patterned(e, 0x20);
        let c3 = patterned(e, 0x20);
        let has_chain = case.word(0) != 0;
        e.register_double(0x0043_b230, move |_, _| {
            if has_chain { c1 } else { 0 }.into_ret()
        });
        e.register_double(0x004a_8a90, move |_, a| {
            if a[0] == c1 {
                c2
            } else if a[0] == c2 {
                c3
            } else {
                0
            }
            .into_ret()
        });
        e.register_double(0x0065_3270, move |_, a| {
            if a[0] == 0x011f_36bc && a[1] == c1 {
                c1
            } else if a[0] == 0x011f_36e4 && a[1] == c2 {
                c2
            } else {
                0
            }
            .into_ret()
        });
        e.register(FIND_TRANSFORM_LINK, |_, _| 2u32.into_ret());
        e.register_double(0x0043_b320, |_, _| Ret::default());
        e.register_double(0x00a3_5910, |_, _| 3u32.into_ret());
        e.register_double(0x00a3_5fc0, |_, _| Ret::default());

        let target = patterned(e, 0x20);
        e.mem.set_u32(target, LEAF_VT);
        vec![patterned(e, 0x20), target]
    })
    .run()
    .assert_same();
}

#[test]
fn clear_transform_target_links() {
    const NODE_VT: u32 = 0x030a_0000;
    const LEAF_VT: u32 = 0x030a_0100;
    const SELF_FN: u32 = 0x030a_1000;
    const NULL_FN: u32 = 0x030a_1010;
    Diff::new(entry!(
        0x004f_0640,
        u4::clear_transform_target_links(Ptr, u32)
    ))
    .family(&SCENE)
    .family(&leaf::LEAVES)
    .family(&dispatch::DISPATCH)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    // Even a null object reaches the virtual node query.
    .expect_stops(|case| case.word(0) == 2)
    .setup(|e, case| {
        map_page(e, INVALID_LINK_INDEX);
        e.set_global::<u16>(INVALID_LINK_INDEX, 0xffff);
        map_page(e, NODE_VT);
        e.mem.set_u32(NODE_VT + 0xc, SELF_FN);
        e.mem.set_u32(LEAF_VT + 0xc, NULL_FN);
        e.register(SELF_FN, |_, a| a[0].into_ret());
        e.register(NULL_FN, |_, _| 0u32.into_ret());

        let leaf_hit = make_scene_node(e, LEAF_VT, &[]);
        let leaf_miss = make_scene_node(e, LEAF_VT, &[]);
        let root = match case.word(0) {
            0 => leaf_miss,
            1 => make_scene_node(e, NODE_VT, &[leaf_hit, leaf_miss]),
            _ => 0,
        };
        e.register_double(FIND_TRANSFORM_LINK, move |_, a| {
            if a[1] == leaf_hit { 4u32 } else { 0xffffu32 }.into_ret()
        });
        e.register_double(0x0043_b320, |e, a| {
            e.mem.set_u32(a[0] + 4, a[1]);
            Ret::default()
        });
        vec![patterned(e, 0x20), root]
    })
    .run()
    .assert_same();
}

#[test]
fn clear_tread_target_links() {
    const NODE_VT: u32 = 0x030b_0000;
    const LEAF_VT: u32 = 0x030b_0100;
    const SELF_FN: u32 = 0x030b_1000;
    const NULL_FN: u32 = 0x030b_1010;
    Diff::new(entry!(0x004f_06d0, u4::clear_tread_target_links(Ptr, u32)))
        .family(&SCENE)
        .family(&leaf::LEAVES)
        .family(&dispatch::DISPATCH)
        .family_with_doubles(&animation::ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 2])])
        // Even a null object reaches the virtual node query.
        .expect_stops(|case| case.word(0) == 2)
        .setup(|e, case| {
            map_page(e, INVALID_LINK_INDEX);
            e.set_global::<u16>(INVALID_LINK_INDEX, 0xffff);
            map_page(e, NODE_VT);
            e.mem.set_u32(NODE_VT + 0xc, SELF_FN);
            e.mem.set_u32(LEAF_VT + 0xc, NULL_FN);
            e.register(SELF_FN, |_, a| a[0].into_ret());
            e.register(NULL_FN, |_, _| 0u32.into_ret());

            let leaf_hit = make_scene_node(e, LEAF_VT, &[]);
            let leaf_miss = make_scene_node(e, LEAF_VT, &[]);
            let root = match case.word(0) {
                0 => leaf_miss,
                1 => make_scene_node(e, NODE_VT, &[leaf_hit, leaf_miss]),
                _ => 0,
            };
            e.register_double(0x00a3_5910, move |_, a| {
                if a[1] == leaf_hit { 5u32 } else { 0xffffu32 }.into_ret()
            });
            e.register_double(0x00a3_5fc0, |e, a| {
                e.mem.set_u32(a[0] + 4, a[1]);
                Ret::default()
            });
            vec![patterned(e, 0x20), root]
        })
        .run()
        .assert_same();
}
