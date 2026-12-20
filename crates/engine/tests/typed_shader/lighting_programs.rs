const CAMERA_011F91C8: u32 = 0x011f_91c8;
use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{lighting_programs, SHADER};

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

const FOG_COLOR_011A9BD0: u32 = 0x011a_9bd0;

const NI_FREE_SIZED_00AA1460: u32 = 0x00aa_1460;

const SHADER_CALL_00BE1FF0: u32 = 0x00be_1ff0;

const MAKE_RENDER_STATE_00C0ABD0: u32 = 0x00c0_abd0;

const SELECT_MAP_00C663D0: u32 = 0x00c6_63d0;

const STATE_CALL_00B97E80: u32 = 0x00b9_7e80;

const STATE_CALL_00B98070: u32 = 0x00b9_8070;

const SET_Z_WRITE_ENABLE: u32 = 0x00b9_7e30;

const VEC3_TRANSFORM_COORD: u32 = 0x00ee_6df8;

const SHADERS_01200DD8: u32 = 0x0120_0dd8;

const PASSES_01200EC0: u32 = 0x0120_0ec0;

const SHADER_CALL_00BE0870: u32 = 0x00be_0870;

const BS_SHADER_DESTRUCT: u32 = 0x00be_0f10;

const MEMCPY: u32 = 0x00ec_44d0;

const MATRIX_MULTIPLY: u32 = 0x00ee_6de0;

const MATRIX_TRANSPOSE: u32 = 0x00ee_6dd4;

const GET_D3D_FROM_NI: u32 = 0x00b7_99a0;

const ALPHA_TEST_004A2020: u32 = 0x004a_2020;

const FIRST_ACTIVE_LIGHT: u32 = 0x00b7_0600;

const VECTOR_LENGTH_00B719E0: u32 = 0x00b7_19e0;

const TRANSFORM_00439EF0: u32 = 0x0043_9ef0;

const CALL_00633B40: u32 = 0x0063_3b40;

const LENGTH_00457990: u32 = 0x0045_7990;

const CLAMP_0068B050: u32 = 0x0068_b050;

const CLAMP_00B719C0: u32 = 0x00b7_19c0;

pub(super) const SLOTS: u32 = 0x0e9f_0000;

pub(super) const VTABLE: u32 = 0x0e9e_0000;

pub(super) fn engine(e: &mut Engine) {
    rig(e);
    for page in [
        0x0120_0000u32,
        0x0120_1000,
        0x0120_2000,
        0x011f_9000,
        0x011f_a000,
        0x011f_4000,
        0x011f_d000,
        0x011f_f000,
        0x011a_9000,
        0x011a_e000,
        0x0101_2000,
        0x0101_7000,
        0x0101_e000,
        0x0126_f000,
    ] {
        e.map(page, 0x1000);
    }
    let slots: Vec<u32> = (0..0x60u32).map(|i| SLOTS + 4 * i).collect();
    e.put_vtable(VTABLE, &slots);
    for slot in slots {
        e.register(slot, |_, _| Ret::default());
    }
    for offset in (0x0120_10a4u32..=0x0120_10e8).step_by(4) {
        let flag = e.mem.alloc(0x70);
        e.mem.set_u32(flag, VTABLE);
        e.mem.set_u32(flag + 4, 1);
        e.mem.set_u8(flag + 8, 1);
        e.set_global::<u32>(offset, flag);
    }
    for target in [
        NI_FREE_SIZED_00AA1460,
        SHADER_CALL_00BE1FF0,
        MAKE_RENDER_STATE_00C0ABD0,
        SELECT_MAP_00C663D0,
        STATE_CALL_00B97E80,
        STATE_CALL_00B98070,
        SET_Z_WRITE_ENABLE,
        VEC3_TRANSFORM_COORD,
        SHADER_CALL_00BE0870,
        BS_SHADER_DESTRUCT,
        MEMCPY,
        MATRIX_MULTIPLY,
        MATRIX_TRANSPOSE,
        GET_D3D_FROM_NI,
        ALPHA_TEST_004A2020,
        FIRST_ACTIVE_LIGHT,
        VECTOR_LENGTH_00B719E0,
        TRANSFORM_00439EF0,
        CALL_00633B40,
        LENGTH_00457990,
        CLAMP_0068B050,
        CLAMP_00B719C0,
    ] {
        e.register(target, |_, _| Ret::default());
    }
}

fn release_reference(e: &mut Engine, object: u32) {
    let left = e
        .call(IMPORT_INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32();
    if left == 0 {
        e.vcall(object, 4, &args![]);
    }
}

fn ni_pointer_assign(e: &mut Engine, slot: u32, object: u32) {
    let old = e.mem.u32(slot);
    if old == object {
        return;
    }
    if old != 0 {
        release_reference(e, old);
    }
    e.mem.set_u32(slot, object);
    if object != 0 {
        e.call(IMPORT_INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
    }
}

const MEMSET: u32 = 0x00ec_61c0;

const MAKE_PATH: u32 = 0x00be_0c00;

const FORMAT_00406D00: u32 = 0x0040_6d00;

const COMPILE_VERTEX_SHADER: u32 = 0x00be_0fe0;

const COMPILE_PIXEL_SHADER: u32 = 0x00be_1750;

fn loader_rig(e: &mut Engine) {
    rig(e);
    e.register(MEMSET, |e, a| {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        a[0].into_ret()
    });
    e.register(MAKE_PATH, |e, a| {
        e.mem.set_u32(a[1], a[0]);
        Ret::default()
    });
    e.register(FORMAT_00406D00, |e, a| {
        assert_eq!(a[1], 0x104);
        e.mem.set_u32(a[0], a[2]);
        Ret::default()
    });
    fn compile(e: &mut Engine, a: &[u32], pixel: bool) -> Ret {
        let shader = object(e, 0);
        let file = e.mem.u32(a[1]);
        e.mem.set_u32(shader + 8, file);
        let output = e.mem.u32(a[4]);
        e.mem.set_u32(shader + 0xc, output);
        e.mem.set_u32(shader + 0x10, a[3]);
        e.mem.set_u32(shader + 0x14, u32::from(pixel));
        for index in 0..8 {
            let word = e.mem.u32(a[2] + 4 * index);
            e.mem.set_u32(shader + 0x18 + 4 * index, word);
        }
        shader.into_ret()
    }
    e.register(COMPILE_VERTEX_SHADER, |e, a| compile(e, a, false));
    e.register(COMPILE_PIXEL_SHADER, |e, a| compile(e, a, true));
}

const AMBIENT_01201B30: u32 = 0x0120_1b30;

const MODE_011F91B8: u32 = 0x011f_91b8;

const ALWAYS_SCALE_011F941E: u32 = 0x011f_941e;

const SHADER_MANAGER_CALL_00B4F5D0: u32 = 0x00b4_f5d0;

const LIGHT_SET_00B70DE0: u32 = 0x00b7_0de0;

const LIGHT_SET_00B71130: u32 = 0x00b7_1130;

const LIGHT_COLOR_011FA0D0: u32 = 0x011f_a0d0;

const LIGHT_SCALE_011F9184: u32 = 0x011f_9184;

const FOG_LIGHTS_011F91A7: u32 = 0x011f_91a7;

const LIGHT_LIMIT_011AE60C: u32 = 0x011a_e60c;

const HALF_01016248: u32 = 0x0101_6248;

const LIGHT_ENTRIES_01201C90: u32 = 0x0120_1c90;

const LIGHT_DATA_ENABLE_012010E8: u32 = 0x0120_10e8;

const ACTIVE_LIGHTS: u32 = 0x00b7_0790;

const VEC3_TRANSFORM_NORMAL: u32 = 0x00ee_6df2;

const VEC3_NORMALIZE: u32 = 0x00ee_6dec;

const UNITIZE_004A0C10: u32 = 0x004a_0c10;

const FTOL: u32 = 0x00ec_62c0;

const VERTEX_PROFILE_00B4F3E0: u32 = 0x00b4_f3e0;

const NI_POINTER_ASSIGN_00A5F860: u32 = 0x00a5_f860;

const SHADER_MODEL_3_011F94A4: u32 = 0x011f_94a4;

const PIXEL_PROFILE_00B4F380: u32 = 0x00b4_f380;

const RENDERER_MODE_004DC060: u32 = 0x004d_c060;

const SPRINTF: u32 = 0x00ec_623a;

const TWENTY_010BA030: u32 = 0x010b_a030;

fn light_engine(e: &mut Engine) {
    engine(e);
    for target in [
        SHADER_MANAGER_CALL_00B4F5D0,
        LIGHT_SET_00B70DE0,
        LIGHT_SET_00B71130,
        ACTIVE_LIGHTS,
        VEC3_TRANSFORM_NORMAL,
        VEC3_NORMALIZE,
        UNITIZE_004A0C10,
    ] {
        e.register(target, |_, _| Ret::default());
    }
    e.register(FTOL, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
        (value as i32 as u32).into_ret()
    });
}

fn context(e: &mut Engine, kind: u16, count: u8) -> u32 {
    let context = e.mem.alloc(0x10);
    e.mem.set_u16(context + 4, kind);
    e.mem.set_u8(context + 9, count);
    let lights = e.mem.alloc(0x40);
    for index in 0..16u32 {
        e.mem.set_u32(lights + 4 * index, 0x0e60_0000 + index);
    }
    e.mem.set_u32(context + 0xc, lights);
    context
}

fn context_with_one(e: &mut Engine) -> u32 {
    context(e, 0, 1)
}

fn loader_engine(e: &mut Engine) {
    loader_rig(e);
    for page in [0x0120_0000u32, 0x011f_9000] {
        e.map(page, 0x1000);
    }
    e.register(VERTEX_PROFILE_00B4F3E0, |_, _| 0x0e01_0000u32.into_ret());
    e.register(PIXEL_PROFILE_00B4F380, |_, _| 0x0e02_0000u32.into_ret());
    e.register(NI_POINTER_ASSIGN_00A5F860, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
}

fn pixel_engine(e: &mut Engine, mode: u32) {
    loader_engine(e);
    e.map(0x010b_a000, 0x1000);
    e.mem.write(TWENTY_010BA030, b"20\0");
    e.register_double(RENDERER_MODE_004DC060, move |_, _| mode.into_ret());
    e.register(SPRINTF, |e, a| {
        e.mem.write(a[0], b"512\0");
        Ret::default()
    });
    e.register(COMPILE_PIXEL_SHADER, |e, a| {
        let shader = object(e, 0);
        e.mem.set_u32(shader + 0x10, a[3]);
        let name = e.mem.u32(a[4]);
        e.mem.set_u32(shader + 0xc, name);
        for (index, offset) in [4u32, 0xc].iter().enumerate() {
            let value = e.mem.u32(a[2] + offset);
            let byte = if value >= 0x0200_0000 {
                e.mem.u8(value)
            } else {
                0
            };
            e.mem.set_u8(shader + 0x18 + index as u32, byte);
        }
        shader.into_ret()
    });
}

const NEW_RENDER_STATES_00E7F5D0: u32 = 0x00e7_f5d0;

const SET_RENDER_STATE_00E7F430: u32 = 0x00e7_f430;

const SHADERS_01201080: u32 = 0x0120_1080;

const FLAGS_012010C4: u32 = 0x0120_10c4;

const PICK_PASS_00C0BD40: u32 = 0x00c0_bd40;

const STATES_00E7EED0: u32 = 0x00e7_eed0;

const GET_SHADER_00B55560: u32 = 0x00b5_5560;

const MASKS_01200A28: u32 = 0x0120_0a28;

const MASKS_01200868: u32 = 0x0120_0868;

const SETTING_011F941C: u32 = 0x011f_941c;

const STAGE_SET_00E7DE90: u32 = 0x00e7_de90;

const INDEX_MAP_00BA5060: u32 = 0x00ba_5060;

const RENDER_STATE_00B97FF0: u32 = 0x00b9_7ff0;

const RENDER_STATE_00B97F20: u32 = 0x00b9_7f20;

const TEXTURE_011F9510: u32 = 0x011f_9510;

const TEXTURE_011F9518: u32 = 0x011f_9518;

const TEXTURE_011F952C: u32 = 0x011f_952c;

const FOG_01200C28: u32 = 0x0120_0c28;

const GET_FOG_PROPERTY_00B55520: u32 = 0x00b5_5520;

const N070_SLOTS: u32 = 0x0ed0_0000;

fn n070_object(e: &mut Engine, size: u32) -> u32 {
    let vtable = e.mem.alloc(0x140);
    for offset in (0..0x140u32).step_by(4) {
        e.mem.set_u32(vtable + offset, N070_SLOTS + offset);
    }
    let n070_object = e.mem.alloc(size);
    e.mem.set_u32(n070_object, vtable);
    n070_object
}

fn n070_rig(e: &mut Engine) {
    for page in [0x0120_0000u32, 0x0120_1000, 0x011f_9000, 0x0126_f000] {
        e.map(page, 0x1000);
    }
    for offset in (0..0x140u32).step_by(4) {
        e.register(N070_SLOTS + offset, |_, _| Ret::default());
    }
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
}

fn pass(e: &mut Engine, count: u32) -> (u32, Vec<u32>) {
    let stages: Vec<u32> = (0..count)
        .map(|_| {
            let stage = e.mem.alloc(0x10);
            e.mem.set_u32(stage + 8, 0x99);
            stage
        })
        .collect();
    let array = e.mem.alloc(4 * count);
    for (i, stage) in stages.iter().enumerate() {
        e.mem.set_u32(array + 4 * i as u32, *stage);
    }
    let pass = e.mem.alloc(0x40);
    e.mem.set_u32(pass + 0x18, count);
    e.mem.set_u32(pass + 0x24, array);
    (pass, stages)
}

fn textured(e: &mut Engine) -> (u32, u32) {
    let n070_object = e.mem.alloc(0x74);
    let textures = e.mem.alloc(4);
    let geometry = e.mem.alloc(0xe0);
    e.mem.set_u32(geometry + 0xb0, textures);
    e.mem.set_u32(geometry + 0xdc, n070_object);
    (geometry, n070_object)
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::draw::DRAW)
        .family_with_doubles(&engine_typed::havok::HAVOK)
}
#[test]
fn load_passes() {
    Diff::new(entry!(0x00bb_ce70, lighting_programs::load_passes(Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let shader = object(e, 1);
            e.set_global::<u32>(SHADERS_01200DD8 + 8, shader);
            let pass = e.mem.alloc(0x70);
            e.mem.set_u32(pass + 0x64, 1);
            e.set_global::<u32>(PASSES_01200EC0 + 4, pass);
            for index in 0..4u32 {
                e.set_global::<u32>(FOG_COLOR_011A9BD0 + 4 * index, 0x80 + index);
            }
            let this = e.mem.alloc(0xa4);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00bb_c9c0, lighting_programs::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = e.mem.alloc(0xa4);
            let declaration = object(e, 2);
            e.mem.set_u32(this + 0x28, declaration);
            let cleared = object(e, 1);
            e.mem.set_u32(this + 0x80, cleared);
            e.mem.set_u32(this + 0x9c, 5);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup_lights() {
    Diff::new(entry!(
        0x00bb_c0a4,
        lighting_programs::setup_lights(Ptr, u32, Ptr, u32, Ptr, u32, u32, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        light_engine(e);
        camera(e, [1.11, 2.27, 3.29]);
        let property = e.mem.alloc(0x70);
        let context = context(e, 0x1c5, 0);
        let material = e.mem.alloc(0x3c);
        let transform = e.mem.alloc(0x34);
        e.mem.set_f32(transform + 0x30, 2.0);
        e.register(VEC3_TRANSFORM_NORMAL, |e, a| {
            for index in 0..3 {
                let value = e.mem.f32(a[1] + 4 * index);
                e.mem.set_f32(a[0] + 4 * index, 2.0 * value);
            }
            Ret::default()
        });
        e.register(VEC3_NORMALIZE, |e, a| {
            let bytes = e.mem.bytes(a[1], 12);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        e.register(VEC3_TRANSFORM_COORD, |e, a| {
            for index in 0..3 {
                let value = e.mem.f32(a[1] + 4 * index);
                e.mem.set_f32(a[0] + 4 * index, value + 100.0);
            }
            Ret::default()
        });
        e.set_global::<i32>(LIGHT_LIMIT_011AE60C, 8);
        for (index, value) in [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]
            .iter()
            .enumerate()
        {
            e.set_global::<f32>(LIGHT_ENTRIES_01201C90 + 4 * index as u32, *value);
        }
        args![
            property,
            0u32,
            context,
            0x1c4u32,
            material,
            0x0e70_0000u32,
            0u32,
            transform
        ]
        .to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bb_c0a4,
        lighting_programs::setup_lights(Ptr, u32, Ptr, u32, Ptr, u32, u32, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        light_engine(e);
        camera(e, [1.11, 2.27, 3.29]);
        let property = e.mem.alloc(0x70);
        let context = context(e, 0x1c5, 0);
        let material = e.mem.alloc(0x3c);
        let transform = e.mem.alloc(0x34);
        e.mem.set_f32(transform + 0x30, 2.0);
        e.register(VEC3_TRANSFORM_NORMAL, |e, a| {
            for index in 0..3 {
                let value = e.mem.f32(a[1] + 4 * index);
                e.mem.set_f32(a[0] + 4 * index, 2.0 * value);
            }
            Ret::default()
        });
        e.register(VEC3_NORMALIZE, |e, a| {
            let bytes = e.mem.bytes(a[1], 12);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        e.register(VEC3_TRANSFORM_COORD, |e, a| {
            for index in 0..3 {
                let value = e.mem.f32(a[1] + 4 * index);
                e.mem.set_f32(a[0] + 4 * index, value + 100.0);
            }
            Ret::default()
        });
        e.set_global::<i32>(LIGHT_LIMIT_011AE60C, 8);
        for (index, value) in [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]
            .iter()
            .enumerate()
        {
            e.set_global::<f32>(LIGHT_ENTRIES_01201C90 + 4 * index as u32, *value);
        }
        let _data = e.global::<u32>(LIGHT_DATA_ENABLE_012010E8);
        args![
            property,
            0u32,
            context,
            0x1c6u32,
            material,
            0x0e70_0000u32,
            0u32,
            transform
        ]
        .to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bb_c0a4,
        lighting_programs::setup_lights(Ptr, u32, Ptr, u32, Ptr, u32, u32, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        light_engine(e);
        camera(e, [1.11, 2.27, 3.29]);
        let property = e.mem.alloc(0x70);
        let context = context(e, 0x1c5, 0);
        let material = e.mem.alloc(0x3c);
        let transform = e.mem.alloc(0x34);
        e.mem.set_f32(transform + 0x30, 2.0);
        e.register(VEC3_TRANSFORM_NORMAL, |e, a| {
            for index in 0..3 {
                let value = e.mem.f32(a[1] + 4 * index);
                e.mem.set_f32(a[0] + 4 * index, 2.0 * value);
            }
            Ret::default()
        });
        e.register(VEC3_NORMALIZE, |e, a| {
            let bytes = e.mem.bytes(a[1], 12);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        e.register(VEC3_TRANSFORM_COORD, |e, a| {
            for index in 0..3 {
                let value = e.mem.f32(a[1] + 4 * index);
                e.mem.set_f32(a[0] + 4 * index, value + 100.0);
            }
            Ret::default()
        });
        e.set_global::<i32>(LIGHT_LIMIT_011AE60C, 8);
        for (index, value) in [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]
            .iter()
            .enumerate()
        {
            e.set_global::<f32>(LIGHT_ENTRIES_01201C90 + 4 * index as u32, *value);
        }
        let _data = e.global::<u32>(LIGHT_DATA_ENABLE_012010E8);
        args![
            property,
            0u32,
            context,
            0x1c7u32,
            material,
            0x0e70_0000u32,
            1u32,
            transform
        ]
        .to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bb_c0a4,
        lighting_programs::setup_lights(Ptr, u32, Ptr, u32, Ptr, u32, u32, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        light_engine(e);
        camera(e, [1.11, 2.27, 3.29]);
        let property = e.mem.alloc(0x70);
        let material = e.mem.alloc(0x3c);
        let transform = e.mem.alloc(0x34);
        e.mem.set_f32(transform + 0x30, 2.0);
        e.register(VEC3_TRANSFORM_NORMAL, |e, a| {
            for index in 0..3 {
                let value = e.mem.f32(a[1] + 4 * index);
                e.mem.set_f32(a[0] + 4 * index, 2.0 * value);
            }
            Ret::default()
        });
        e.register(VEC3_NORMALIZE, |e, a| {
            let bytes = e.mem.bytes(a[1], 12);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        e.register(VEC3_TRANSFORM_COORD, |e, a| {
            for index in 0..3 {
                let value = e.mem.f32(a[1] + 4 * index);
                e.mem.set_f32(a[0] + 4 * index, value + 100.0);
            }
            Ret::default()
        });
        e.set_global::<i32>(LIGHT_LIMIT_011AE60C, 8);
        for (index, value) in [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]
            .iter()
            .enumerate()
        {
            e.set_global::<f32>(LIGHT_ENTRIES_01201C90 + 4 * index as u32, *value);
        }
        let _data = e.global::<u32>(LIGHT_DATA_ENABLE_012010E8);
        let context = context_with_one(e);
        args![
            property,
            0u32,
            context,
            0x10u32,
            material,
            0x0e70_0000u32,
            1u32,
            transform
        ]
        .to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bb_c0a4,
        lighting_programs::setup_lights(Ptr, u32, Ptr, u32, Ptr, u32, u32, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        light_engine(e);
        e.map(0x0101_6000, 0x1000);
        let property = e.mem.alloc(0x70);
        e.mem.set_u32(property + 0x20, 0x400);
        let context = context(e, 0, 0);
        let material = e.mem.alloc(0x3c);
        let transform = e.mem.alloc(0x34);
        e.set_global::<u8>(ALWAYS_SCALE_011F941E, 1);
        e.set_global::<f32>(LIGHT_SCALE_011F9184, 2.0);
        for index in 0..4u32 {
            e.set_global::<f32>(LIGHT_COLOR_011FA0D0 + 4 * index, index as f32);
        }
        e.set_global::<u32>(MODE_011F91B8, 0xa);
        e.set_global::<f32>(HALF_01016248, 0.5);
        args![property, 0u32, context, 0x1c3u32, material, 0u32, 0u32, transform].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bb_c0a4,
        lighting_programs::setup_lights(Ptr, u32, Ptr, u32, Ptr, u32, u32, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        light_engine(e);
        e.map(0x0101_6000, 0x1000);
        let property = e.mem.alloc(0x70);
        e.mem.set_u32(property + 0x20, 0x400);
        let context = context(e, 0, 0);
        let material = e.mem.alloc(0x3c);
        let transform = e.mem.alloc(0x34);
        e.set_global::<u8>(ALWAYS_SCALE_011F941E, 1);
        e.set_global::<f32>(LIGHT_SCALE_011F9184, 2.0);
        for index in 0..4u32 {
            e.set_global::<f32>(LIGHT_COLOR_011FA0D0 + 4 * index, index as f32);
        }
        e.set_global::<u32>(MODE_011F91B8, 0xa);
        e.set_global::<f32>(HALF_01016248, 0.5);
        let _data = e.global::<u32>(LIGHT_DATA_ENABLE_012010E8);
        e.set_global::<u8>(FOG_LIGHTS_011F91A7, 1);
        for index in 0..4u32 {
            e.set_global::<u32>(FOG_COLOR_011A9BD0 + 4 * index, 0xa0 + index);
            e.set_global::<u32>(AMBIENT_01201B30 + 4 * index, 0xb0 + index);
        }
        e.set_global::<u32>(MODE_011F91B8, 0);
        args![property, 0u32, context, 0x1c3u32, material, 0u32, 0u32, transform].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn load_vertex() {
    Diff::new(entry!(0x00bb_96f0, lighting_programs::load_vertex(Ptr)))
        .with(check)
        .setup(|e, _| {
            loader_engine(e);
            e.set_global::<u8>(SHADER_MODEL_3_011F94A4, 1);
            let this = e.mem.alloc(0xa4);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn load_pixel() {
    Diff::new(entry!(0x00bb_a5d0, lighting_programs::load_pixel(Ptr)))
        .with(check)
        .setup(|e, _| {
            pixel_engine(e, 7);
            let this = e.mem.alloc(0xa4);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_a5d0, lighting_programs::load_pixel(Ptr)))
        .with(check)
        .setup(|e, _| {
            pixel_engine(e, 0);
            e.set_global::<u8>(SHADER_MODEL_3_011F94A4, 1);
            let this = e.mem.alloc(0xa4);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_a5d0, lighting_programs::load_pixel(Ptr)))
        .with(check)
        .setup(|e, _| {
            pixel_engine(e, 5);
            let this = e.mem.alloc(0xa4);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn create_maps() {
    Diff::new(entry!(0x00bb_f5a0, lighting_programs::create_maps(Ptr)))
        .with(check)
        .inputs(&[Input::Of(&[0, 5, 10, 15]), Input::Flag])
        .setup(|e, c| {
            super::tile_maps::map_rig(e);
            for page in [0x0120_0000u32, 0x0120_1000] {
                e.map(page, 0x1000);
            }
            e.register(NI_POINTER_ASSIGN_00A5F860, |e, a| {
                ni_pointer_assign(e, a[0], a[1]);
                a[0].into_ret()
            });
            e.register(0x0e72_0070, |e, a| {
                let entry = object(e, 0);
                e.mem.set_u32(entry + 8, a[1]);
                entry.into_ret()
            });
            let this = e.mem.alloc(0xa4);
            e.mem.set_u32(this + 0x18, 0x0e50_0000);
            e.mem.set_u8(0x0120_1f28, c.word(1) as u8);
            for (bit, slot) in [0x34, 0x30, 0x70, 0x6c].into_iter().enumerate() {
                if c.word(0) & (1 << bit) != 0 {
                    let map = object(e, 1);
                    e.mem.set_u32(this + slot, map);
                }
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn release_passes() {
    Diff::new(entry!(0x00bb_b7f0, lighting_programs::release_passes(Ptr)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            for i in 0..0x70u32 {
                e.set_global(PASSES_01200EC0 + 4 * i, 0x100 + i);
            }
            let this = n070_object(e, 4);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn choose_pass() {
    Diff::new(entry!(0x00bb_b820, lighting_programs::choose_pass(Ptr, u32, u32) -> Ret))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            let pass = e.mem.alloc(0x40);
            e.mem.set_u32(pass + 0x30, 0x3030);
            e.set_global(0x0120_0f00, pass);
            e.register(PICK_PASS_00C0BD40, |e, _| e.mem.u32(0x0120_0f00).into_ret());
            e.register(STATES_00E7EED0, |_, _| 7u32.into_ret());
            args![0x10u32, 1u32, 2u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn clear_textures() {
    Diff::new(entry!(
        0x00bb_c610,
        lighting_programs::clear_textures(Ptr, Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        n070_rig(e);
        let (pass, _stages) = pass(e, 4);
        let array = e.mem.u32(pass + 0x24);
        e.mem.set_u32(array + 8, 0);
        args![0u32, pass, 1u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn select_pass() {
    Diff::new(entry!(0x00bb_d880, lighting_programs::select_pass(u32)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            let shader = e.mem.alloc(0x80);
            e.set_global(0x0120_0f00, shader);
            e.register(GET_SHADER_00B55560, |e, _| {
                e.mem.u32(0x0120_0f00).into_ret()
            });
            e.register(SELECT_MAP_00C663D0, |_, _| Ret::default());
            args![0x1e1u32].to_vec()
        })
        .run()
        .assert_same();
    for (kind, index, setting, state) in [
        (10u32, 1u32, 0u8, 0u32),
        (11, 2, 0, 0),
        (12, 3, 0, 0),
        (13, 4, 0, 0),
        (14, 5, 0, 0),
        (15, 6, 0, 0),
        (0x2da, 0x68, 0, 0),
        (0x2db, 0x69, 0, 0),
        (0x2e0, 0x6a, 0, 0),
        (0x2e1, 0x6b, 0, 0),
        (0x2e6, 0x6c, 0, 0),
        (0x2e7, 0x6d, 0, 0),
        (0x2ec, 0x6e, 0, 0),
        (0x2ed, 0x6f, 0, 0),
        (0x2dc, 0x164, 0, 0),
        (0x178, 0, 0, 0),
        (0x179, 1, 0, 7),
        (0x180, 8, 1, 0),
        (0x1cb, 0x53, 0, 7),
        (0x1cc, 0x54, 0, 0xf),
        (0x1d3, 0x5b, 0, 3),
        (0x1d4, 0x5c, 0, 3),
        (0x1d6, 0x5e, 0, 3),
        (0x1d7, 0x5f, 0, 0xf),
        (0x1df, 0x67, 0, 0xf),
    ] {
        Diff::new(entry!(0x00bb_d880, lighting_programs::select_pass(u32)))
            .with(check)
            .setup(move |e, _| {
                n070_rig(e);
                e.register(NEW_RENDER_STATES_00E7F5D0, |e, _| {
                    e.mem.alloc(0x10).into_ret()
                });
                e.register_double(SET_RENDER_STATE_00E7F430, move |_, a| {
                    assert_eq!(&a[1..], &[0xa8, state, 1]);
                    Ret::default()
                });
                let shader = e.mem.alloc(0x80);
                let held = n070_object(e, 8);
                e.mem.set_u32(held + 4, 1);
                e.mem.set_u32(shader + 0x30, held);
                let new = n070_object(e, 8);
                e.mem.set_u32(shader + 0x74, new);
                e.set_global(0x0120_0f00, shader);
                e.register(GET_SHADER_00B55560, |e, _| {
                    e.mem.u32(0x0120_0f00).into_ret()
                });
                e.set_global(MASKS_01200A28 + 4 * index, 0b100u32);
                e.set_global(MASKS_01200868 + 4 * index, 0b10u32);
                let flagged = e.mem.alloc(0xc);
                e.set_global(SHADERS_01201080 + 4, flagged);
                let other = e.mem.alloc(0xc);
                e.mem.set_u8(other + 8, 9);
                e.set_global(FLAGS_012010C4, other);
                let pass = e.mem.alloc(0x40);
                e.set_global(PASSES_01200EC0 + 4 * index, pass);
                if setting != 0 {
                    let block = e.mem.alloc(0x10);
                    e.mem.set_u32(pass + 0x30, block);
                }
                e.set_global(SETTING_011F941C, setting);
                vec![kind]
            })
            .run()
            .assert_same();
    }
}
#[test]
fn bind_diffuse() {
    Diff::new(entry!(
        0x00bb_dcd0,
        lighting_programs::bind_diffuse(Ptr, Ptr, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        n070_rig(e);
        e.register(STAGE_SET_00E7DE90, |_, _| Ret::default());
        e.register(RENDER_STATE_00B97FF0, |_, _| Ret::default());
        e.register(INDEX_MAP_00BA5060, |_, a| (a[0] + 100).into_ret());
        e.set_global(TEXTURE_011F9510, 0x9510u32);
        e.set_global(TEXTURE_011F9518, 0x9518u32);
        e.set_global(TEXTURE_011F952C, 0x952cu32);
        let this = n070_object(e, 4);
        let (geometry, n070_object) = textured(e);
        e.mem.set_u32(n070_object + 0x5c, 1);
        e.mem.set_u32(n070_object + 0x60, 2);
        let (pass, _stages) = pass(e, 3);
        args![this, geometry, pass].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bb_dcd0,
        lighting_programs::bind_diffuse(Ptr, Ptr, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        n070_rig(e);
        e.register(STAGE_SET_00E7DE90, |_, _| Ret::default());
        e.register(RENDER_STATE_00B97FF0, |_, _| Ret::default());
        e.register(INDEX_MAP_00BA5060, |_, a| (a[0] + 100).into_ret());
        e.set_global(TEXTURE_011F9510, 0x9510u32);
        e.set_global(TEXTURE_011F9518, 0x9518u32);
        e.set_global(TEXTURE_011F952C, 0x952cu32);
        let this = n070_object(e, 4);
        let (geometry, n070_object) = textured(e);
        e.mem.set_u32(n070_object + 0x5c, 1);
        e.mem.set_u32(n070_object + 0x60, 2);
        let (pass, _stages) = pass(e, 3);
        e.mem.set_u32(geometry + 0x20, 0x80);
        args![this, geometry, pass].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bb_dcd0,
        lighting_programs::bind_diffuse(Ptr, Ptr, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        n070_rig(e);
        e.register(STAGE_SET_00E7DE90, |_, _| Ret::default());
        e.register(RENDER_STATE_00B97FF0, |_, _| Ret::default());
        e.register(INDEX_MAP_00BA5060, |_, a| (a[0] + 100).into_ret());
        e.set_global(TEXTURE_011F9510, 0x9510u32);
        e.set_global(TEXTURE_011F9518, 0x9518u32);
        e.set_global(TEXTURE_011F952C, 0x952cu32);
        let this = n070_object(e, 4);
        let (geometry, n070_object) = textured(e);
        e.mem.set_u32(n070_object + 0x5c, 1);
        e.mem.set_u32(n070_object + 0x60, 2);
        let (pass, _stages) = pass(e, 3);
        e.mem.set_u32(geometry + 0x20, 0x80);
        e.mem.set_u32(e.mem.u32(geometry + 0xb0), 0x1111);
        e.mem.set_u32(n070_object + 8, 0x2222);
        args![this, geometry, pass].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bb_dcd0,
        lighting_programs::bind_diffuse(Ptr, Ptr, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        n070_rig(e);
        e.register(STAGE_SET_00E7DE90, |_, _| Ret::default());
        e.register(RENDER_STATE_00B97FF0, |_, _| Ret::default());
        e.register(INDEX_MAP_00BA5060, |_, a| (a[0] + 100).into_ret());
        e.set_global(TEXTURE_011F9510, 0x9510u32);
        e.set_global(TEXTURE_011F9518, 0x9518u32);
        e.set_global(TEXTURE_011F952C, 0x952cu32);
        let this = n070_object(e, 4);
        let (geometry, n070_object) = textured(e);
        e.mem.set_u32(n070_object + 0x5c, 1);
        e.mem.set_u32(n070_object + 0x60, 2);
        let (pass, _stages) = pass(e, 3);
        e.mem.set_u32(geometry + 0x20, 0x80);
        e.mem.set_u32(e.mem.u32(geometry + 0xb0), 0x1111);
        e.mem.set_u32(n070_object + 8, 0x2222);
        e.mem.set_u32(geometry + 0xdc, 0);
        args![this, geometry, pass].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn bind_normal() {
    Diff::new(entry!(
        0x00bb_dda0,
        lighting_programs::bind_normal(Ptr, Ptr, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        n070_rig(e);
        e.register(STAGE_SET_00E7DE90, |_, _| Ret::default());
        e.register(RENDER_STATE_00B97F20, |_, _| Ret::default());
        e.set_global(TEXTURE_011F952C, 0x952cu32);
        let this = n070_object(e, 4);
        let (geometry, n070_object) = textured(e);
        e.mem.set_u32(n070_object + 0x70, 0x70);
        let (pass, _stages) = pass(e, 2);
        args![this, geometry, pass].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bb_dda0,
        lighting_programs::bind_normal(Ptr, Ptr, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        n070_rig(e);
        e.register(STAGE_SET_00E7DE90, |_, _| Ret::default());
        e.register(RENDER_STATE_00B97F20, |_, _| Ret::default());
        e.set_global(TEXTURE_011F952C, 0x952cu32);
        let this = n070_object(e, 4);
        let (geometry, n070_object) = textured(e);
        e.mem.set_u32(n070_object + 0x70, 0x70);
        let (pass, _stages) = pass(e, 2);
        e.mem.set_u32(n070_object + 0x6c, 0x6c6c);
        args![this, geometry, pass].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn bind() {
    Diff::new(entry!(
        0x00bb_de20,
        lighting_programs::bind(Ptr, u32, Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        n070_rig(e);
        let (geometry, n070_object) = textured(e);
        for index in 0..8u32 {
            e.mem.set_u32(n070_object + 0xc + 4 * index, 0x10 + index);
        }
        e.mem.set_u32(n070_object + 0x4c, 0x7f80_0001);
        e.mem.set_f32(n070_object + 0x54, 2.0);
        let fog = e.mem.alloc(0x64);
        e.mem.set_f32(fog + 0x2c, 10.0);
        e.mem.set_f32(fog + 0x30, 30.0);
        e.mem.set_f32(fog + 0x20, 0.5);
        e.mem.set_f32(fog + 0x60, 2.0);
        e.set_global(0x0120_0f00, fog);
        e.register(GET_FOG_PROPERTY_00B55520, |e, _| {
            e.mem.u32(0x0120_0f00).into_ret()
        });
        e.set_global(FOG_01200C28 + 0x18, 5u32);
        args![0u32, 0u32, geometry, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bb_de20,
        lighting_programs::bind(Ptr, u32, Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        n070_rig(e);
        let (geometry, n070_object) = textured(e);
        for index in 0..8u32 {
            e.mem.set_u32(n070_object + 0xc + 4 * index, 0x10 + index);
        }
        e.mem.set_u32(n070_object + 0x4c, 0x7f80_0001);
        e.mem.set_f32(n070_object + 0x54, 2.0);
        let fog = e.mem.alloc(0x64);
        e.mem.set_f32(fog + 0x2c, 10.0);
        e.mem.set_f32(fog + 0x30, 30.0);
        e.mem.set_f32(fog + 0x20, 0.5);
        e.mem.set_f32(fog + 0x60, 2.0);
        e.set_global(0x0120_0f00, fog);
        e.register(GET_FOG_PROPERTY_00B55520, |e, _| {
            e.mem.u32(0x0120_0f00).into_ret()
        });
        e.set_global(FOG_01200C28 + 0x18, 5u32);
        args![0u32, 1u32, geometry, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bb_de20,
        lighting_programs::bind(Ptr, u32, Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        n070_rig(e);
        let (geometry, n070_object) = textured(e);
        for index in 0..8u32 {
            e.mem.set_u32(n070_object + 0xc + 4 * index, 0x10 + index);
        }
        e.mem.set_u32(n070_object + 0x4c, 0x7f80_0001);
        e.mem.set_f32(n070_object + 0x54, 2.0);
        let fog = e.mem.alloc(0x64);
        e.mem.set_f32(fog + 0x20, 0.5);
        e.mem.set_f32(fog + 0x60, 2.0);
        e.set_global(0x0120_0f00, fog);
        e.register(GET_FOG_PROPERTY_00B55520, |e, _| {
            e.mem.u32(0x0120_0f00).into_ret()
        });
        e.set_global(FOG_01200C28 + 0x18, 5u32);
        e.mem.set_f32(fog + 0x2c, 0.0);
        e.mem.set_f32(fog + 0x30, 0.0);
        args![0u32, 1u32, geometry, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
fn camera(e: &mut Engine, position: [f32; 3]) {
    let camera = e.mem.alloc(0x1f0);
    for (index, value) in position.iter().enumerate() {
        e.mem.set_f32(camera + 0x1e4 + 4 * index as u32, *value);
    }
    e.set_global::<u32>(CAMERA_011F91C8, camera);
}
fn counting(e: &mut Engine) {
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
}
#[test]
fn construct() {
    for model in [1i32, 2] {
        Diff::new(entry!(0x00bb_c640, lighting_programs::construct(Ptr,Ptr,Ptr,Ptr,Ptr) -> Ptr))
            .with(check)
            .setup(move |e, _| {
                rig(e);
                for page in [0x0120_0000, 0x011f_9000, 0x011a_e000] {
                    e.map(page, 0x1000);
                }
                e.mem.set_i32(0x011f_91c0, model);
                e.mem.set_u32(0x011a_e60c, 9);
                let this = e.mem.alloc(0xa4);
                e.mem.write(this, &[0xcc; 0xa4]);
                e.mem.set_u32(this + 0x28, 0);
                vec![this, object(e, 0), object(e, 0), object(e, 0), object(e, 0)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn create() {
    Diff::new(entry!(0x00bb_d0d0, lighting_programs::create() -> Ptr))
        .with(check)
        .setup(move |e, _| {
            super::beam::creator(e, 0x00bb_c640, &[]);
            counting(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn setup_geometry() {
    for (skin, flags, bit) in [
        (0u32, 0u8, 0u8),
        (1, 0, 0),
        (0, 0x20, 0),
        (0, 0, 2),
        (1, 0, 2),
    ] {
        Diff::new(entry!(0x00bb_d820, lighting_programs::setup_geometry(Ptr,Ptr,Ptr) -> u32))
            .with(check)
            .setup(move |e, _| {
                engine(e);
                let this = e.mem.alloc(0xa4);
                for offset in (0x7c..=0x94).step_by(4) {
                    e.mem.set_u32(this + offset, offset);
                }
                let geometry = e.mem.alloc(0xbc);
                let holder = e.mem.alloc(0x2c);
                e.mem.set_u32(geometry + 0xb8, holder);
                let property = e.mem.alloc(0x28);
                e.mem.set_u32(holder + 0x28, skin);
                e.mem.set_u8(property + 0x24, flags);
                e.mem.set_u8(property + 0x20, bit);
                vec![this, geometry, property]
            })
            .run()
            .assert_same();
    }
}
