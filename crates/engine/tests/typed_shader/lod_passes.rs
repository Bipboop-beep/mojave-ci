use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{lod_passes, SHADER};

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

const NI_ALLOCATE_00AA13E0: u32 = 0x00aa_13e0;

const CONSTANT_MAP_CONSTRUCT_00B7E330: u32 = 0x00b7_e330;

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

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;

const BS_SHADER_DESTRUCT: u32 = 0x00be_0f10;

const SET_SHADER_CONSTANTS_00BB2F50: u32 = 0x00bb_2f50;

fn noop(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register(*addr, |_, _| Ret::default());
    }
}

const RENDERER_CALL_00E814B0: u32 = 0x00e8_14b0;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
}
#[test]
fn create_branch_maps() {
    Diff::new(entry!(0x00bd_4d30, lod_passes::create_branch_maps(Ptr)))
        .with(check)
        .setup(|e, _| {
            const MAP_VTABLE: u32 = 0x0e31_0000;
            rig(e);
            e.put_vtable(MAP_VTABLE, &[0, REFERENCE_DELETE]);
            e.register(NI_ALLOCATE_00AA13E0, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(CONSTANT_MAP_CONSTRUCT_00B7E330, |e, a| {
                e.mem.set_u32(a[0], MAP_VTABLE);
                a[0].into_ret()
            });
            noop(e, &[SET_SHADER_CONSTANTS_00BB2F50]);
            let this = e.mem.alloc(0x12c);
            let old = object(e, 1);
            e.mem.set_u32(this + 0x84, old);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_4d30, lod_passes::create_branch_maps(Ptr)))
        .with(check)
        .setup(|e, _| {
            const MAP_VTABLE: u32 = 0x0e31_0000;
            rig(e);
            e.put_vtable(MAP_VTABLE, &[0, REFERENCE_DELETE]);
            e.register(NI_ALLOCATE_00AA13E0, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(CONSTANT_MAP_CONSTRUCT_00B7E330, |e, a| {
                e.mem.set_u32(a[0], MAP_VTABLE);
                a[0].into_ret()
            });
            noop(e, &[SET_SHADER_CONSTANTS_00BB2F50]);
            let this = e.mem.alloc(0x12c);
            let old = object(e, 1);
            e.mem.set_u32(this + 0x84, old);
            for offset in [0x30, 0x34] {
                let map = e.mem.alloc(0x20);
                e.mem.set_u32(map, MAP_VTABLE);
                e.mem.set_u32(map + 4, 1);
                e.mem.set_u32(this + offset, map);
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00bd_5330, lod_passes::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            noop(e, &[MEMORY_DEALLOCATE, VECTOR_DESTRUCT, BS_SHADER_DESTRUCT]);
            let this = e.mem.alloc(0x100);
            let textures = [object(e, 1), object(e, 2)];
            e.mem.set_u32(this + 0x80, textures[0]);
            e.mem.set_u32(this + 0x90, textures[1]);
            e.mem.set_u32(this + 0x94, 0x7000);
            e.mem.set_u32(this + 0x98, 5);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn load_pass() {
    Diff::new(entry!(0x00bd_5a40, lod_passes::load_pass(Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            pass_rig(e);
            e.map(0x011f_9000, 0x1000);
            let this = e.mem.alloc(0x100);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn bind() {
    Diff::new(entry!(0x00bd_4ed0, lod_passes::bind(Ptr)))
        .with(check)
        .setup(|e, _| {
            noop(e, &[RENDERER_CALL_00E814B0]);
            let this = e.mem.alloc(0x98);
            let a = vobject(e, 8, &[]);
            let b = vobject(e, 8, &[]);
            e.mem.set_u32(this + 0x88, a);
            e.mem.set_u32(this + 0x90, b);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_4ed0, lod_passes::bind(Ptr)))
        .with(check)
        .setup(|e, _| {
            noop(e, &[RENDERER_CALL_00E814B0]);
            let this = e.mem.alloc(0x98);
            let a = vobject(e, 8, &[]);
            let b = vobject(e, 8, &[]);
            e.mem.set_u32(this + 0x88, a);
            e.mem.set_u32(this + 0x90, b);
            e.mem.set_u32(this + 0x28, 1);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}

use super::branch::vobject;

#[test]
fn create() {
    Diff::new(entry!(0x00bd_5920, lod_passes::create() -> Ptr))
        .with(check)
        .setup(move |e, _| {
            super::beam::creator(e, 0x00bd_5670, &[]);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn load() {
    for model in [1i32, 2] {
        Diff::new(entry!(0x00bd_4f30, lod_passes::load(Ptr)))
            .with(check)
            .setup(move |e, _| {
                loader_rig(e);
                e.map(0x011f_9000, 0x1000);
                e.mem.set_i32(0x011f_91c0, model);
                let this = e.mem.alloc(0x100);
                e.register(0x00b4_f380, |_, _| 0x0e55_0000u32.into_ret());
                vec![this]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn construct() {
    for model in [1i32, 2] {
        Diff::new(entry!(0x00bd_5670, lod_passes::construct(Ptr, Ptr) -> Ptr))
            .with(check)
            .setup(move |e, _| {
                rig(e);
                e.map(0x011f_9000, 0x1000);
                e.mem.set_i32(0x011f_91c0, model);
                let this = e.mem.alloc(0x100);
                e.map(0x011a_9000, 0x1000);
                for i in 0..4 {
                    e.mem.set_u32(0x011a_9bd0 + 4 * i, i + 0x40);
                }
                e.mem.write(this, &[0xcc; 0x100]);
                e.mem.set_u32(this + 0x28, 0);
                vec![this, object(e, 0)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn setup_pass() {
    for model in [1i32, 2] {
        Diff::new(entry!(0x00bd_5490, lod_passes::setup_pass(Ptr)))
            .with(check)
            .setup(move |e, _| {
                pass_rig(e);
                e.map(0x011f_9000, 0x1000);
                e.mem.set_i32(0x011f_91c0, model);
                let this = e.mem.alloc(0x100);
                let pass = e.mem.alloc(0x70);
                e.mem.set_u32(pass + 0x64, 1);
                e.mem.set_u32(this + 0x6c, pass);
                for offset in [0x7c, 0x8c] {
                    let tex = object(e, 1);
                    e.mem.set_u32(this + offset, tex);
                }
                vec![this]
            })
            .run()
            .assert_same();
    }
}
