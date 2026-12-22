const NI_ALLOCATE: u32 = 0x00aa_13e0;
use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{particle_programs, SHADER};

use particle_programs::NiAdditionalGeometryData;
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const STAGE_DELETE_00E7ECD0: u32 = 0x00e7_ecd0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const MEMSET: u32 = 0x00ec_61c0;

const MAKE_PATH: u32 = 0x00be_0c00;

const FORMAT_00406D00: u32 = 0x0040_6d00;

const COMPILE_VERTEX_SHADER: u32 = 0x00be_0fe0;

const COMPILE_PIXEL_SHADER: u32 = 0x00be_1750;

const NEW_PASS_00E804D0: u32 = 0x00e8_04d0;

const CREATE_NEW_STAGE: u32 = 0x00e7_edf0;

const SETUP_DEFAULT_STAGE: u32 = 0x00be_0cf0;

const SET_FILTER_MODE: u32 = 0x00e7_def0;

const PASS_SET_STAGE: u32 = 0x00e8_02b0;

const NEW_RENDER_STATES_00E7F5D0: u32 = 0x00e7_f5d0;

const SET_RENDER_STATE_00E7F430: u32 = 0x00e7_f430;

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

fn pass_rig(e: &mut Engine) {
    loader_rig(e);
    e.register(NEW_PASS_00E804D0, |e, a| {
        let pass = e.mem.alloc(0x70);
        e.mem.set_u32(pass + 0x64, 1);
        e.mem.set_u32(a[0], pass);
        Ret::default()
    });
    e.register(CREATE_NEW_STAGE, |e, a| {
        let stage = e.mem.alloc(0x70);
        e.mem.set_u32(stage + 0x60, 1);
        e.mem.set_u32(a[0], stage);
        Ret::default()
    });
    e.register(SETUP_DEFAULT_STAGE, |_, _| Ret::default());
    e.register(SET_FILTER_MODE, |_, _| Ret::default());
    e.register(PASS_SET_STAGE, |e, a| {
        let stages = e.mem.u32(a[0] + 0x14) + 1;
        e.mem.set_u32(a[0] + 0x14, stages);
        let held = e.mem.u32(a[2] + 0x60) + 1;
        e.mem.set_u32(a[2] + 0x60, held);
        Ret::default()
    });
    e.register(NEW_RENDER_STATES_00E7F5D0, |e, _| {
        e.mem.alloc(0x10).into_ret()
    });
    e.register(SET_RENDER_STATE_00E7F430, |_, _| Ret::default());
}

const SHARED_POINTER_012003F4: u32 = 0x0120_03f4;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const BS_SHADER_DESTRUCT: u32 = 0x00be_0f10;

const NI_FREE_SIZED_00AA1460: u32 = 0x00aa_1460;

const NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;

const VECTOR_CONSTRUCT_00401050: u32 = 0x0040_1050;

const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;

fn destructor_engine(e: &mut Engine) {
    rig(e);
    e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
    e.register(BS_SHADER_DESTRUCT, |_, _| Ret::default());
    e.register(NI_FREE_SIZED_00AA1460, |_, _| Ret::default());
    e.map(0x0120_0000, 0x1000);
}

fn pass_shader(e: &mut Engine) -> (u32, u32, u32) {
    let this = e.mem.alloc(0x12c);
    let vertex = object(e, 1);
    let pixel = object(e, 1);
    e.mem.set_u32(this + 0x7c, vertex);
    e.mem.set_u32(this + 0x80, pixel);
    (this, vertex, pixel)
}

const PARTICLE_COUNT_012003EC: u32 = 0x0120_03ec;

const RENDER_STATE_00B97FA0: u32 = 0x00b9_7fa0;

const RENDER_STATE_00B97FF0: u32 = 0x00b9_7ff0;

const INDEX_MAP_00BA5060: u32 = 0x00ba_5060;

const ACCUMULATOR_011F91E0: u32 = 0x011f_91e0;

const FN_00E6FBB0: u32 = 0x00e6_fbb0;

const INVERT_NON_UNIFORM_004B4880: u32 = 0x004b_4880;

const TRANSFORM_POINT_00524C40: u32 = 0x0052_4c40;

const CURRENT_PASS_0126F74C: u32 = 0x0126_f74c;

const MEMCPY_00EC44D0: u32 = 0x00ec_44d0;

const MINUS_ONE_01012054: u32 = 0x0101_2054;

const STAGE_SET_00E7DE90: u32 = 0x00e7_de90;

const STAGE_SET_00E7EB00: u32 = 0x00e7_eb00;

const GET_PROPERTY_00A59D30: u32 = 0x00a5_9d30;

const STARTED_012003F0: u32 = 0x0120_03f0;

const TRI_SHAPE_DATA_00A7B630: u32 = 0x00a7_b630;

const SET_DATA_BLOCK_COUNT_00A72CA0: u32 = 0x00a7_2ca0;

const GET_INSTANCE_INDEX_00BA73A0: u32 = 0x00ba_73a0;

const SET_DATA_BLOCK_00A72BB0: u32 = 0x00a7_2bb0;

const SET_DATA_STREAM_00A726A0: u32 = 0x00a7_26a0;

const SET_ADDITIONAL_00A67260: u32 = 0x00a6_7260;

const TRI_SHAPE_00A74480: u32 = 0x00a7_4480;

const PROPERTY_CONSTRUCT_00BA7F70: u32 = 0x00ba_7f70;

const ATTACH_PROPERTY_00439410: u32 = 0x0043_9410;

const RADIUS_010231A0: u32 = 0x0102_31a0;

const CLONE_00A5D680: u32 = 0x00a5_d680;

const UPDATE_00A59C60: u32 = 0x00a5_9c60;

const PREPARE_OBJECT_00B57E30: u32 = 0x00b5_7e30;

const SLOTS: u32 = 0x0e80_0000;

fn n070_rig(e: &mut Engine) {
    for page in [
        0x011f_9000u32,
        0x0120_0000,
        0x0126_f000,
        0x0101_2000,
        0x0102_3000,
    ] {
        e.map(page, 0x1000);
    }
    for offset in (0..0x100u32).step_by(4) {
        e.register(SLOTS + offset, |_, _| Ret::default());
    }
}

fn n070_object(e: &mut Engine, size: u32) -> u32 {
    let vtable = e.mem.alloc(0x100);
    for offset in (0..0x100u32).step_by(4) {
        e.mem.set_u32(vtable + offset, SLOTS + offset);
    }
    let n070_object = e.mem.alloc(size);
    e.mem.set_u32(n070_object, vtable);
    n070_object
}

fn make_geometry(e: &mut Engine, kind: u32) -> (u32, u32) {
    let property = e.mem.alloc(0x1c0);
    e.mem.set_u32(property + 0x1c, kind);
    let geometry = e.mem.alloc(0x10);
    e.mem.set_u32(geometry + 0xc, property);
    (geometry, property)
}

fn constants_rig(e: &mut Engine) -> (u32, u32, u32) {
    n070_rig(e);
    let accumulator = e.mem.alloc(0xc0);
    for (index, value) in [1.0f32, 2.0, 3.0].iter().enumerate() {
        e.mem.set_f32(accumulator + 0x8c + 4 * index as u32, *value);
    }
    let inner = e.mem.alloc(0x40);
    e.mem.set_u32(inner + 0x34, 0x3434);
    e.mem.set_u32(accumulator + 0xb8, inner);
    e.mem.set_u32(accumulator + 0xbc, 0xbcbc);
    let holder = e.mem.alloc(4);
    e.mem.set_u32(holder, accumulator);
    e.set_global(ACCUMULATOR_011F91E0, holder);
    let pass = e.mem.alloc(0x60);
    e.mem.set_u32(pass + 0x44, 0x4444);
    e.mem.set_u32(pass + 0x5c, 0x5c5c);
    e.set_global(CURRENT_PASS_0126F74C, pass);
    e.register(FN_00E6FBB0, |_, _| Ret::default());
    e.register(MEMCPY_00EC44D0, |_, _| Ret::default());
    e.register(INVERT_NON_UNIFORM_004B4880, |_, _| Ret::default());
    e.register(TRANSFORM_POINT_00524C40, |e, a| {
        for index in 0..3 {
            let value = e.mem.f32(a[2] + 4 * index) * 2.0;
            e.mem.set_f32(a[1] + 4 * index, value);
        }
        a[1].into_ret()
    });
    let this = n070_object(e, 0x130);
    e.mem.set_u32(this + 0x18, 0x1818);
    e.mem.set_u32(this + 0x70, 0x7070);
    let pixel = n070_object(e, 4);
    let vertex = n070_object(e, 4);
    e.mem.set_u32(this + 0x30, pixel);
    e.mem.set_u32(this + 0x34, vertex);
    (this, accumulator, pixel)
}

fn interlocked(e: &mut Engine) {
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

fn geometry_rig(e: &mut Engine) {
    n070_rig(e);
    interlocked(e);
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(NI_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    for target in [
        TRI_SHAPE_DATA_00A7B630,
        PROPERTY_CONSTRUCT_00BA7F70,
        NI_OBJECT_CONSTRUCT,
    ] {
        e.register(target, |_, a| a[0].into_ret());
    }
    e.register(TRI_SHAPE_00A74480, |e, a| {
        let bound = e.mem.alloc(0x20);
        e.mem.set_u32(bound + 0x10, 0x1010);
        e.mem.set_u32(a[0] + 0xb8, bound);
        a[0].into_ret()
    });
    e.register(GET_INSTANCE_INDEX_00BA73A0, |_, _| 0x7300u32.into_ret());
    for target in [
        VECTOR_CONSTRUCT_00401050,
        SET_DATA_BLOCK_COUNT_00A72CA0,
        SET_DATA_BLOCK_00A72BB0,
        SET_DATA_STREAM_00A726A0,
        SET_ADDITIONAL_00A67260,
        ATTACH_PROPERTY_00439410,
    ] {
        e.register(target, |_, _| Ret::default());
    }
    e.set_global(MINUS_ONE_01012054, -1.0f32);
    e.set_global(RADIUS_010231A0, 512.0f32);
    e.set_global(SHADER_MODEL_011F91C0, 1u32);
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        // The translation computes the cached particle count inline.
        .translation_calls_plainly(&[0x00ba_52d0])
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::render::RENDER)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00ba_5740, particle_programs::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            destructor_engine(e);
            let shared = object(e, 1);
            e.set_global::<u32>(SHARED_POINTER_012003F4, shared);
            let this = e.mem.alloc(0x12c);
            let pass = e.mem.alloc(0x70);
            e.mem.set_u32(pass + 0x64, 1);
            let kept = e.mem.alloc(0x70);
            e.mem.set_u32(kept + 0x64, 2);
            let vertex = object(e, 2);
            e.mem.set_u32(this + 0x70, 0x0e55_0000);
            e.mem.set_u32(this + 0x74, pass);
            e.mem.set_u32(this + 0x78, kept);
            e.mem.set_u32(this + 0x7c, vertex);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn load_pass() {
    Diff::new(entry!(0x00ba_63a0, particle_programs::load_pass(Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            pass_rig(e);
            let (this, _vertex, _pixel) = pass_shader(e);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup_pass() {
    Diff::new(entry!(0x00ba_59e0, particle_programs::setup_pass(Ptr)))
        .with(check)
        .setup(|e, _| {
            pass_rig(e);
            let (this, _, _) = pass_shader(e);
            let pass = e.mem.alloc(0x70);
            e.mem.set_u32(pass + 0x64, 1);
            e.mem.set_u32(pass + 0x18, 1);
            e.mem.set_u32(this + 0x74, pass);
            e.mem.set_u32(this + 0x78, pass);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_59e0, particle_programs::setup_pass(Ptr)))
        .with(check)
        .setup(|e, _| {
            pass_rig(e);
            let (this, _, _) = pass_shader(e);
            let pass = e.mem.alloc(0x70);
            e.mem.set_u32(pass + 0x18, 1);
            let other = e.mem.alloc(0x70);
            e.mem.set_u32(other + 0x64, 1);
            e.mem.set_u32(this + 0x74, pass);
            e.mem.set_u32(this + 0x78, other);
            e.mem.set_u32(pass + 0x64, 0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn additional_data() {
    Diff::new(entry!(
        0x00ba_63e0,
        particle_programs::additional_data(
            Ptr<NiAdditionalGeometryData>,
            u16,
            u32,
        ) -> Ptr<NiAdditionalGeometryData>
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.register(NI_OBJECT_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(VECTOR_CONSTRUCT_00401050, |_, _| Ret::default());
        let this = e.mem.alloc(0x2c);
        e.mem.write(this, &[0xcc; 0x2c]);
        args![this, 0xabcd_0012u32, 3u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_63e0,
        particle_programs::additional_data(
            Ptr<NiAdditionalGeometryData>,
            u16,
            u32,
        ) -> Ptr<NiAdditionalGeometryData>
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.register(NI_OBJECT_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(VECTOR_CONSTRUCT_00401050, |_, _| Ret::default());
        let this = e.mem.alloc(0x2c);
        e.mem.write(this, &[0xcc; 0x2c]);
        let _entries = e.mem.u32(this + 0x14);
        e.register(MEMORY_ALLOCATE, |_, _| Ret::default());
        args![this, 1u32, 0x1000_0000u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn create_maps() {
    Diff::new(entry!(0x00ba_69f0, particle_programs::create_maps(Ptr)))
        .with(check)
        .setup(|e, _| {
            super::tile_maps::map_rig(e);
            for page in [0x0120_0000u32, 0x011f_9000] {
                e.map(page, 0x1000);
            }
            e.set_global::<i32>(SHADER_MODEL_011F91C0, 1);
            let this = e.mem.alloc(0x12c);
            e.mem.set_u32(this + 0x18, 0x0e50_0000);
            e.mem.set_u32(this + 0x70, 0x0e56_0000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_69f0, particle_programs::create_maps(Ptr)))
        .with(check)
        .setup(|e, _| {
            super::tile_maps::map_rig(e);
            for page in [0x0120_0000u32, 0x011f_9000] {
                e.map(page, 0x1000);
            }
            e.set_global::<i32>(SHADER_MODEL_011F91C0, 1);
            let this = e.mem.alloc(0x12c);
            e.mem.set_u32(this + 0x18, 0x0e50_0000);
            e.mem.set_u32(this + 0x70, 0x0e56_0000);
            for offset in [0x30, 0x34] {
                let map = object(e, 1);
                e.mem.set_u32(this + offset, map);
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_69f0, particle_programs::create_maps(Ptr)))
        .with(check)
        .setup(|e, _| {
            super::tile_maps::map_rig(e);
            for page in [0x0120_0000u32, 0x011f_9000] {
                e.map(page, 0x1000);
            }
            e.set_global::<i32>(SHADER_MODEL_011F91C0, 2);
            let this = e.mem.alloc(0x12c);
            let held = object(e, 1);
            e.mem.set_u32(this + 0x30, held);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn bind() {
    Diff::new(entry!(0x00ba_5e60, particle_programs::bind(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.register(RENDER_STATE_00B97FA0, |_, _| Ret::default());
            e.register(RENDER_STATE_00B97FF0, |_, _| Ret::default());
            e.register(INDEX_MAP_00BA5060, |_, a| (a[0] * 10).into_ret());
            let (geometry, property) = make_geometry(e, 0x11);
            e.mem.set_u32(property + 0x108, 1);
            e.mem.set_u32(property + 0x10c, 2);
            args![0u32, geometry].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_5e60, particle_programs::bind(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.register(RENDER_STATE_00B97FA0, |_, _| Ret::default());
            e.register(RENDER_STATE_00B97FF0, |_, _| Ret::default());
            e.register(INDEX_MAP_00BA5060, |_, a| (a[0] * 10).into_ret());
            let (geometry, _) = make_geometry(e, 0x10);
            args![0u32, geometry].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn update() {
    Diff::new(entry!(0x00ba_5ee0, particle_programs::update(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            let (this, _accumulator, _pixel) = constants_rig(e);
            let (geometry, property) = make_geometry(e, 0x11);
            for index in 0..0x54u32 {
                e.mem.set_f32(property + 0x60 + 4 * index, index as f32);
            }
            e.mem.set_u32(property + 0x60, 0x6060);
            e.mem.set_u32(property + 0x104, 0x7f80_0001);
            e.mem.set_f32(property + 0x134, 4.0);
            e.mem.set_f32(property + 0x138, 0.5);
            e.set_global(PARTICLE_COUNT_012003EC, 2u32);
            args![this, geometry].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_5ee0, particle_programs::update(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            let (this, _accumulator, _pixel) = constants_rig(e);
            let (geometry, property) = make_geometry(e, 0x11);
            for index in 0..0x54u32 {
                e.mem.set_f32(property + 0x60 + 4 * index, index as f32);
            }
            e.mem.set_u32(property + 0x60, 0x6060);
            e.mem.set_u32(property + 0x104, 0x7f80_0001);
            e.mem.set_f32(property + 0x134, 4.0);
            e.mem.set_f32(property + 0x138, 0.5);
            e.set_global(PARTICLE_COUNT_012003EC, 2u32);
            e.mem.set_u8(property + 0x6c, 1);
            args![this, geometry].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_5ee0, particle_programs::update(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            let (this, _, _) = constants_rig(e);
            let (geometry, _) = make_geometry(e, 3);
            let pass = e.global::<u32>(CURRENT_PASS_0126F74C);
            e.mem.set_u32(pass + 0x44, 0);
            args![this, geometry].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn clear() {
    Diff::new(entry!(0x00ba_6240, particle_programs::clear(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.register(STAGE_SET_00E7DE90, |_, _| Ret::default());
            e.register(STAGE_SET_00E7EB00, |_, _| Ret::default());
            let stage = e.mem.alloc(0x10);
            let stages = e.mem.alloc(4);
            e.mem.set_u32(stages, stage);
            let pass = e.mem.alloc(0x28);
            e.mem.set_u32(pass + 0x24, stages);
            e.set_global(CURRENT_PASS_0126F74C, pass);
            let (geometry, property) = make_geometry(e, 0x11);
            e.mem.set_u32(property + 0x118, 0x1180);
            args![0u32, geometry].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_6240, particle_programs::clear(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.register(STAGE_SET_00E7DE90, |_, _| Ret::default());
            e.register(STAGE_SET_00E7EB00, |_, _| Ret::default());
            let stage = e.mem.alloc(0x10);
            let stages = e.mem.alloc(4);
            e.mem.set_u32(stages, stage);
            let pass = e.mem.alloc(0x28);
            e.mem.set_u32(pass + 0x24, stages);
            e.set_global(CURRENT_PASS_0126F74C, pass);
            let (geometry, _) = make_geometry(e, 0x12);
            args![0u32, geometry].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn stop() {
    Diff::new(entry!(0x00ba_6290, particle_programs::stop(u32, u32)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            interlocked(e);
            let (_, wanted) = make_geometry(e, 0x11);
            let (_, other) = make_geometry(e, 0x11);
            let children = e.mem.alloc(12);
            let first = e.mem.alloc(8);
            let second = e.mem.alloc(8);
            e.mem.set_u32(first + 4, wanted);
            e.mem.set_u32(second + 4, other);
            e.mem.set_u32(children, first);
            e.mem.set_u32(children + 8, second);
            e.register(GET_PROPERTY_00A59D30, |e, a| e.mem.u32(a[0] + 4).into_ret());
            let node = n070_object(e, 0xb0);
            e.mem.set_u32(node + 0xa0, children);
            e.mem.set_u16(node + 0xa6, 3);
            e.register(SLOTS + 0xc, |e, _| e.mem.u32(0x0120_0f00).into_ret());
            e.set_global(0x0120_0f00, node);
            let owner = n070_object(e, 4);
            let shared = n070_object(e, 8);
            e.mem.set_u32(shared + 4, 1);
            e.set_global(SHARED_POINTER_012003F4, shared);
            e.set_global(STARTED_012003F0, 2u32);
            args![owner, wanted].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_6290, particle_programs::stop(u32, u32)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            interlocked(e);
            let (_, wanted) = make_geometry(e, 0x11);
            let (_, other) = make_geometry(e, 0x11);
            let children = e.mem.alloc(12);
            let first = e.mem.alloc(8);
            let second = e.mem.alloc(8);
            e.mem.set_u32(first + 4, wanted);
            e.mem.set_u32(second + 4, other);
            e.mem.set_u32(children, first);
            e.mem.set_u32(children + 8, second);
            e.register(GET_PROPERTY_00A59D30, |e, a| e.mem.u32(a[0] + 4).into_ret());
            let node = n070_object(e, 0xb0);
            e.mem.set_u32(node + 0xa0, children);
            e.mem.set_u16(node + 0xa6, 3);
            e.register(SLOTS + 0xc, |e, _| e.mem.u32(0x0120_0f00).into_ret());
            e.set_global(0x0120_0f00, node);
            let owner = n070_object(e, 4);
            let shared = n070_object(e, 8);
            e.mem.set_u32(shared + 4, 1);
            e.set_global(SHARED_POINTER_012003F4, shared);
            e.set_global(STARTED_012003F0, 5u32);
            args![owner, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_6290, particle_programs::stop(u32, u32)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            interlocked(e);
            let (_, wanted) = make_geometry(e, 0x11);
            let (_, other) = make_geometry(e, 0x11);
            let children = e.mem.alloc(12);
            let first = e.mem.alloc(8);
            let second = e.mem.alloc(8);
            e.mem.set_u32(first + 4, wanted);
            e.mem.set_u32(second + 4, other);
            e.mem.set_u32(children, first);
            e.mem.set_u32(children + 8, second);
            e.register(GET_PROPERTY_00A59D30, |e, a| e.mem.u32(a[0] + 4).into_ret());
            let node = n070_object(e, 0xb0);
            e.mem.set_u32(node + 0xa0, children);
            e.mem.set_u16(node + 0xa6, 3);
            e.register(SLOTS + 0xc, |e, _| e.mem.u32(0x0120_0f00).into_ret());
            e.set_global(0x0120_0f00, node);
            let _owner = n070_object(e, 4);
            let shared = n070_object(e, 8);
            e.mem.set_u32(shared + 4, 1);
            e.set_global(SHARED_POINTER_012003F4, shared);
            e.set_global(STARTED_012003F0, 5u32);
            args![0u32, wanted].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn geometry() {
    Diff::new(entry!(0x00ba_64e0, particle_programs::geometry() -> u32))
        .with(check)
        .setup(|e, _| {
            geometry_rig(e);
            e.set_global(PARTICLE_COUNT_012003EC, 2u32);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_64e0, particle_programs::geometry() -> u32))
        .with(check)
        .setup(|e, _| {
            geometry_rig(e);
            e.set_global(PARTICLE_COUNT_012003EC, 2u32);
            let existing = e.mem.alloc(0xc0);
            e.set_global(SHARED_POINTER_012003F4, existing);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_64e0, particle_programs::geometry() -> u32))
        .with(check)
        .setup(|e, _| {
            geometry_rig(e);
            e.set_global(PARTICLE_COUNT_012003EC, 2u32);
            let existing = e.mem.alloc(0xc0);
            e.set_global(SHARED_POINTER_012003F4, existing);
            e.set_global(SHADER_MODEL_011F91C0, 0u32);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn start() {
    Diff::new(entry!(0x00ba_68d0, particle_programs::start(u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            geometry_rig(e);
            e.set_global(PARTICLE_COUNT_012003EC, 1u32);
            let node = n070_object(e, 0xb0);
            e.register(SLOTS + 0xc, |e, _| e.mem.u32(0x0120_0f00).into_ret());
            e.set_global(0x0120_0f00, node);
            let owner = n070_object(e, 4);
            let clone = n070_object(e, 0xc0);
            let bound = e.mem.alloc(0x20);
            e.mem.set_f32(bound + 0x1c, 10.0);
            e.mem.set_u32(bound + 0x18, 0x1818);
            e.mem.set_u32(clone + 0xb8, bound);
            e.set_global(0x0120_0f04, clone);
            e.register(CLONE_00A5D680, |e, _| e.mem.u32(0x0120_0f04).into_ret());
            e.register(UPDATE_00A59C60, |_, _| Ret::default());
            e.register(PREPARE_OBJECT_00B57E30, |_, _| Ret::default());
            let property = n070_object(e, 0x150);
            e.mem.set_u32(property + 0x1c, 0x11);
            e.set_global(0x0120_0f08, property);
            e.register(GET_PROPERTY_00A59D30, |e, _| {
                e.mem.u32(0x0120_0f08).into_ret()
            });
            let camera = e.mem.alloc(0x10);
            e.mem.set_f32(camera + 0xc, 8.0);
            let holder = e.mem.alloc(0x24);
            e.mem.set_u32(holder + 0x20, camera);
            args![owner, holder].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_68d0, particle_programs::start(u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            geometry_rig(e);
            e.set_global(PARTICLE_COUNT_012003EC, 1u32);
            let node = n070_object(e, 0xb0);
            e.register(SLOTS + 0xc, |e, _| e.mem.u32(0x0120_0f00).into_ret());
            e.set_global(0x0120_0f00, node);
            let owner = n070_object(e, 4);
            let clone = n070_object(e, 0xc0);
            let bound = e.mem.alloc(0x20);
            e.mem.set_u32(bound + 0x18, 0x1818);
            e.mem.set_u32(clone + 0xb8, bound);
            e.set_global(0x0120_0f04, clone);
            e.register(CLONE_00A5D680, |e, _| e.mem.u32(0x0120_0f04).into_ret());
            e.register(UPDATE_00A59C60, |_, _| Ret::default());
            e.register(PREPARE_OBJECT_00B57E30, |_, _| Ret::default());
            let property = n070_object(e, 0x150);
            e.set_global(0x0120_0f08, property);
            e.register(GET_PROPERTY_00A59D30, |e, _| {
                e.mem.u32(0x0120_0f08).into_ret()
            });
            let camera = e.mem.alloc(0x10);
            e.mem.set_f32(camera + 0xc, 8.0);
            let holder = e.mem.alloc(0x24);
            e.mem.set_u32(holder + 0x20, camera);
            e.mem.set_f32(bound + 0x1c, 40.0);
            e.mem.set_u32(property + 0x1c, 0x10);
            args![owner, holder].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_68d0, particle_programs::start(u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            geometry_rig(e);
            e.set_global(PARTICLE_COUNT_012003EC, 1u32);
            let node = n070_object(e, 0xb0);
            e.register(SLOTS + 0xc, |e, _| e.mem.u32(0x0120_0f00).into_ret());
            e.set_global(0x0120_0f00, node);
            let _owner = n070_object(e, 4);
            let clone = n070_object(e, 0xc0);
            let bound = e.mem.alloc(0x20);
            e.mem.set_u32(bound + 0x18, 0x1818);
            e.mem.set_u32(clone + 0xb8, bound);
            e.set_global(0x0120_0f04, clone);
            e.register(CLONE_00A5D680, |e, _| e.mem.u32(0x0120_0f04).into_ret());
            e.register(UPDATE_00A59C60, |_, _| Ret::default());
            e.register(PREPARE_OBJECT_00B57E30, |_, _| Ret::default());
            let property = n070_object(e, 0x150);
            e.set_global(0x0120_0f08, property);
            e.register(GET_PROPERTY_00A59D30, |e, _| {
                e.mem.u32(0x0120_0f08).into_ret()
            });
            let camera = e.mem.alloc(0x10);
            e.mem.set_f32(camera + 0xc, 8.0);
            let holder = e.mem.alloc(0x24);
            e.mem.set_u32(holder + 0x20, camera);
            e.mem.set_f32(bound + 0x1c, 40.0);
            e.mem.set_u32(property + 0x1c, 0x10);
            args![0u32, holder].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn setup_geometry() {
    for index in [1u32, 3, 8] {
        Diff::new(entry!(
            0x00ba_5de0,
            particle_programs::setup_geometry(Ptr, Ptr, u32)
        ))
        .with(check)
        .setup(move |e, _| {
            n070_rig(e);
            e.register(0x00b9_7e80, |_, _| Ret::default());
            let (geometry, property) = make_geometry(e, 0x11);
            e.mem.set_u32(property + 0x114, index);
            vec![0, geometry, 0]
        })
        .run()
        .assert_same();
    }
}
