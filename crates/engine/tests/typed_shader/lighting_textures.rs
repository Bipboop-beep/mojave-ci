use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{lighting_textures, SHADER};

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const STAGE_DELETE_00E7ECD0: u32 = 0x00e7_ecd0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const REFERENCE_DELETE: u32 = 0x0e70_0000;

const REFERENCE_VTABLE: u32 = 0x0e71_0000;

fn rig(e: &mut Engine) {
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(VECTOR_CONSTRUCT, |e, a| {
        for index in 0..a[2] {
            e.mem.set_u32(a[0] + a[1] * index, 0);
        }
        Ret::default()
    });
    e.register(BS_SHADER_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(PASS_DELETE_00E80190, |_, _| Ret::default());
    e.register(STAGE_DELETE_00E7ECD0, |_, _| Ret::default());
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(REFERENCE_DELETE, |_, _| Ret::default());
    e.put_vtable(REFERENCE_VTABLE, &[0, REFERENCE_DELETE]);
}

fn object(e: &mut Engine, count: u32) -> u32 {
    let object = e.mem.alloc(0x70);
    e.mem.set_u32(object, REFERENCE_VTABLE);
    e.mem.set_u32(object + 4, count);
    object
}

const MEMORY_FREE: u32 = 0x00aa_4060;

const NI_ALLOCATE: u32 = 0x00aa_13e0;

const NI_SIZED_DELETE: u32 = 0x00aa_1460;

const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;

const MEMCPY: u32 = 0x00ec_44d0;

const RENDERER_011F4748: u32 = 0x011f_4748;

const HAS_FLAG_004A2020: u32 = 0x004a_2020;

const GET_PROPERTY: u32 = 0x00a5_9d30;

const POINTER_ASSIGN_0066B0D0: u32 = 0x0066_b0d0;

const OBJECT_COUNT_011F4400: u32 = 0x011f_4400;

const RENDER_PASS_CONSTRUCT: u32 = 0x00ba_8ec0;

const LIGHTING_PROPERTY_CONSTRUCT_00B71720: u32 = 0x00b7_1720;

const DEFAULT_FLAG_011FA00C: u32 = 0x011f_a00c;

const INITIAL_E8_0102918C: u32 = 0x0102_918c;

const RENDER_PASS_DESTRUCT: u32 = 0x00ba_8cd0;

const LIGHTING_PROPERTY_DESTRUCT_00B71410: u32 = 0x00b7_1410;

const COPY_TO_00B702B0: u32 = 0x00b7_02b0;

const CREATE_TANGENT_SPACE_SIMPLE: u32 = 0x00b5_4b60;

const EMPTY_TEXTURE_011F9528: u32 = 0x011f_9528;

const WARN_005B5E40: u32 = 0x005b_5e40;

const SKIN_PROPERTY_CONSTRUCT_00BB4540: u32 = 0x00bb_4540;

const PROPERTY_CONSTRUCT_004391C0: u32 = 0x0043_91c0;

const LIST_HAS_0045BAD0: u32 = 0x0045_bad0;

const SWITCH_011F94A6: u32 = 0x011f_94a6;

const SWITCH_011F9422: u32 = 0x011f_9422;

const DEFAULT_TEXTURE_011F9510: u32 = 0x011f_9510;

const BASE_LOAD_BINARY_00B70260: u32 = 0x00b7_0260;

const STREAM_STEP_00A645B0: u32 = 0x00a6_45b0;

const SHADER_PROPERTY_POST_LINK_OBJECT: u32 = 0x00ba_8be0;

const TEXTURE_SET_CONSTRUCT: u32 = 0x0051_d0d0;

const LOWER_LIMIT_01012060: u32 = 0x0101_2060;

const REPLACE_DATA: u32 = 0x00a6_6bb0;

const GET_EXTRA_DATA: u32 = 0x00a5_bdd0;

const ADDITIONAL_DATA_CONSTRUCT: u32 = 0x0053_7bf0;

const SET_DATA_BLOCK_COUNT: u32 = 0x00a7_2ca0;

const SET_DATA_STREAM_COUNT: u32 = 0x00a7_30e0;

const SET_DATA_BLOCK: u32 = 0x00a7_2bb0;

const SET_DATA_STREAM: u32 = 0x00a7_26a0;

const REMOVE_EXTRA_DATA: u32 = 0x00a5_be90;

const EXTRA_DATA_NAME_011F94BC: u32 = 0x011f_94bc;

const STUB: AbiFn = |_, _| Ret::default();

const VTABLE: u32 = 0x0e80_0000;

const SLOTS: u32 = 0x0e81_0000;

fn engine(e: &mut Engine) {
    rig(e);
    e.map(0x011f_4000, 0x7000);
    e.map(0x0101_2000, 0x1000);
    e.map(0x0102_9000, 0x1000);
    e.register(MEMORY_FREE, STUB);
    e.register(VECTOR_DESTRUCT, STUB);
    e.register(NI_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(NI_SIZED_DELETE, STUB);
    let slots: Vec<u32> = (0..0x48).map(|slot| SLOTS + slot * 4).collect();
    e.put_vtable(VTABLE, &slots);
    for slot in &slots {
        e.register(*slot, STUB);
    }
}

fn property(e: &mut Engine, count: u32) -> u32 {
    let this = e.mem.alloc(0x110);
    e.mem.set_u32(this, VTABLE);
    e.mem.set_u16(this + 0xa8, count as u16);
    for kind in 0..6 {
        let block = e.mem.alloc(4 + count * 4);
        e.mem.set_u32(block, count);
        e.mem.set_u32(this + 0xac + kind * 4, block + 4);
    }
    let bytes = e.mem.alloc(16);
    e.mem.set_u32(this + 0xcc, bytes);
    let bytes = e.mem.alloc(16);
    e.mem.set_u32(this + 0xc4, bytes);
    this
}

fn texture(e: &mut Engine, this: u32, kind: u32, index: u32, count: u32) -> u32 {
    let texture = object(e, count);
    let array = e.mem.u32(this + 0xac + kind * 4);
    e.mem.set_u32(array + index * 4, texture);
    texture
}

fn geometry(e: &mut Engine) -> (u32, u32) {
    let geometry = e.mem.alloc(0xc0);
    e.mem.set_u32(geometry, VTABLE);
    let data = e.mem.alloc(0x40);
    e.mem.set_u32(geometry + 0xb8, data);
    let properties = e.mem.alloc(0x20);
    e.mem.set_u32(geometry + 0x9c, properties);
    e.mem.set_u32(geometry + 8, 0x5150);
    (geometry, data)
}

const SHADER_LEVEL_011F91C0: u32 = 0x011f_91c0;

const SET_FLAG_00441130: u32 = 0x0044_1130;

const SET_VALUE_00B66700: u32 = 0x00b6_6700;

const FTOL: u32 = 0x00ec_62c0;

const SLOT_IS_TRI_BASED_GEOM: u32 = 0x1c;

const SLOT_IS_NODE: u32 = 0x0c;

const BYTE_SWITCH_011F9427: u32 = 0x011f_9427;

const SWITCH_011F95E4: u32 = 0x011f_95e4;

const SHADER_FLAGS_011F91D8: u32 = 0x011f_91d8;

const PASS_FLAGS_010A91D8: u32 = 0x010a_91d8;

const PASS_FLAGS_010A91D4: u32 = 0x010a_91d4;

const GET_ACCUMULATOR_00B4F5C0: u32 = 0x00b4_f5c0;

const CHECK_CREATE_WATER_FOG_PASSES_00BA97B0: u32 = 0x00ba_97b0;

const RENDER_PASS_ARRAY_ADD: u32 = 0x00ba_9ee0;

const BASE_SAVE_BINARY_00BB7160: u32 = 0x00bb_7160;

const LIGHTING_GET_VIEWER_STRINGS: u32 = 0x00b7_1450;

const CLASS_RTTI_011FA010: u32 = 0x011f_a010;

const GET_TEXTURE_NAME: u32 = 0x00c4_bb40;

const VIEWER_STRING_OBJECT: u32 = 0x00a7_d5a0;

const VIEWER_STRING_SHORT: u32 = 0x00a7_d490;

const STRINGS_ADD_0096A610: u32 = 0x0096_a610;

const LABEL_BASE_DIFF: u32 = 0x010a_e428;

const LABEL_BASE_NORMAL: u32 = 0x010a_e41c;

const LABEL_MULTI_NORMAL: u32 = 0x010a_e400;

const LABEL_ENVMAP: u32 = 0x010a_e360;

const LABEL_CLAMP: u32 = 0x010a_e344;

const LABEL_REFRACTION_POWER: u32 = 0x010a_e330;

const LABEL_REFRACTION_PERIOD: u32 = 0x010a_e31c;

const LABEL_SPECULAR_LOD: u32 = 0x010a_e30c;

const LABEL_ENVMAP_LOD: u32 = 0x010a_e300;

const LABEL_TEX_EFFECT_DATA: u32 = 0x010a_e2f0;

const TEX_EFFECT_LINES: [(u32, u32); 9] = [
    (0xc, 0x010a_e2e0),
    (0x10, 0x010a_e2d0),
    (0x14, 0x010a_e2e0),
    (0x18, 0x010a_e2c0),
    (0x1c, 0x010a_e2b0),
    (0x20, 0x010a_e2a0),
    (0x24, 0x010a_e2b0),
    (0x28, 0x010a_e290),
    (0x54, 0x010a_e280),
];

const VIEWER_STRING: u32 = 0x00a7_d330;

const VIEWER_STRING_FLAG: u32 = 0x00a7_d370;

const VIEWER_STRING_INT: u32 = 0x00a7_d4d0;

const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;

const VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;

const STRINGS_SET_SIZE: u32 = 0x0096_ad30;

const STRINGS_SET_AT: u32 = 0x0096_ae90;

fn n012_rig(e: &mut Engine) {
    e.map(0x011f_4000, 0x1000);
    e.map(0x011f_9000, 0x2000);
    e.map(0x010a_9000, 0x1000);
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(0x0f00_0004, |_, _| Ret::default());
    e.put_vtable(0x0f00_2000, &[0, 0x0f00_0004]);
}

fn counted(e: &mut Engine, count: u32) -> u32 {
    let object = e.mem.alloc(0x10);
    e.mem.set_u32(object, 0x0f00_2000);
    e.mem.set_u32(object + 4, count);
    object
}

fn strings(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0x10);
    let base = e.mem.alloc(4 * 64);
    e.mem.set_u32(this + 4, base);
    e.mem.set_u16(this + 8, 64);
    e.mem.set_u16(this + 0xe, 2);
    e.register(STRINGS_SET_SIZE, |_, _| Ret::default());
    let store = |e: &mut Engine, a: &[u32], index: u32| {
        let base = e.mem.u32(a[0] + 4);
        let v = e.mem.u32(a[a.len() - 1]);
        e.mem.set_u32(base + 4 * index, v);
        if index >= u32::from(e.mem.u16(a[0] + 0xa)) {
            e.mem.set_u16(a[0] + 0xa, index as u16 + 1);
        }
    };
    e.register_double(STRINGS_SET_AT, move |e, a| {
        store(e, a, a[1]);
        Ret::default()
    });
    e.register_double(STRINGS_ADD_0096A610, move |e, a| {
        let index = u32::from(e.mem.u16(a[0] + 0xa));
        store(e, a, index);
        Ret::default()
    });
    this
}

fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::ai::AI)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&engine_typed::geometry::GEOMETRY)
        .family_with_doubles(&engine_typed::multibound::MULTIBOUND)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::process::PROCESS)
        .family_with_doubles(&engine_typed::render::RENDER)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .family_with_doubles(&engine_typed::scene_node::SCENE_NODE)
}

#[test]
fn destroy_effect_data() {
    Diff::new(entry!(
        0x00b6_69f0,
        lighting_textures::destroy_effect_data(Ptr)
    ))
    .with(check)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        n012_rig(e);
        let this = e.mem.alloc(0x74);
        for (i, off) in [(0, 8), (1, 0x6c)] {
            if c.word(i) != 0 {
                let held = counted(e, i as u32 + 1);
                e.mem.set_u32(this + off, held);
            }
        }
        e.mem.set_u32(OBJECT_COUNT_011F4400, 5);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn destroy_arrays() {
    Diff::new(entry!(0x00b6_6850, lighting_textures::destroy_arrays(Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = e.mem.alloc(0x14);
            e.mem.set_u8(this + 8, 1);
            e.mem.set_u32(this + 0xc, 0x100);
            e.mem.set_u32(this + 0x10, 0x200);
            e.mem.set_u32(OBJECT_COUNT_011F4400, 3);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_6850, lighting_textures::destroy_arrays(Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = e.mem.alloc(0x14);
            e.mem.set_u32(this + 0x10, 0x200);
            e.mem.set_u32(OBJECT_COUNT_011F4400, 3);
            e.mem.set_u8(this + 8, 0);
            e.mem.set_u32(this + 0xc, 0x100);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn load_texture_set() {
    Diff::new(entry!(
        0x00b6_6ad0,
        lighting_textures::load_texture_set(Ptr, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = property(e, 2);
        let _old = texture(e, this, 3, 0, 1);
        let set = e.mem.alloc(8);
        e.mem.set_u32(set, VTABLE);
        e.mem.set_u32(this + 0xa4, set);
        e.register(SLOTS + 0x90, |e, a| {
            if a[1] == 0 {
                e.mem.set_u32(a[2], 0x5555);
            }
            Ret::default()
        });
        args![this, 0x77u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn release_textures() {
    Diff::new(entry!(
        0x00b6_6db0,
        lighting_textures::release_textures(Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = property(e, 2);
        e.register(SLOTS + 0xe8, |_, _| 2u32.into_ret());
        e.register(SLOTS + 0xf4, |_, a| {
            if a[1] == 1 && a[2] == 1 {
                0u32.into_ret()
            } else {
                (0x100 + a[1] * 0x10 + a[2]).into_ret()
            }
        });
        let renderer = e.mem.alloc(4);
        e.mem.set_u32(renderer, VTABLE);
        e.mem.set_u32(RENDERER_011F4748, renderer);
        args![this].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn depth_pass() {
    Diff::new(entry!(0x00b6_6e20, lighting_textures::depth_pass(Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(RENDER_PASS_CONSTRUCT, |_, a| a[0].into_ret());
            let this = property(e, 2);
            let _pass = e.mem.u32(this + 0x100);
            args![this, 0x44u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy_pointer() {
    Diff::new(entry!(0x00b6_6f20, lighting_textures::destroy_pointer(Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let held = object(e, 1);
            let slot = e.mem.alloc(4);
            e.mem.set_u32(slot, held);
            args![slot].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_6f20, lighting_textures::destroy_pointer(Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let _held = object(e, 1);
            let slot = e.mem.alloc(4);
            e.mem.set_u32(slot, 0);
            args![slot].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn construct() {
    Diff::new(entry!(0x00b6_6f50, lighting_textures::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(LIGHTING_PROPERTY_CONSTRUCT_00B71720, STUB);
            e.mem.set_u8(DEFAULT_FLAG_011FA00C, 1);
            e.mem.set_u32(INITIAL_E8_0102918C, 0.5f32.to_bits());
            let this = e.mem.alloc(0x110);
            e.mem.write(this, &[0xcc; 0x110]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn set_texture() {
    Diff::new(entry!(
        0x00b6_7200,
        lighting_textures::set_texture(Ptr, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = property(e, 2);
        e.mem.set_u32(this + 0xd8, 7);
        e.mem.set_u16(this + 0xc8, 5);
        let held = object(e, 0);
        args![this, 2u32, 1u32, held].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn set_diffuse() {
    Diff::new(entry!(
        0x00b6_7290,
        lighting_textures::set_diffuse(Ptr, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = property(e, 2);
        e.mem.set_u32(this + 0xd8, 7);
        e.mem.set_u16(this + 0xc8, 5);
        let held = object(e, 0);
        let _array = e.mem.u32(this + 0xac + 8);
        args![this, 1u32, held].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn set_normal() {
    Diff::new(entry!(
        0x00b6_72e0,
        lighting_textures::set_normal(Ptr, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = property(e, 2);
        e.mem.set_u32(this + 0xd8, 7);
        e.mem.set_u16(this + 0xc8, 5);
        let held = object(e, 0);
        let _array = e.mem.u32(this + 0xac + 8);
        args![this, 0u32, held].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00b6_7380, lighting_textures::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(RENDER_PASS_DESTRUCT, STUB);
            e.register(LIGHTING_PROPERTY_DESTRUCT_00B71410, STUB);
            let this = property(e, 2);
            let _held = texture(e, this, 4, 1, 1);
            let tangents = object(e, 1);
            e.mem.set_u32(this + 0xd0, tangents);
            let set = object(e, 2);
            e.mem.set_u32(this + 0xa4, set);
            e.mem.set_u32(this + 0x100, 0x7000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn clone_property() {
    Diff::new(entry!(0x00b6_7610, lighting_textures::clone_property(Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(LIGHTING_PROPERTY_CONSTRUCT_00B71720, STUB);
            e.register(COPY_TO_00B702B0, STUB);
            let this = property(e, 2);
            args![this, 0x99u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn copy_members() {
    Diff::new(entry!(
        0x00b6_76a0,
        lighting_textures::copy_members(Ptr, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let source = property(e, 2);
        let dest = property(e, 1);
        let _held = texture(e, source, 5, 1, 1);
        let bytes = e.mem.u32(source + 0xcc);
        e.mem.set_u8(bytes + 1, 9);
        let tangents = object(e, 1);
        e.mem.set_u32(source + 0xd0, tangents);
        e.mem.set_u32(source + 0xd8, 4);
        e.mem.set_f32(source + 0xec, 2.5);
        e.mem.set_u32(source + 0x8c, 0x1234);
        args![source, dest].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_76a0,
        lighting_textures::copy_members(Ptr, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let source = property(e, 2);
        let dest = property(e, 1);
        let _held = texture(e, source, 5, 1, 1);
        let bytes = e.mem.u32(source + 0xcc);
        e.mem.set_u8(bytes + 1, 9);
        let tangents = object(e, 1);
        e.mem.set_u32(source + 0xd0, tangents);
        e.mem.set_u32(source + 0xd8, 4);
        e.mem.set_f32(source + 0xec, 2.5);
        e.mem.set_u32(source + 0x8c, 0x1234);
        let _array = e.mem.u32(dest + 0xac + 20);
        args![source, dest].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn setup_geometry() {
    Diff::new(entry!(0x00b6_7a40, lighting_textures::setup_geometry(Ptr, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(CREATE_TANGENT_SPACE_SIMPLE, |_, _| 0x7777u32.into_ret());
            e.register(POINTER_ASSIGN_0066B0D0, STUB);
            e.register(WARN_005B5E40, STUB);
            e.register(GET_PROPERTY, |_, _| 0u32.into_ret());
            let this = property(e, 2);
            let (geometry, data) = geometry(e);
            e.mem.set_u32(data + 0x28, 1);
            e.mem.set_u32(this + 0x38, 9);
            args![this, geometry].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_7a40, lighting_textures::setup_geometry(Ptr, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(CREATE_TANGENT_SPACE_SIMPLE, |_, _| 0x7777u32.into_ret());
            e.register(POINTER_ASSIGN_0066B0D0, STUB);
            e.register(WARN_005B5E40, STUB);
            e.register(GET_PROPERTY, |_, _| 0u32.into_ret());
            let this = property(e, 2);
            let (geometry, data) = geometry(e);
            e.mem.set_u32(this + 0x38, 9);
            e.mem.set_u32(data + 0x28, 0);
            e.mem.set_u32(this + 0x20, 0x0010_0800);
            e.mem.set_u32(EMPTY_TEXTURE_011F9528, 0);
            args![this, geometry].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_7a40, lighting_textures::setup_geometry(Ptr, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(CREATE_TANGENT_SPACE_SIMPLE, |_, _| 0x7777u32.into_ret());
            e.register(POINTER_ASSIGN_0066B0D0, STUB);
            e.register(WARN_005B5E40, STUB);
            e.register(GET_PROPERTY, |_, _| 0u32.into_ret());
            let this = property(e, 2);
            let (geometry, data) = geometry(e);
            e.mem.set_u32(this + 0x38, 9);
            e.mem.set_u32(data + 0x28, 0);
            e.mem.set_u32(EMPTY_TEXTURE_011F9528, 0);
            e.mem.set_u32(this + 0x24, 0);
            e.mem.set_u32(this + 0x20, 0);
            texture(e, this, 3, 0, 1);
            args![this, geometry].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn grow() {
    Diff::new(entry!(0x00b6_8450, lighting_textures::grow(Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = property(e, 2);
            let _held = texture(e, this, 0, 1, 1);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_8450, lighting_textures::grow(Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = property(e, 2);
            let _held = texture(e, this, 0, 1, 1);
            let _array = e.mem.u32(this + 0xac);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn load_set_at() {
    Diff::new(entry!(
        0x00b6_8660,
        lighting_textures::load_set_at(Ptr, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = property(e, 10);
        for index in 0..3 {
            texture(e, this, 0, index, 1);
        }
        let normal = texture(e, this, 1, 4, 1);
        let data = e.mem.alloc(0x20);
        e.mem.set_u32(data + 0x18, 6);
        e.mem.set_u32(normal + 0x24, data);
        args![this, 4u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_8660,
        lighting_textures::load_set_at(Ptr, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = property(e, 10);
        for index in 0..3 {
            texture(e, this, 0, index, 1);
        }
        let normal = texture(e, this, 1, 4, 1);
        let data = e.mem.alloc(0x20);
        e.mem.set_u32(data + 0x18, 6);
        e.mem.set_u32(normal + 0x24, data);
        let _array = e.mem.u32(this + 0xb0);
        let set = e.mem.alloc(4);
        e.mem.set_u32(set, VTABLE);
        e.register(SLOTS + 0x90, |e, a| {
            if a[1] == 1 {
                let texture = e.mem.alloc(0x28);
                let data = e.mem.alloc(0x20);
                e.mem.set_u32(data + 0x18, 5);
                e.mem.set_u32(texture + 0x24, data);
                e.mem.set_u32(a[2], texture);
            }
            Ret::default()
        });
        args![this, 4u32, set].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn choose_pass() {
    Diff::new(entry!(0x00b6_8880, lighting_textures::choose_pass(Ptr, u32, u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(SKIN_PROPERTY_CONSTRUCT_00BB4540, |_, a| a[0].into_ret());
            e.register(LIST_HAS_0045BAD0, |_, _| 0u32.into_ret());
            e.register(HAS_FLAG_004A2020, |_, a| u32::from(a[1] == 0x1a).into_ret());
            e.register(GET_PROPERTY, |_, _| 0u32.into_ret());
            let this = property(e, 2);
            let (geometry, _) = geometry(e);
            args![this, 0u32, 0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_8880, lighting_textures::choose_pass(Ptr, u32, u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(SKIN_PROPERTY_CONSTRUCT_00BB4540, |_, a| a[0].into_ret());
            e.register(LIST_HAS_0045BAD0, |_, _| 0u32.into_ret());
            e.register(HAS_FLAG_004A2020, |_, a| u32::from(a[1] == 0x1a).into_ret());
            e.register(GET_PROPERTY, |_, _| 0u32.into_ret());
            let this = property(e, 2);
            let (geometry, _) = geometry(e);
            e.mem.set_u32(this + 0x24, 2);
            args![this, geometry, 0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_8880, lighting_textures::choose_pass(Ptr, u32, u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(SKIN_PROPERTY_CONSTRUCT_00BB4540, |_, a| a[0].into_ret());
            e.register(LIST_HAS_0045BAD0, |_, _| 0u32.into_ret());
            e.register(HAS_FLAG_004A2020, |_, a| u32::from(a[1] == 0x1a).into_ret());
            e.register(GET_PROPERTY, |_, _| 0u32.into_ret());
            let this = property(e, 2);
            let (geometry, _) = geometry(e);
            e.mem.set_u32(this + 0x24, 0);
            e.mem.set_u32(this + 0x20, 0x800);
            args![this, geometry, 0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_8880, lighting_textures::choose_pass(Ptr, u32, u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(SKIN_PROPERTY_CONSTRUCT_00BB4540, |_, a| a[0].into_ret());
            e.register(LIST_HAS_0045BAD0, |_, _| 0u32.into_ret());
            e.register(HAS_FLAG_004A2020, |_, a| u32::from(a[1] == 0x1a).into_ret());
            e.register(GET_PROPERTY, |_, _| 0u32.into_ret());
            let this = property(e, 2);
            let (geometry, _) = geometry(e);
            e.mem.set_u32(this + 0x24, 0);
            e.mem.set_u32(this + 0x20, 0);
            e.mem.set_u8(SWITCH_011F9422, 1);
            args![this, geometry, 0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_8880, lighting_textures::choose_pass(Ptr, u32, u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(SKIN_PROPERTY_CONSTRUCT_00BB4540, |_, a| a[0].into_ret());
            e.register(LIST_HAS_0045BAD0, |_, _| 0u32.into_ret());
            e.register(HAS_FLAG_004A2020, |_, a| u32::from(a[1] == 0x1a).into_ret());
            e.register(GET_PROPERTY, |_, _| 0u32.into_ret());
            let this = property(e, 2);
            let (geometry, _) = geometry(e);
            e.mem.set_u32(this + 0x24, 0);
            e.mem.set_u32(this + 0x20, 0);
            e.mem.set_u8(SWITCH_011F9422, 0);
            e.mem.set_u8(SWITCH_011F94A6, 1);
            let controller = e.mem.alloc(0x34);
            e.mem.set_u32(geometry + 0xc, controller);
            args![this, geometry, 0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_8880, lighting_textures::choose_pass(Ptr, u32, u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(HAS_FLAG_004A2020, |_, a| u32::from(a[1] == 0x13).into_ret());
            e.register(GET_PROPERTY, |_, _| 0u32.into_ret());
            e.register(PROPERTY_CONSTRUCT_004391C0, |e, a| {
                e.mem.set_u16(a[0] + 0x18, 0xffff);
                a[0].into_ret()
            });
            let this = property(e, 2);
            let (geometry, _) = geometry(e);
            args![this, geometry, 0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn update_flags() {
    Diff::new(entry!(0x00b6_8b10, lighting_textures::update_flags(Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = property(e, 2);
            let normal = texture(e, this, 1, 1, 1);
            let data = e.mem.alloc(0x20);
            e.mem.set_u32(data + 0x18, 1);
            e.mem.set_u32(normal + 0x24, data);
            e.mem.set_u32(this + 0x20, 0x101);
            e.mem.set_u32(this + 0x38, 5);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_8b10, lighting_textures::update_flags(Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = property(e, 2);
            let normal = texture(e, this, 1, 1, 1);
            let data = e.mem.alloc(0x20);
            e.mem.set_u32(data + 0x18, 1);
            e.mem.set_u32(normal + 0x24, data);
            e.mem.set_u32(this + 0x38, 5);
            e.mem.set_u32(this + 0x20, 0x80);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_8b10, lighting_textures::update_flags(Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = property(e, 2);
            let normal = texture(e, this, 1, 1, 1);
            let data = e.mem.alloc(0x20);
            e.mem.set_u32(data + 0x18, 1);
            e.mem.set_u32(normal + 0x24, data);
            e.mem.set_u32(this + 0x38, 5);
            e.mem.set_u32(this + 0x20, 0x0002_0100);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn load_normal() {
    Diff::new(entry!(0x00b6_8d30, lighting_textures::load_normal(Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = property(e, 2);
            e.mem.set_u32(DEFAULT_TEXTURE_011F9510, 0x3333);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_8d30, lighting_textures::load_normal(Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = property(e, 2);
            e.mem.set_u32(DEFAULT_TEXTURE_011F9510, 0x3333);
            texture(e, this, 1, 0, 1);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn create() {
    Diff::new(entry!(0x00b6_8d50, lighting_textures::create() -> u32))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(LIGHTING_PROPERTY_CONSTRUCT_00B71720, STUB);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_8d50, lighting_textures::create() -> u32))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(LIGHTING_PROPERTY_CONSTRUCT_00B71720, STUB);
            e.register(NI_ALLOCATE, |_, _| 0u32.into_ret());
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn load() {
    Diff::new(entry!(0x00b6_8dc0, lighting_textures::load(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(BASE_LOAD_BINARY_00B70260, STUB);
            e.register(STREAM_STEP_00A645B0, STUB);
            e.register(0x0e90_0000, |e, a| {
                let size = a[2];
                assert_eq!(e.mem.u32(a[3]), size);
                for byte in 0..size {
                    e.mem.set_u8(a[1] + byte, 0x11 * (byte as u8 + 1));
                }
                size.into_ret()
            });
            let this = property(e, 2);
            let stream = e.mem.alloc(0x250);
            let reader = e.mem.alloc(0xc);
            e.mem.set_u32(reader + 8, 0x0e90_0000);
            e.mem.set_u32(stream + 0x24c, reader);
            e.mem.set_u32(stream + 4, 0x16);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_8dc0, lighting_textures::load(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(BASE_LOAD_BINARY_00B70260, STUB);
            e.register(STREAM_STEP_00A645B0, STUB);
            e.register(0x0e90_0000, |e, a| {
                let size = a[2];
                assert_eq!(e.mem.u32(a[3]), size);
                for byte in 0..size {
                    e.mem.set_u8(a[1] + byte, 0x11 * (byte as u8 + 1));
                }
                size.into_ret()
            });
            let this = property(e, 2);
            let stream = e.mem.alloc(0x250);
            let reader = e.mem.alloc(0xc);
            e.mem.set_u32(reader + 8, 0x0e90_0000);
            e.mem.set_u32(stream + 0x24c, reader);
            e.mem.set_u32(stream + 4, 0x17);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn post_link() {
    const STRENGTHS: &[u32] = &[
        (-0.5f32).to_bits(),
        (-0.0f32).to_bits(),
        0.25f32.to_bits(),
        1.5f32.to_bits(),
        f32::NAN.to_bits(),
    ];
    Diff::new(entry!(0x00b6_8fe0, lighting_textures::post_link(Ptr, u32)))
        .with(check)
        .inputs(&[Input::Of(&[0, 0x0100_0000]), Input::Of(STRENGTHS)])
        .setup(|e, c| {
            engine(e);
            e.register(SHADER_PROPERTY_POST_LINK_OBJECT, STUB);
            e.register(TEXTURE_SET_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0], VTABLE);
                a[0].into_ret()
            });
            e.register(POINTER_ASSIGN_0066B0D0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            e.mem.set_f64(LOWER_LIMIT_01012060, 0.0);
            let this = property(e, 2);
            e.mem.set_u32(this + 0xe0, c.word(1));
            e.mem.set_u32(this + 0x20, c.word(0));
            args![this, 0x4000u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn create_renderer_property() {
    Diff::new(entry!(0x00b6_9be0, lighting_textures::create_renderer_property(Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            engine(e);
            for callee in [
                MEMCPY,
                REPLACE_DATA,
                SET_DATA_BLOCK_COUNT,
                SET_DATA_STREAM_COUNT,
                SET_DATA_BLOCK,
                SET_DATA_STREAM,
                REMOVE_EXTRA_DATA,
            ] {
                e.register(callee, STUB);
            }
            e.register(ADDITIONAL_DATA_CONSTRUCT, |_, a| a[0].into_ret());
            let entry = e.mem.alloc(0x14);
            e.mem.set_u32(entry + 0xc, 0x6000);
            e.register_double(GET_EXTRA_DATA, move |_, _| entry.into_ret());
            e.mem.set_u32(EXTRA_DATA_NAME_011F94BC, 0x77);
            let this = property(e, 2);
            let (geometry, data) = geometry(e);
            e.mem.set_u16(data + 8, 4);
            e.mem.set_u16(data + 0xc, 1);
            e.mem.set_u32(data + 0x24, 0x100);
            let tangents = e.mem.alloc(0x14);
            e.mem.set_u32(tangents + 0xc, 0x200);
            e.mem.set_u32(tangents + 0x10, 0x300);
            e.mem.set_u32(this + 0xd0, tangents);
            e.mem.set_u32(geometry + 0x18, 0x9000);
            args![this, geometry].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_9be0, lighting_textures::create_renderer_property(Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            engine(e);
            for callee in [
                MEMCPY,
                REPLACE_DATA,
                SET_DATA_BLOCK_COUNT,
                SET_DATA_STREAM_COUNT,
                SET_DATA_BLOCK,
                SET_DATA_STREAM,
                REMOVE_EXTRA_DATA,
            ] {
                e.register(callee, STUB);
            }
            e.register(ADDITIONAL_DATA_CONSTRUCT, |_, a| a[0].into_ret());
            let entry = e.mem.alloc(0x14);
            e.mem.set_u32(entry + 0xc, 0x6000);
            e.register_double(GET_EXTRA_DATA, move |_, _| entry.into_ret());
            e.mem.set_u32(EXTRA_DATA_NAME_011F94BC, 0x77);
            let this = property(e, 2);
            let (geometry, data) = geometry(e);
            e.mem.set_u16(data + 8, 4);
            e.mem.set_u16(data + 0xc, 1);
            e.mem.set_u32(data + 0x24, 0x100);
            let tangents = e.mem.alloc(0x14);
            e.mem.set_u32(tangents + 0xc, 0x200);
            e.mem.set_u32(tangents + 0x10, 0x300);
            e.mem.set_u32(geometry + 0x18, 0);
            e.mem.set_u32(this + 0xd0, 0);
            args![this, geometry].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn set_glow() {
    Diff::new(entry!(
        0x00b6_7330,
        lighting_textures::set_glow(Ptr, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        n012_rig(e);
        let this = e.mem.alloc(0x104);
        e.call(0x00b6_71d0, &args![this, 3u32]);
        let first = e.mem.alloc(0x24);
        let third = e.mem.alloc(0x24);
        e.mem.set_u32(first, 0x77);
        e.mem.set_u32(this + 0xac, first);
        e.mem.set_u32(this + 0xb4, third);
        let old = counted(e, 1);
        let new = counted(e, 0);
        e.mem.set_u32(third + 8, old);
        args![this, 2u32, new].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn set_effect_data() {
    Diff::new(entry!(
        0x00b6_75c0,
        lighting_textures::set_effect_data(Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        n012_rig(e);
        let this = e.mem.alloc(0x104);
        let data = counted(e, 0);
        e.mem.set_u32(this + 0x38, 9);
        args![this, data].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn pass_count() {
    Diff::new(entry!(0x00b6_83e0, lighting_textures::pass_count(Ptr, u32) -> u16))
        .with(check)
        .setup(|e, _| {
            n012_rig(e);
            e.mem.set_u32(PASS_FLAGS_010A91D8, 0xd8);
            e.mem.set_u32(PASS_FLAGS_010A91D4, 0xd4);
            e.register(GET_ACCUMULATOR_00B4F5C0, |_, _| 0xacc0u32.into_ret());
            let mut slots = [0u32; 0x29];
            slots[0xa0 / 4] = 0x0f00_00a0;
            e.put_vtable(0x0f00_3000, &slots);
            e.register(0x0f00_00a0, |e, a| {
                e.mem.set_u32(a[3], 0x1234_5678);
                0xffffu32.into_ret()
            });
            let this = e.mem.alloc(0x104);
            e.mem.set_u32(this, 0x0f00_3000);
            args![this, 0x55u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_83e0, lighting_textures::pass_count(Ptr, u32) -> u16))
        .with(check)
        .setup(|e, _| {
            n012_rig(e);
            e.mem.set_u32(PASS_FLAGS_010A91D8, 0xd8);
            e.mem.set_u32(PASS_FLAGS_010A91D4, 0xd4);
            e.register(GET_ACCUMULATOR_00B4F5C0, |_, _| 0xacc0u32.into_ret());
            let mut slots = [0u32; 0x29];
            slots[0xa0 / 4] = 0x0f00_00a0;
            e.put_vtable(0x0f00_3000, &slots);
            e.register(0x0f00_00a0, |e, a| {
                e.mem.set_u32(a[3], 0x1234_5678);
                0xffffu32.into_ret()
            });
            let this = e.mem.alloc(0x104);
            e.mem.set_u32(this, 0x0f00_3000);
            e.mem.set_u32(SWITCH_011F95E4, 1);
            e.mem.set_u8(SHADER_FLAGS_011F91D8, 0x20);
            e.mem.set_u32(SHADER_LEVEL_011F91C0, 2);
            args![this, 0x55u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_83e0, lighting_textures::pass_count(Ptr, u32) -> u16))
        .with(check)
        .setup(|e, _| {
            n012_rig(e);
            e.mem.set_u32(PASS_FLAGS_010A91D8, 0xd8);
            e.mem.set_u32(PASS_FLAGS_010A91D4, 0xd4);
            e.register(GET_ACCUMULATOR_00B4F5C0, |_, _| 0xacc0u32.into_ret());
            let mut slots = [0u32; 0x29];
            slots[0xa0 / 4] = 0x0f00_00a0;
            e.put_vtable(0x0f00_3000, &slots);
            e.register(0x0f00_00a0, |e, a| {
                e.mem.set_u32(a[3], 0x1234_5678);
                0xffffu32.into_ret()
            });
            let this = e.mem.alloc(0x104);
            e.mem.set_u32(this, 0x0f00_3000);
            e.mem.set_u32(SWITCH_011F95E4, 1);
            e.mem.set_u8(SHADER_FLAGS_011F91D8, 0x20);
            e.mem.set_u32(SHADER_LEVEL_011F91C0, 2);
            e.mem.set_u8(BYTE_SWITCH_011F9427, 1);
            args![this, 0x55u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn set_refraction() {
    Diff::new(entry!(
        0x00b6_8770,
        lighting_textures::set_refraction(u32, u32, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        n012_rig(e);
        let mut slots = [0u32; 8];
        slots[SLOT_IS_NODE as usize / 4] = 0x0f00_e000;
        slots[SLOT_IS_TRI_BASED_GEOM as usize / 4] = 0x0f00_e010;
        e.put_vtable(0x0f00_e100, &slots);
        e.register(0x0f00_e000, |e, a| e.mem.u32(a[0] + 0x14).into_ret());
        e.register(0x0f00_e010, |e, a| e.mem.u32(a[0] + 0x10).into_ret());
        e.register(SET_FLAG_00441130, |_, _| Ret::default());
        e.register(SET_VALUE_00B66700, |_, _| Ret::default());
        e.register(FTOL, |_, a| {
            (f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32) as i32).into_ret()
        });
        let geometry = |e: &mut Engine, kind: u32| {
            let g = e.mem.alloc(0xb0);
            e.mem.set_u32(g, 0x0f00_e100);
            e.mem.set_u32(g + 0x10, 1);
            let p = e.mem.alloc(0x104);
            e.mem.set_u32(p + 0x1c, kind);
            e.mem.set_u32(g + 0xa8, p);
            (g, p)
        };
        let (lit, _lit_property) = geometry(e, 8);
        let (last, _last_property) = geometry(e, 12);
        let (other, _) = geometry(e, 13);
        let node = e.mem.alloc(0xb0);
        e.mem.set_u32(node, 0x0f00_e100);
        e.mem.set_u32(node + 0x14, node);
        let buffer = e.mem.alloc(0x10);
        for (i, child) in [lit, 0, last, other].iter().enumerate() {
            e.mem.set_u32(buffer + 4 * i as u32, *child);
        }
        e.mem.set_u32(node + 0xa0, buffer);
        e.mem.set_u16(node + 0xa6, 4);
        let words = args![node, 0x101u32, 0x7f80_0001u32, 1u32, 2.75f32, 0u32];
        words.to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_8770,
        lighting_textures::set_refraction(u32, u32, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        n012_rig(e);
        let mut slots = [0u32; 8];
        slots[SLOT_IS_NODE as usize / 4] = 0x0f00_e000;
        slots[SLOT_IS_TRI_BASED_GEOM as usize / 4] = 0x0f00_e010;
        e.put_vtable(0x0f00_e100, &slots);
        e.register(0x0f00_e000, |e, a| e.mem.u32(a[0] + 0x14).into_ret());
        e.register(0x0f00_e010, |e, a| e.mem.u32(a[0] + 0x10).into_ret());
        e.register(SET_FLAG_00441130, |_, _| Ret::default());
        e.register(SET_VALUE_00B66700, |_, _| Ret::default());
        e.register(FTOL, |_, a| {
            (f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32) as i32).into_ret()
        });
        let geometry = |e: &mut Engine, kind: u32| {
            let g = e.mem.alloc(0xb0);
            e.mem.set_u32(g, 0x0f00_e100);
            e.mem.set_u32(g + 0x10, 1);
            let p = e.mem.alloc(0x104);
            e.mem.set_u32(p + 0x1c, kind);
            e.mem.set_u32(g + 0xa8, p);
            (g, p)
        };
        let (lit, _lit_property) = geometry(e, 8);
        let (last, _last_property) = geometry(e, 12);
        let (other, _) = geometry(e, 13);
        let node = e.mem.alloc(0xb0);
        e.mem.set_u32(node, 0x0f00_e100);
        e.mem.set_u32(node + 0x14, node);
        let buffer = e.mem.alloc(0x10);
        for (i, child) in [lit, 0, last, other].iter().enumerate() {
            e.mem.set_u32(buffer + 4 * i as u32, *child);
        }
        e.mem.set_u32(node + 0xa0, buffer);
        e.mem.set_u16(node + 0xa6, 4);
        let _words = args![node, 0x101u32, 0x7f80_0001u32, 1u32, 2.75f32, 0u32];
        args![lit, 0x100u32, 1.0f32, 0u32, 9.0f32, 1u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn passes() {
    Diff::new(entry!(0x00b6_8c10, lighting_textures::passes(Ptr, u32) -> u32))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
        .setup(|e, c| {
            n012_rig(e);
            let list = e.mem.alloc(0x14);
            e.register_double(CHECK_CREATE_WATER_FOG_PASSES_00BA97B0, move |e, a| {
                if e.mem.u32(a[0] + 0x50) == 0 {
                    e.mem.set_u32(a[0] + 0x50, list);
                }
                Ret::default()
            });
            let this = e.mem.alloc(0x104);
            let geometry = e.mem.alloc(0xb0);
            let cases: [(u8, u8, u16, u32); 8] = [
                (0, 0, 0, 0x2d8),
                (0, 0, 0x200, 0x2de),
                (0, 0x20, 0, 0x2e4),
                (0, 0x20, 0x200, 0x2ea),
                (2, 0, 0, 0x2d9),
                (2, 0, 0x200, 0x2df),
                (2, 0x20, 0, 0x2e5),
                (2, 0x20, 0x200, 0x2eb),
            ];
            let expected = match c.word(0) {
                8 => {
                    e.mem.set_f32(this + 0xe0, 0.5);
                    None
                }
                9 => {
                    e.mem.set_u32(list + 0x10, 1);
                    None
                }
                10 => {
                    e.mem.set_f32(this + 0xe0, f32::NAN);
                    Some(0x2d8)
                }
                index => {
                    let (first, second, flags, pass) = cases[index as usize];
                    let state = e.mem.alloc(0x20);
                    e.mem.set_u32(geometry + 0x9c, state);
                    e.mem.set_u16(state + 0x18, flags);
                    e.mem.set_u8(this + 0x20, first);
                    e.mem.set_u8(this + 0x24, second);
                    Some(pass)
                }
            };
            e.register_double(RENDER_PASS_ARRAY_ADD, move |_, a| {
                assert_eq!(Some(a[2]), expected);
                Ret::default()
            });
            args![this, geometry].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn save() {
    Diff::new(entry!(0x00b6_8ed0, lighting_textures::save(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            n012_rig(e);
            e.register(BASE_SAVE_BINARY_00BB7160, |_, _| Ret::default());
            e.register(0x0f00_0300, |_, _| 4u32.into_ret());
            e.register(0x0f00_0330, |_, _| Ret::default());
            let mut slots = [0u32; 0xd];
            slots[0x30 / 4] = 0x0f00_0330;
            e.put_vtable(0x0f00_3300, &slots);
            let file = e.mem.alloc(0x20);
            e.mem.set_u32(file + 0xc, 0x0f00_0300);
            let stream = e.mem.alloc(0x260);
            e.mem.set_u32(stream, 0x0f00_3300);
            e.mem.set_u32(stream + 0x250, file);
            let this = e.mem.alloc(0x104);
            e.mem.set_u32(this + 0xa4, 0xa4a4);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn viewer_strings() {
    Diff::new(entry!(
        0x00b6_90d0,
        lighting_textures::viewer_strings(Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        n012_rig(e);
        e.mem.set_u32(CLASS_RTTI_011FA010, 0x0c1a_0000);
        e.register(LIGHTING_GET_VIEWER_STRINGS, |_, _| Ret::default());
        e.register(VIEWER_STRING, |_, a| {
            (0x1000_0000 | (a[0] & 0xffff)).into_ret()
        });
        e.register(VIEWER_STRING_FLAG, |_, a| {
            (0x2000_0000 | (a[0] & 0xffff)).into_ret()
        });
        e.register(VIEWER_STRING_FLOAT, |_, a| {
            (0x3000_0000 | (a[0] & 0xfff) | (f32::from_bits(a[1]) as u32) << 12).into_ret()
        });
        e.register(VIEWER_STRING_INT, |_, a| {
            (0x4000_0000 | (a[0] & 0xfff) | a[1] << 12).into_ret()
        });
        e.register(VIEWER_STRING_SHORT, |_, a| {
            (0x5000_0000 | (a[0] & 0xfff) | a[1] << 12).into_ret()
        });
        e.register(VIEWER_STRING_TEXT, |_, a| {
            (0x6000_0000 | (a[0] & 0xfff) | (a[1] & 0xff) << 12).into_ret()
        });
        e.register(VIEWER_STRING_OBJECT, |_, a| {
            (0x7000_0000 | (a[0] & 0xfff) | (a[1] & 0xff) << 12).into_ret()
        });
        e.register(GET_TEXTURE_NAME, |_, a| {
            if a[0] & 1 != 0 {
                (a[0] & 0xff) + 0x80
            } else {
                0
            }
            .into_ret()
        });
        let mut vt = [0u32; 0x45];
        vt[0xe0 / 4] = 0x0f00_00e0;
        vt[0x10c / 4] = 0x0f00_010c;
        vt[0x110 / 4] = 0x0f00_0110;
        e.put_vtable(0x0f00_4000, &vt);
        e.register(0x0f00_00e0, |_, _| Ret::default());
        e.register(0x0f00_010c, |_, _| 2.0f32.into_ret());
        e.register(0x0f00_0110, |_, _| 3.0f32.into_ret());
        let this = e.mem.alloc(0x104);
        e.mem.set_u32(this, 0x0f00_4000);
        let mut arrays = vec![];
        for kind in 0..6u32 {
            let array = e.mem.alloc(4 * 9);
            e.mem.set_u32(this + 0xac + 4 * kind, array);
            arrays.push(array);
        }
        e.mem.set_u32(arrays[0], 0x11);
        e.mem.set_u32(arrays[1], 0x22);
        e.mem.set_u32(arrays[1] + 4, 0x23);
        e.mem.set_u32(arrays[4], 0x45);
        e.mem.set_u32(this + 0x20, 0x0001_0081);
        e.mem.set_f32(this + 0xe0, 1.0);
        e.mem.set_u32(this + 0xe4, 7);
        let data = e.mem.alloc(0x60);
        for (offset, _) in TEX_EFFECT_LINES {
            e.mem.set_f32(data + offset, offset as f32);
        }
        e.mem.set_u32(this + 0xdc, data);
        let strings = strings(e);
        args![this, strings].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_90d0,
        lighting_textures::viewer_strings(Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        n012_rig(e);
        e.mem.set_u32(CLASS_RTTI_011FA010, 0x0c1a_0000);
        e.register(LIGHTING_GET_VIEWER_STRINGS, |_, _| Ret::default());
        e.register(VIEWER_STRING, |_, a| {
            (0x1000_0000 | (a[0] & 0xffff)).into_ret()
        });
        e.register(VIEWER_STRING_FLAG, |_, a| {
            (0x2000_0000 | (a[0] & 0xffff)).into_ret()
        });
        e.register(VIEWER_STRING_FLOAT, |_, a| {
            (0x3000_0000 | (a[0] & 0xfff) | (f32::from_bits(a[1]) as u32) << 12).into_ret()
        });
        e.register(VIEWER_STRING_INT, |_, a| {
            (0x4000_0000 | (a[0] & 0xfff) | a[1] << 12).into_ret()
        });
        e.register(VIEWER_STRING_SHORT, |_, a| {
            (0x5000_0000 | (a[0] & 0xfff) | a[1] << 12).into_ret()
        });
        e.register(VIEWER_STRING_TEXT, |_, a| {
            (0x6000_0000 | (a[0] & 0xfff) | (a[1] & 0xff) << 12).into_ret()
        });
        e.register(VIEWER_STRING_OBJECT, |_, a| {
            (0x7000_0000 | (a[0] & 0xfff) | (a[1] & 0xff) << 12).into_ret()
        });
        e.register(GET_TEXTURE_NAME, |_, a| {
            if a[0] & 1 != 0 {
                (a[0] & 0xff) + 0x80
            } else {
                0
            }
            .into_ret()
        });
        let mut vt = [0u32; 0x45];
        vt[0xe0 / 4] = 0x0f00_00e0;
        vt[0x10c / 4] = 0x0f00_010c;
        vt[0x110 / 4] = 0x0f00_0110;
        e.put_vtable(0x0f00_4000, &vt);
        e.register(0x0f00_010c, |_, _| 2.0f32.into_ret());
        e.register(0x0f00_0110, |_, _| 3.0f32.into_ret());
        let this = e.mem.alloc(0x104);
        e.mem.set_u32(this, 0x0f00_4000);
        let mut arrays = vec![];
        for kind in 0..6u32 {
            let array = e.mem.alloc(4 * 9);
            e.mem.set_u32(this + 0xac + 4 * kind, array);
            arrays.push(array);
        }
        e.mem.set_u32(arrays[0], 0x11);
        e.mem.set_u32(arrays[1], 0x22);
        e.mem.set_u32(arrays[1] + 4, 0x23);
        e.mem.set_u32(arrays[4], 0x45);
        e.mem.set_f32(this + 0xe0, 1.0);
        e.mem.set_u32(this + 0xe4, 7);
        let data = e.mem.alloc(0x60);
        for (offset, _) in TEX_EFFECT_LINES {
            e.mem.set_f32(data + offset, offset as f32);
        }
        let strings = strings(e);
        let mut expected = vec![
            0x1000_0000,
            0x6000_0000 | (LABEL_BASE_DIFF & 0xfff) | 0x91 << 12,
            0x7000_0000 | (LABEL_BASE_NORMAL & 0xfff) | 0x22 << 12,
            0x6000_0000 | (LABEL_MULTI_NORMAL & 0xfff) | 0xa3 << 12,
            0x6000_0000 | (LABEL_ENVMAP & 0xfff) | 0xc5 << 12,
            0x2000_0000 | (LABEL_CLAMP & 0xffff),
            0x3000_1000 | (LABEL_REFRACTION_POWER & 0xfff),
            0x4000_7000 | (LABEL_REFRACTION_PERIOD & 0xfff),
            0x3000_2000 | (LABEL_SPECULAR_LOD & 0xfff),
            0x3000_3000 | (LABEL_ENVMAP_LOD & 0xfff),
            0x7000_0000 | (LABEL_TEX_EFFECT_DATA & 0xfff) | (data & 0xff) << 12,
        ];
        for (offset, label) in TEX_EFFECT_LINES {
            expected.push(0x3000_0000 | (label & 0xfff) | offset << 12);
        }
        expected[0] |= 0x0c1a_0000 & 0xffff;
        e.mem.set_u32(this + 0x20, 0x4000);
        e.mem.set_u16(this + 0xa8, 2);
        e.mem.set_u32(this + 0xdc, 0);
        let speculars = e.mem.alloc(9);
        e.mem.set_u8(speculars + 1, 1);
        e.mem.set_u32(this + 0xcc, speculars);
        e.mem.set_u32(arrays[0] + 4, 0x13);
        e.mem.set_u32(arrays[2] + 4, 0x34);
        e.register(0x0f00_00e0, |_, _| 1u32.into_ret());
        let strings = self::strings(e);
        args![this, strings].to_vec()
    })
    .run()
    .assert_same();
}
