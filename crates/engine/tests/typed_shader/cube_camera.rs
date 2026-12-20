use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{cube_camera, SHADER};

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const NI_NEW: u32 = 0x00aa_13e0;

const CAMERA_CONSTRUCTOR: u32 = 0x00a7_12f0;

const CAMERA_DESTRUCTOR: u32 = 0x00a6_fae0;

const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;

const FRUSTUM_CONSTRUCTOR: u32 = 0x00a7_1b70;

const TAN: u32 = 0x00ec_a5d0;

const HALF_FIELD_OF_VIEW: u32 = 0x0103_b100;

const FAR_DISTANCE: u32 = 0x0101_8bfc;

const ACCUMULATOR_CONSTRUCTOR: u32 = 0x00b6_60d0;

const FACES: u32 = 0x118;

const POINTER_138: u32 = 0x138;

fn rig(e: &mut Engine) {
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    for quiet in [
        CAMERA_CONSTRUCTOR,
        CAMERA_DESTRUCTOR,
        VECTOR_CONSTRUCT,
        VECTOR_DESTRUCT,
        FRUSTUM_CONSTRUCTOR,
    ] {
        e.register(quiet, |_, _| Ret::default());
    }
    e.put_vtable(0x0090_9000, &[0, 0x0040_9004]);
    e.register(0x0040_9004, |_, _| Ret::default());
}

const POINTER_130: u32 = 0x130;

const ACCUMULATOR: u32 = 0x13c;

const LOOK_AT_WORLD_POINT_00A701B0: u32 = 0x00a7_01b0;

const AXIS_011A946C: u32 = 0x011a_946c;

const RENDERER_011F9508: u32 = 0x011f_9508;

const CULLER_CONSTRUCT_00A69400: u32 = 0x00a6_9400;

const CULLER_SET_FRUSTUM_00A694A0: u32 = 0x00a6_94a0;

const CULLER_DESTRUCT_00A693E0: u32 = 0x00a6_93e0;

const UPDATE_00A59C60: u32 = 0x00a5_9c60;

const ACCUMULATE_00B9D020: u32 = 0x00b9_d020;

const STOP_OFFSCREEN_00B6B260: u32 = 0x00b6_b260;

const BEGIN_TARGETS_00B6B8D0: u32 = 0x00b6_b8d0;

const END_TARGETS_00B6B790: u32 = 0x00b6_b790;

const FN_00B71360: u32 = 0x00b7_1360;

const ACCUMULATE_SCENE_00B6BEE0: u32 = 0x00b6_bee0;

const FN_00B6C0D0: u32 = 0x00b6_c0d0;

const CULLING_DESTRUCT_004A0F60: u32 = 0x004a_0f60;

const MODE_011F91B8: u32 = 0x011f_91b8;

const RENDER_STATE_00B97FA0: u32 = 0x00b9_7fa0;

const RENDER_STATE_00B97FF0: u32 = 0x00b9_7ff0;

const CULLER_SET_ACCUMULATOR_004A0FD0: u32 = 0x004a_0fd0;

const PARAM_CONSTRUCT_00B8A9E0: u32 = 0x00b8_a9e0;

const PARAM_INIT_CONSTANT_MAP_00B8AB10: u32 = 0x00b8_ab10;

const PARAM_SET_VERTEX_CONSTANT_00B8A760: u32 = 0x00b8_a760;

const PARAM_DESTRUCT_00B8A8E0: u32 = 0x00b8_a8e0;

const IMAGE_SPACE_RENDER_00B975F0: u32 = 0x00b9_75f0;

const SIN_00ECA0A0: u32 = 0x00ec_a0a0;

const COS_00EC9F70: u32 = 0x00ec_9f70;

const ANGLE_0101FF40: u32 = 0x0101_ff40;

const SLOTS: u32 = 0x0f30_0000;

fn object(e: &mut Engine, size: u32) -> u32 {
    let vtable = e.mem.alloc(0x1a0);
    for offset in (0..0x1a0u32).step_by(4) {
        e.mem.set_u32(vtable + offset, SLOTS + offset);
    }
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, vtable);
    object
}

fn n070_rig(e: &mut Engine) {
    for page in [
        0x011a_9000u32,
        0x011f_9000,
        0x011f_f000,
        0x0101_7000,
        0x0101_f000,
        0x0103_0000,
    ] {
        e.map(page, 0x1000);
    }
    for offset in (0..0x1a0u32).step_by(4) {
        e.register(SLOTS + offset, |_, _| Ret::default());
    }
    e.register(LOOK_AT_WORLD_POINT_00A701B0, |e, a| {
        for i in 0..3 {
            let p = e.mem.u32(a[1] + 4 * i);
            let u = e.mem.u32(a[2] + 4 * i);
            e.mem.set_u32(0x011a_9f00 + 4 * i, p);
            e.mem.set_u32(0x011a_9f10 + 4 * i, u);
        }
        Ret::default()
    });
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    for (i, v) in [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]
        .iter()
        .enumerate()
    {
        e.set_global(AXIS_011A946C + 4 * i as u32, *v);
    }
}

fn camera_rig(e: &mut Engine) -> (u32, u32, u32) {
    let renderer = object(e, 0x210);
    e.mem.set_u32(renderer + 0x200, 1);
    e.mem.set_u8(renderer + 0x208, 1);
    e.set_global(RENDERER_011F9508, renderer);
    let accumulator = object(e, 0x1a0);
    let this = object(e, 0x140);
    e.mem.set_u32(this + ACCUMULATOR, accumulator);
    for target in [
        CULLER_CONSTRUCT_00A69400,
        CULLER_SET_FRUSTUM_00A694A0,
        CULLER_DESTRUCT_00A693E0,
        UPDATE_00A59C60,
        ACCUMULATE_00B9D020,
    ] {
        e.register(target, |_, _| Ret::default());
    }
    (this, renderer, accumulator)
}

fn faces_rig(e: &mut Engine) -> (u32, u32) {
    let (this, _, accumulator) = camera_rig(e);
    let rendered = e.mem.alloc(0x64);
    for face in 0..6u32 {
        let texture = object(e, 8);
        e.mem.set_u32(rendered + 0x4c + 4 * face, texture);
    }
    let target = e.mem.alloc(0x34);
    e.mem.set_u32(target + 0x30, rendered);
    e.mem.set_u32(this + POINTER_130, target);
    e.mem.set_u32(this + POINTER_138, 0x1380);
    for target in [
        STOP_OFFSCREEN_00B6B260,
        BEGIN_TARGETS_00B6B8D0,
        END_TARGETS_00B6B790,
        ACCUMULATE_SCENE_00B6BEE0,
        FN_00B6C0D0,
        CULLING_DESTRUCT_004A0F60,
        CULLER_SET_ACCUMULATOR_004A0FD0,
        RENDER_STATE_00B97FA0,
        RENDER_STATE_00B97FF0,
        PARAM_CONSTRUCT_00B8A9E0,
        PARAM_INIT_CONSTANT_MAP_00B8AB10,
        PARAM_SET_VERTEX_CONSTANT_00B8A760,
        PARAM_DESTRUCT_00B8A8E0,
        IMAGE_SPACE_RENDER_00B975F0,
    ] {
        e.register(target, |_, _| Ret::default());
    }
    e.register(SIN_00ECA0A0, |_, a| {
        f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32)
            .sin()
            .into_ret()
    });
    e.register(COS_00EC9F70, |_, a| {
        f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32)
            .cos()
            .into_ret()
    });
    (this, accumulator)
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::culling::CULLING)
        .family_with_doubles(&engine_typed::draw::DRAW)
        .family_with_doubles(&engine_typed::geometry::GEOMETRY)
        .family_with_doubles(&engine_typed::lights::LIGHTS)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn construct() {
    Diff::new(entry!(0x00bd_8290, cube_camera::construct(Ptr, u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.map(0x0103_b000, 0x1000);
            e.map(0x0101_8000, 0x1000);
            e.set_global(HALF_FIELD_OF_VIEW, std::f64::consts::FRAC_PI_4);
            e.set_global(FAR_DISTANCE, 2048.0f32);
            e.register(TAN, |_, a| Ret {
                st0: f64::take(a, &mut 0).tan(),
                ..Ret::default()
            });
            e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(ACCUMULATOR_CONSTRUCTOR, |e, a| {
                e.mem.set_u32(a[0], 0x0090_9000);
                a[0].into_ret()
            });
            let this: Ptr = Ptr::new(e.mem.alloc(0x140));
            args![this, 0x7777u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00bd_74a0, cube_camera::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let this: Ptr = Ptr::new(e.mem.alloc(0x140));
            let base = this.addr();
            let face = e.mem.alloc(8);
            e.mem.set_u32(face, 0x0090_9000);
            e.mem.set_u32(face + 4, 1);
            e.mem.set_u32(base + FACES + 8, face);
            let other = e.mem.alloc(8);
            e.mem.set_u32(other, 0x0090_9000);
            e.mem.set_u32(other + 4, 2);
            e.mem.set_u32(base + POINTER_138, other);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn set_face() {
    for face in 0..=6u32 {
        Diff::new(entry!(0x00bd_7200, cube_camera::set_face(Ptr, u32)))
            .with(check)
            .setup(move |e, _| {
                n070_rig(e);
                let this = e.mem.alloc(0x140);
                for (i, v) in [10.17f32, 20.13, 30.29].iter().enumerate() {
                    e.mem.set_f32(this + 0x8c + 4 * i as u32, *v);
                }
                args![this, face].to_vec()
            })
            .run()
            .assert_same();
    }
}
#[test]
fn accumulate() {
    Diff::new(entry!(0x00bd_7620, cube_camera::accumulate(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            let (this, _renderer, _accumulator) = camera_rig(e);
            e.mem.set_f32(this + 0x68, 7.0);
            e.register(SLOTS + 0x18c, |e, a| {
                let v = e.mem.u32(a[2]);
                e.mem.set_u32(0x011a_9f20, v);
                Ret::default()
            });
            args![this, 0x5150u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_7620, cube_camera::accumulate(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            let (this, _renderer, _accumulator) = camera_rig(e);
            e.mem.set_f32(this + 0x68, 7.0);
            e.register(SLOTS + 0x18c, |e, a| {
                let v = e.mem.u32(a[2]);
                e.mem.set_u32(0x011a_9f20, v);
                Ret::default()
            });

            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn render_faces() {
    Diff::new(entry!(0x00bd_77c0, cube_camera::render_faces(Ptr)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            let (this, accumulator) = faces_rig(e);
            e.mem.set_u32(accumulator + 4, 1);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_77c0, cube_camera::render_faces(Ptr)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            let (this, _) = faces_rig(e);
            e.set_global(MODE_011F91B8, 7u32);
            let list = e.mem.alloc(0x114);
            e.mem.set_u16(list + 0x110, 0b11_1110);
            let target = e.mem.u32(this + POINTER_130);
            e.mem.set_u32(list + 0x10c, target);
            e.mem.set_u32(this + 0x134, list);
            e.register(FN_00B71360, |_, _| Ret::default());
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn render_selected() {
    Diff::new(entry!(0x00bd_7bb0, cube_camera::render_selected(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            let (this, accumulator) = faces_rig(e);
            let list = e.mem.alloc(0x114);
            e.mem.set_u16(list + 0x110, 1 << 3);
            e.mem.set_u32(this + 0x134, list);
            e.mem.set_u32(accumulator + 0x19c, 7);
            e.set_global(0x0101_7a3c, 0.5f32);
            e.mem.set_u32(accumulator + 4, 1);
            e.set_global(ANGLE_0101FF40, f64::from(std::f32::consts::PI));
            args![this, 3u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_7bb0, cube_camera::render_selected(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            let (this, accumulator) = faces_rig(e);
            e.mem.set_u32(accumulator + 4, 1);
            e.set_global(ANGLE_0101FF40, f64::from(std::f32::consts::PI));

            args![this, 5u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_7bb0, cube_camera::render_selected(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            let (this, accumulator) = faces_rig(e);
            e.mem.set_u32(accumulator + 4, 1);
            e.set_global(ANGLE_0101FF40, f64::from(std::f32::consts::PI));

            args![this, u32::MAX].to_vec()
        })
        .run()
        .assert_same();
}
