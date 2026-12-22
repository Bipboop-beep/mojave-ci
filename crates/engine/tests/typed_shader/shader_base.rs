use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{shader_base, SHADER};

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const SPLITPATH_S: u32 = 0x00ec_7f1e;

const STRCAT_S: u32 = 0x00ec_6bd2;

const MAKEPATH_S: u32 = 0x00ec_825b;

const DEFAULT_SHADER_CONSTRUCT_00E7C6B0: u32 = 0x00e7_c6b0;

const STRCPY_S: u32 = 0x00ec_65a6;

const CACHE_ROOT_011F9200: u32 = 0x011f_9200;

const HDR_MACRO_011F941E: u32 = 0x011f_941e;

const SHADER_PROGRAM_CONSTRUCT_00E897D0: u32 = 0x00e8_97d0;

const SET_FILTER_MODE: u32 = 0x00e7_def0;

const RENDERER_011F9508: u32 = 0x011f_9508;

const STAGE_STATE_00E88FC0: u32 = 0x00e8_8fc0;

const SAMPLER_STATE_00E890C0: u32 = 0x00e8_90c0;

const STAGE_MODE_00E7DE90: u32 = 0x00e7_de90;

const RENDERER_METHOD_00E75340: u32 = 0x00e7_5340;

const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;

const BASE_DESTRUCT_00E7C540: u32 = 0x00e7_c540;

fn rig(e: &mut Engine, doubles: &[u32]) {
    for target in doubles {
        e.register(*target, |_, _| Ret::default());
    }
    e.map(0x011f_9000, 0x1000);
    e.map(0x0126_f000, 0x1000);
    e.map(0x011a_e000, 0x1000);
}

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const GET_FILE: u32 = 0x00af_df20;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const INCLUDE_PATH_00AFE830: u32 = 0x00af_e830;

const SLOTS: u32 = 0x0f40_0000;

fn object(e: &mut Engine, size: u32) -> u32 {
    let vtable = e.mem.alloc(0x130);
    for offset in (0..0x130u32).step_by(4) {
        e.mem.set_u32(vtable + offset, SLOTS + offset);
    }
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, vtable);
    object
}

fn n070_rig(e: &mut Engine) {
    for offset in (0..0x130u32).step_by(4) {
        e.register(SLOTS + offset, |_, _| Ret::default());
    }
    e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::archives::ARCHIVES)
        .family_with_doubles(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&engine_typed::crt::CRT)
        .goes_by_address(&[0x00af_e830])
}
#[test]
fn make_path() {
    Diff::new(entry!(0x00be_0c00, shader_base::make_path(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            for target in [SPLITPATH_S, STRCAT_S, MAKEPATH_S] {
                e.register(target, |_, _| Ret::default());
            }
            let path = e.mem.alloc(0x104);
            args![0x0e00_0000u32, path].to_vec()
        })
        .goes_by_address(&[0x00ec_825b])
        .run()
        .assert_same();
    Diff::new(entry!(0x00be_0c00, shader_base::make_path(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            for target in [SPLITPATH_S, STRCAT_S, MAKEPATH_S] {
                e.register(target, |_, _| Ret::default());
            }
            args![0x0e00_0000u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn construct() {
    Diff::new(entry!(0x00be_2200, shader_base::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.register(DEFAULT_SHADER_CONSTRUCT_00E7C6B0, |_, a| a[0].into_ret());
            let pass = e.mem.alloc(0x68);
            e.mem.set_u32(pass + 0x64, 1);
            e.register_double(VECTOR_CONSTRUCT, move |e, a| {
                e.mem.set_u32(a[0], pass);
                Ret::default()
            });
            e.register(PASS_DELETE_00E80190, |_, _| Ret::default());
            let this = e.mem.alloc(0x68);
            e.mem.write(this, &[0xcc; 0x68]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn construct_vertex() {
    Diff::new(entry!(0x00be_0b30, shader_base::construct_vertex(Ptr, Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.register(SHADER_PROGRAM_CONSTRUCT_00E897D0, |_, a| a[0].into_ret());
            let this = e.mem.alloc(0x3c);
            e.mem.write(this, &[0xcc; 0x3c]);
            args![this, 0x0e00_0000u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn compile() {
    Diff::new(entry!(
        0x00be_0dc0,
        shader_base::compile(Ptr, Ptr, Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        e.map(0x011f_9000, 0x1000);
        e.register(STRCPY_S, |_, _| Ret::default());
        e.register(STRCAT_S, |_, _| Ret::default());
        let buffer = 0x0e10_0000u32;
        args![buffer, 1u32, 0x0e20_0000u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00be_0dc0,
        shader_base::compile(Ptr, Ptr, Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        e.map(0x011f_9000, 0x1000);
        e.register(STRCPY_S, |_, _| Ret::default());
        e.register(STRCAT_S, |_, _| Ret::default());
        let buffer = 0x0e10_0000u32;
        e.set_global(CACHE_ROOT_011F9200, b'c');
        e.set_global(HDR_MACRO_011F941E, 1u8);
        args![buffer, 1u32, 0x0e20_0000u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn setup_stage() {
    Diff::new(entry!(
        0x00be_0cf0,
        shader_base::setup_stage(Ptr, u32, u32, u32, bool)
    ))
    .with(check)
    .setup(|e, _| {
        rig(
            e,
            &[
                STAGE_STATE_00E88FC0,
                SAMPLER_STATE_00E890C0,
                STAGE_MODE_00E7DE90,
                SET_FILTER_MODE,
            ],
        );
        let stage = e.mem.alloc(0x60);
        e.mem.set_u32(stage + 0x10, 0x0e00_0010);
        e.mem.set_u8(stage + 0x5e, 9);
        args![stage, 2u32, 3u32, 0x11u32, 1u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00be_0cf0,
        shader_base::setup_stage(Ptr, u32, u32, u32, bool)
    ))
    .with(check)
    .setup(|e, _| {
        rig(
            e,
            &[
                STAGE_STATE_00E88FC0,
                SAMPLER_STATE_00E890C0,
                STAGE_MODE_00E7DE90,
                SET_FILTER_MODE,
            ],
        );
        let stage = e.mem.alloc(0x60);
        e.mem.set_u32(stage + 0x10, 0x0e00_0010);
        e.mem.set_u8(stage + 0x5e, 9);
        let _b = 0x0e00_0010;
        args![stage, 0u32, 1u32, 0u32, 0x100u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00be_0f10, shader_base::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(
                e,
                &[
                    PASS_DELETE_00E80190,
                    RENDERER_METHOD_00E75340,
                    VECTOR_DESTRUCT,
                    BASE_DESTRUCT_00E7C540,
                ],
            );
            e.set_global(RENDERER_011F9508, 0x0e00_0500u32);
            let pass = e.mem.alloc(0x68);
            e.mem.set_u32(pass + 0x64, 1);
            let this = e.mem.alloc(0x6c);
            e.mem.set_u32(this + 0x5c, pass);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn reset() {
    Diff::new(entry!(0x00be_0fb0, shader_base::reset(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            let stages: Vec<u32> = (0..3)
                .map(|i| {
                    let stage = e.mem.alloc(0x10);
                    e.mem.set_u32(stage + 8, 0x88);
                    e.mem.set_u32(stage + 0xc, i);
                    stage
                })
                .collect();
            let array = e.mem.alloc(12);
            for (i, stage) in stages.iter().enumerate() {
                e.mem.set_u32(array + 4 * i as u32, *stage);
            }
            let pass = e.mem.alloc(0x28);
            e.mem.set_u32(pass + 0x18, 3);
            e.mem.set_u32(pass + 0x24, array);
            args![0u32, pass].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00be_0fb0, shader_base::reset(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            args![0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn include() {
    Diff::new(entry!(0x00be_1eb0, shader_base::include(u32, u32, u32, u32, Ptr, Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.register(INCLUDE_PATH_00AFE830, |_, _| Ret::default());
            e.register(0x0f41_0000, |e, a| {
                assert_eq!(e.mem.u32(a[3]), 1);
                e.mem.set_u8(a[1], 0x41);
                a[2].into_ret()
            });
            e.register(SLOTS + 0x28, |_, _| 0x20u32.into_ret());
            let file = object(e, 0x30);
            e.mem.set_u32(file + 4, 0x100);
            e.mem.set_u32(file + 8, 0x0f41_0000);
            e.mem.set_u8(file + 0x2c, 1);
            e.map(0x0f42_0000, 0x10);
            e.set_global(0x0f42_0000, file);
            e.register(GET_FILE, |e, _| e.mem.u32(0x0f42_0000).into_ret());
            let this = e.mem.alloc(8);
            e.mem.set_u32(this + 4, 0x4444);
            let data = e.mem.alloc(4);
            let size = e.mem.alloc(4);
            args![this, 0u32, 0x5555u32, 0u32, data, size].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00be_1eb0, shader_base::include(u32, u32, u32, u32, Ptr, Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.register(INCLUDE_PATH_00AFE830, |_, _| Ret::default());
            e.register(0x0f41_0000, |e, a| {
                assert_eq!(e.mem.u32(a[3]), 1);
                e.mem.set_u8(a[1], 0x41);
                a[2].into_ret()
            });
            e.register(SLOTS + 0x28, |_, _| 0x20u32.into_ret());
            let file = object(e, 0x30);
            e.mem.set_u32(file + 4, 0x100);
            e.mem.set_u32(file + 8, 0x0f41_0000);
            e.map(0x0f42_0000, 0x10);
            e.set_global(0x0f42_0000, file);
            e.register(GET_FILE, |e, _| e.mem.u32(0x0f42_0000).into_ret());
            let this = e.mem.alloc(8);
            e.mem.set_u32(this + 4, 0x4444);
            let data = e.mem.alloc(4);
            let size = e.mem.alloc(4);
            e.mem.set_u8(file + 0x2c, 0);
            args![this, 0u32, 0x5555u32, 0u32, data, size].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00be_1eb0, shader_base::include(u32, u32, u32, u32, Ptr, Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.register(INCLUDE_PATH_00AFE830, |_, _| Ret::default());
            e.register(0x0f41_0000, |e, a| {
                assert_eq!(e.mem.u32(a[3]), 1);
                e.mem.set_u8(a[1], 0x41);
                a[2].into_ret()
            });
            e.register(SLOTS + 0x28, |_, _| 0x20u32.into_ret());
            let file = object(e, 0x30);
            e.mem.set_u32(file + 4, 0x100);
            e.mem.set_u32(file + 8, 0x0f41_0000);
            e.map(0x0f42_0000, 0x10);
            e.register(GET_FILE, |e, _| e.mem.u32(0x0f42_0000).into_ret());
            let this = e.mem.alloc(8);
            e.mem.set_u32(this + 4, 0x4444);
            let data = e.mem.alloc(4);
            let size = e.mem.alloc(4);
            e.mem.set_u8(file + 0x2c, 0);
            e.set_global(0x0f42_0000, 0u32);
            args![this, 0u32, 0x5555u32, 0u32, data, size].to_vec()
        })
        .run()
        .assert_same();
}
