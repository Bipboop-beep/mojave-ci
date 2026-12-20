use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{grass_programs, SHADER};

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const STAGE_DELETE_00E7ECD0: u32 = 0x00e7_ecd0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const NEW_PASS_00E804D0: u32 = 0x00e8_04d0;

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

const CONTEXT_TALL_GRASS: u32 = 0x1c;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;

const BS_SHADER_DESTRUCT: u32 = 0x00be_0f10;

const STAGES_AND_PASSES_00BAC160: u32 = 0x00ba_c160;

const SLOTS: u32 = 0x0e00_0000;

const VTABLE: u32 = 0x0e80_0000;

fn vtable(e: &mut Engine, n: u32) -> u32 {
    let table = VTABLE + n * 0x1000;
    let targets: Vec<u32> = (0..0x60u32).map(|i| SLOTS + n * 0x1000 + 4 * i).collect();
    e.put_vtable(table, &targets);
    table
}

fn slot(n: u32, offset: u32) -> u32 {
    SLOTS + n * 0x1000 + offset
}

fn noop(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register(*addr, |_, _| Ret::default());
    }
}

const MEMSET: u32 = 0x00ec_61c0;

const MAKE_PATH: u32 = 0x00be_0c00;

const FORMAT_00406D00: u32 = 0x0040_6d00;

const COMPILE_VERTEX_SHADER: u32 = 0x00be_0fe0;

const COMPILE_PIXEL_SHADER: u32 = 0x00be_1750;

const CREATE_NEW_STAGE: u32 = 0x00e7_edf0;

const SETUP_DEFAULT_STAGE: u32 = 0x00be_0cf0;

const SET_FILTER_MODE: u32 = 0x00e7_def0;

const PASS_SET_STAGE: u32 = 0x00e8_02b0;

const NEW_RENDER_STATES_00E7F5D0: u32 = 0x00e7_f5d0;

const SET_RENDER_STATE_00E7F430: u32 = 0x00e7_f430;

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

const FOG_SWITCH_011F941E: u32 = 0x011f_941e;

const RENDERER_QUERY_004DC060: u32 = 0x004d_c060;

const TEXTURE_011F9534: u32 = 0x011f_9534;

const SHADOW_FILTER_RESULT_011F948C: u32 = 0x011f_948c;

const STATE_VALUE_01200458: u32 = 0x0120_0458;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00ba_a570, grass_programs::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            noop(e, &[MEMORY_DEALLOCATE, VECTOR_DESTRUCT, BS_SHADER_DESTRUCT]);
            let this = e.mem.alloc(0x1e0);
            e.mem.set_u32(this + 0x1a4, 0x1234);
            e.mem.set_u32(this + 0x1a8, 9);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn load_passes() {
    Diff::new(entry!(0x00ba_d060, grass_programs::load_passes(Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            rig(e);
            noop(e, &[NEW_PASS_00E804D0]);
            e.register(STAGES_AND_PASSES_00BAC160, |e, _| {
                let tls = e.tls();
                assert_eq!(e.mem.u32(tls + 0x2b4), CONTEXT_TALL_GRASS);
                Ret::default()
            });
            let tls = e.tls();
            e.mem.set_u32(tls + 0x2b4, 3);
            let this = e.mem.alloc(0x1e0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn create_maps() {
    Diff::new(entry!(0x00ba_d100, grass_programs::create_maps(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let map_table = vtable(e, 2);
            e.register(NI_ALLOCATE_00AA13E0, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register_double(CONSTANT_MAP_CONSTRUCT_00B7E330, move |e, a| {
                e.mem.set_u32(a[0], map_table);
                a[0].into_ret()
            });
            noop(e, &[slot(2, 8)]);
            e.register(slot(2, 0x70), |_, _| 0x8888u32.into_ret());
            let this = e.mem.alloc(0x1e0);
            e.mem.set_u32(this + 0x18, 0x5151);
            e.mem.set_u16(this + 0x1ac, 0x50);
            e.mem.set_u32(this + 0x1a4, 0x9000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_d100, grass_programs::create_maps(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let map_table = vtable(e, 2);
            e.register(NI_ALLOCATE_00AA13E0, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register_double(CONSTANT_MAP_CONSTRUCT_00B7E330, move |e, a| {
                e.mem.set_u32(a[0], map_table);
                a[0].into_ret()
            });
            noop(e, &[slot(2, 8)]);
            e.register(slot(2, 0x70), |_, _| 0x8888u32.into_ret());
            let this = e.mem.alloc(0x1e0);
            e.mem.set_u32(this + 0x18, 0x5151);
            e.mem.set_u16(this + 0x1ac, 0x50);
            e.mem.set_u32(this + 0x1a4, 0x9000);
            let _vertex = e.mem.u32(this + 0x34);
            let _pixel = e.mem.u32(this + 0x30);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_d100, grass_programs::create_maps(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(NI_ALLOCATE_00AA13E0, |_, _| Ret::default());
            e.map(0, 0x1000);
            let table = vtable(e, 3);
            e.mem.set_u32(0, table);
            noop(e, &[slot(3, 8), slot(3, 0x70)]);
            let this = e.mem.alloc(0x1e0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn reload() {
    Diff::new(entry!(0x00ba_c8b0, grass_programs::reload(Ptr)))
        .with(check)
        .setup(|e, _| {
            pass_rig(e);
            e.map(0x011f_9000, 0x1000);
            e.map(0x0120_0000, 0x1000);
            e.register(RENDERER_QUERY_004DC060, |_, _| 2u32.into_ret());
            e.set_global(FOG_SWITCH_011F941E, 1u8);
            e.set_global(TEXTURE_011F9534, 0x0e77_0000u32);
            e.set_global(SHADOW_FILTER_RESULT_011F948C, 1u32);
            e.set_global(STATE_VALUE_01200458, 0.5f32);
            let this = e.mem.alloc(0x1e0);
            for index in 0..0x2cu32 {
                let pass = e.mem.alloc(0x70);
                e.mem.set_u32(this + 0x6c + 4 * index, pass);
            }
            for offset in (0x128u32..0x1a4).step_by(4) {
                let shader = object(e, 1);
                e.mem.set_u32(this + offset, shader);
            }
            let mut slots = vec![0u32; 0x50];
            slots[0x13c / 4] = 0x0e60_013c;
            e.put_vtable(0x0e61_0000, &slots);
            e.mem.set_u32(this, 0x0e61_0000);
            e.register(0x0e60_013c, |_, _| Ret::default());
            args![this].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn construct() {
    for model in [1i32, 2] {
        Diff::new(entry!(0x00ba_cd00, grass_programs::construct(Ptr, Ptr) -> Ptr))
            .with(check)
            .setup(move |e, _| {
                rig(e);
                e.map(0x011f_9000, 0x1000);
                e.map(0x0120_0000, 0x1000);
                e.mem.set_i32(0x011f_91c0, model);
                e.map(0x011a_9000, 0x1000);
                for i in 0..4 {
                    e.mem.set_u32(0x011a_9bd0 + 4 * i, 0x17 + i);
                }
                vec![e.mem.alloc(0x1e0), object(e, 0)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn create() {
    Diff::new(entry!(0x00ba_cf00, grass_programs::create() -> Ptr))
        .with(check)
        .setup(move |e, _| {
            super::beam::creator(e, 0x00ba_cd00, &[]);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn load() {
    for (model, switch, multisampling, shader30, query) in [
        (1i32, 0, 0, 0, 1u32),
        (2, 1, 1, 1, 2),
        (2, 0, 0, 0, 5),
        (2, 0, 1, 0, 5),
        (3, 0, 0, 1, 6),
        (3, 0, 1, 1, 6),
        (3, 1, 1, 1, 6),
    ] {
        Diff::new(entry!(0x00ba_afc0, grass_programs::load(Ptr)))
            .with(check)
            .setup(move |e, _| {
                loader_rig(e);
                e.map(0x011f_9000, 0x1000);
                e.mem.set_i32(0x011f_91c0, model);
                e.mem.set_u8(0x011f_948b, switch);
                e.mem.set_u8(0x011f_9421, multisampling);
                e.mem.set_u8(0x011f_94a4, shader30);
                e.mem.set_u8(0x011f_948a, shader30);
                e.register(0x00b4_f380, |_, _| 0x0e55_0000u32.into_ret());
                e.register_double(0x004d_c060, move |_, _| query.into_ret());
                vec![e.mem.alloc(0x1e0)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn setup_pass() {
    for (query, stages) in [(1u32, 0u32), (2, 0), (5, 1)] {
        Diff::new(entry!(0x00ba_c160, grass_programs::setup_pass(Ptr)))
            .with(check)
            .setup(move |e, _| {
                pass_rig(e);
                e.map(0x011f_9000, 0x1000);
                e.map(0x0120_0000, 0x1000);
                e.register_double(RENDERER_QUERY_004DC060, move |_, _| query.into_ret());
                e.set_global(FOG_SWITCH_011F941E, 1u8);
                e.set_global(TEXTURE_011F9534, 0x0e77_0000u32);
                e.set_global(SHADOW_FILTER_RESULT_011F948C, 1u32);
                e.set_global(STATE_VALUE_01200458, 0.5f32);
                let tls = e.tls();
                e.mem.set_u32(tls + 0x2b4, 3);
                let this = e.mem.alloc(0x1e0);
                let _passes: Vec<u32> = (0..0x2cu32)
                    .map(|index| {
                        let pass = e.mem.alloc(0x70);
                        e.mem.set_u32(pass + 0x18, stages);
                        e.mem.set_u32(this + 0x6c + 4 * index, pass);
                        pass
                    })
                    .collect();
                for offset in (0x128u32..0x1a4).step_by(4) {
                    let shader = object(e, 1);
                    e.mem.set_u32(this + offset, shader);
                }
                vec![this]
            })
            .run()
            .assert_same();
    }
}
