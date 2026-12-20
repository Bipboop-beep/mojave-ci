const TLS_CONTEXT: u32 = 0x2b4;
const FLOATS_011FF458: u32 = 0x011f_f458;
use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{water_programs, SHADER};

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const STAGE_DELETE_00E7ECD0: u32 = 0x00e7_ecd0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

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

const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;

const BS_SHADER_DESTRUCT: u32 = 0x00be_0f10;

const CALL_00BE0870: u32 = 0x00be_0870;

const DEFAULT_WORDS_011A9BD0: u32 = 0x011a_9bd0;

const ENTRIES_011FF4AC: u32 = 0x011f_f4ac;

fn noop(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register(*addr, |_, _| Ret::default());
    }
}

fn map_globals(e: &mut Engine) {
    for page in [
        0x0101_2000u32,
        0x0102_0000,
        0x0109_9000,
        0x011a_9000,
        0x011f_4000,
        0x011f_9000,
        0x011f_a000,
        0x011f_f000,
        0x0126_f000,
    ] {
        e.map(page, 0x1000);
    }
    for (i, word) in [0x10u32, 0x11, 0x12, 0x13].iter().enumerate() {
        e.set_global(DEFAULT_WORDS_011A9BD0 + 4 * i as u32, *word);
    }
}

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
        let macro_words = if pixel { 18 } else { 8 };
        for index in 0..macro_words {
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

const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;

const SET_VERTEX_SHADER_00B79950: u32 = 0x00b7_9950;

const SET_PIXEL_SHADER_00B80600: u32 = 0x00b8_0600;

const SET_BLEND_00B80040: u32 = 0x00b8_0040;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00b8_24b0, water_programs::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            map_globals(e);
            noop(e, &[VECTOR_DESTRUCT, BS_SHADER_DESTRUCT]);
            let this = e.mem.alloc(0x250);
            let first = object(e, 1);
            e.mem.set_u32(this + 0x194, first);
            let pass = e.mem.alloc(0x70);
            e.mem.set_u32(pass + 0x64, 1);
            e.mem.set_u32(this + 0x6c + 4 * 0x49, pass);
            let member = object(e, 2);
            e.mem.set_u32(this + 0x240, member);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup() {
    Diff::new(entry!(0x00b8_61d0, water_programs::setup(Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            rig(e);
            map_globals(e);
            e.register(CALL_00BE0870, |_, _| 1u32.into_ret());
            let this = e.mem.alloc(0x250);
            let texture = object(e, 1);
            e.mem.set_u32(this + 0x1a0 + 4 * 0x25, texture);
            let entry = object(e, 1);
            e.set_global(ENTRIES_011FF4AC + 0x14, entry);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn create_maps() {
    Diff::new(entry!(0x00b8_6f20, water_programs::create_maps(Ptr)))
        .with(check)
        .setup(|e, _| {
            const MAP_SLOTS: u32 = 0x0e30_0000;
            const MAP_VTABLE: u32 = 0x0e31_0000;
            rig(e);
            map_globals(e);
            let targets: Vec<u32> = (0..0x20u32).map(|i| MAP_SLOTS + 4 * i).collect();
            e.put_vtable(MAP_VTABLE, &targets);
            e.register(NI_ALLOCATE_00AA13E0, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(CONSTANT_MAP_CONSTRUCT_00B7E330, |e, a| {
                e.mem.set_u32(a[0], MAP_VTABLE);
                a[0].into_ret()
            });
            noop(e, &[MAP_SLOTS + 8, MAP_SLOTS + 0x68]);
            e.register(MAP_SLOTS + 0x70, |e, _| {
                let entry = e.mem.alloc(8);
                e.mem.set_u32(entry, REFERENCE_VTABLE);
                entry.into_ret()
            });
            let tls = e.tls();
            e.mem.set_u32(tls + 0x2b4, 4);
            let this = e.mem.alloc(0x250);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn reload() {
    Diff::new(entry!(0x00b8_61c0, water_programs::reload(Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            pass_rig(e);
            e.map(0x011f_9000, 0x1000);
            e.map(0x011f_f000, 0x1000);
            e.set_global::<i32>(SHADER_MODEL_011F91C0, 5);
            e.register(FORMAT_00406D00, |e, a| {
                e.mem.set_u32(a[0], a[2]);
                Ret::default()
            });
            e.register(SET_BLEND_00B80040, |_, _| Ret::default());
            e.register(SET_VERTEX_SHADER_00B79950, |_, _| Ret::default());
            e.register(SET_PIXEL_SHADER_00B80600, |_, _| Ret::default());
            let this = e.mem.alloc(0x250);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn create() {
    Diff::new(entry!(0x00b8_6de0, water_programs::create() ->Ptr))
        .with(check)
        .setup(move |e, _| {
            super::beam::creator(e, 0x00b8_6bd0, &[0x00b8_27c0, 0x00b8_3dd0]);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn construct() {
    for model in [1i32, 2] {
        Diff::new(entry!(0x00b8_6bd0, water_programs::construct(Ptr) ->Ptr))
            .with(check)
            .setup(move |e, _| {
                rig(e);
                e.map(0x011f_9000, 0x1000);
                e.map(0x011f_f000, 0x1000);
                e.mem.write(0x011f_f100, &[0xee; 0x20]);
                e.mem.write(FLOATS_011FF458, &[0xee; 0x10]);
                e.set_global::<i32>(SHADER_MODEL_011F91C0, model);
                let this = e.mem.alloc(0x250);
                e.mem.write(this, &[0xcc; 0x250]);

                vec![this]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn load() {
    for model in [1i32, 2] {
        Diff::new(entry!(0x00b8_27c0, water_programs::load(Ptr)))
            .with(check)
            .setup(move |e, _| {
                loader_rig(e);
                e.map(0x011f_9000, 0x1000);
                e.set_global::<i32>(SHADER_MODEL_011F91C0, model);
                let tls = e.tls();
                e.mem.set_u32(tls + TLS_CONTEXT, 0x33);
                e.register(FORMAT_00406D00, |e, a| {
                    e.mem.set_u32(a[0], a[2]);
                    if a[1] == 0x100 {
                        e.mem.set_u32(a[0] + 4, 0x5eed);
                    }
                    Ret::default()
                });
                let this = e.mem.alloc(0x240);

                vec![this]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn load_passes() {
    for existing in [None, Some(0x70u32)] {
        Diff::new(entry!(0x00b8_3dd0, water_programs::load_passes(Ptr) ->bool))
            .with(check)
            .setup(move |e, _| {
                pass_rig(e);
                e.register(SET_BLEND_00B80040, |_, _| Ret::default());
                e.register(SET_VERTEX_SHADER_00B79950, |_, _| Ret::default());
                e.register(SET_PIXEL_SHADER_00B80600, |_, _| Ret::default());
                e.map(0x011f_f000, 0x1000);
                let this = e.mem.alloc(0x250);
                for offset in (0x194u32..=0x234).step_by(4) {
                    let shader = object(e, 1);
                    e.mem.set_u32(this + offset, shader);
                }
                if let Some(offset) = existing {
                    let pass = e.mem.alloc(0x70);
                    e.mem.set_u32(this + offset, pass);
                }

                vec![this]
            })
            .run()
            .assert_same();
    }
}
