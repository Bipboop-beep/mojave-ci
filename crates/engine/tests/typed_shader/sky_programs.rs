const SUN_VALUE_011FF8AC: u32 = 0x011f_f8ac;

const SI_VALUE_011FF8B0: u32 = 0x011f_f8b0;

const VERTEX_PROFILE: u32 = 0x0f40_0000;

const PIXEL_PROFILE: u32 = 0x0f40_0010;

use super::branch::vobject;
use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{sky_programs, SHADER};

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

const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;

const BS_SHADER_DESTRUCT: u32 = 0x00be_0f10;

const CALL_00BE0870: u32 = 0x00be_0870;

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

const NI_ALLOCATE: u32 = 0x00aa_13e0;

const COLOR_011A9BD0: u32 = 0x011a_9bd0;

const VERTEX_PROFILE_00B4F3E0: u32 = 0x00b4_f3e0;

const SKY_PIXEL_PROFILE_00B4F380: u32 = 0x00b4_f380;

const GCVT: u32 = 0x00ec_dd16;

const MINUS_ONE_01012054: u32 = 0x0101_2054;

const NEAR_ONE_010AFF54: u32 = 0x010a_ff54;

const RADIUS_01013974: u32 = 0x0101_3974;

const ARRAY_CONSTRUCT_00401050: u32 = 0x0040_1050;

const NI_TRI_SHAPE_CONSTRUCT: u32 = 0x00a7_4410;

const SHADER_DATA_CONSTRUCT: u32 = 0x00ba_f3c0;

const SHADER_DATA_CONVERT: u32 = 0x00bb_0180;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00b8_8670, sky_programs::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            noop(e, &[VECTOR_DESTRUCT, BS_SHADER_DESTRUCT]);
            let this = e.mem.alloc(0xf0);
            let pass = e.mem.alloc(0x70);
            e.mem.set_u32(pass + 0x64, 1);
            e.mem.set_u32(this + 0x6c + 4 * 10, pass);
            let shader = object(e, 1);
            e.mem.set_u32(this + 0xc4 + 4 * 7, shader);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn bind() {
    Diff::new(entry!(0x00b8_9970, sky_programs::bind(Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(CALL_00BE0870, |_, _| 1u32.into_ret());
            let this = e.mem.alloc(0xf0);
            let pass = e.mem.alloc(0x70);
            e.mem.set_u32(pass + 0x64, 1);
            e.mem.set_u32(this + 0x6c, pass);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup() {
    Diff::new(entry!(0x00b8_84b0, sky_programs::setup(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let this = vobject(e, 0xe4, &[]);
            for index in 0..0xb {
                e.mem.set_u32(this + 0x6c + 4 * index, 0x100 + index);
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn reload() {
    Diff::new(entry!(0x00b8_9960, sky_programs::reload(Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            pass_rig(e);
            e.register(VERTEX_PROFILE_00B4F3E0, |_, _| 0x0f40_0000u32.into_ret());
            e.register(SKY_PIXEL_PROFILE_00B4F380, |_, _| 0x0f40_0010u32.into_ret());
            e.register(GCVT, |_, _| Ret::default());
            e.map(0x011f_f000, 0x1000);
            let this = e.mem.alloc(0xe4);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn create_maps() {
    Diff::new(entry!(0x00b8_99a0, sky_programs::create_maps(u32)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            for page in [0x0101_2000u32, 0x0101_3000, 0x010a_f000, 0x011a_9000] {
                e.map(page, 0x1000);
            }
            e.set_global(MINUS_ONE_01012054, -1.0f32);
            e.set_global(NEAR_ONE_010AFF54, 0.999_999f32);
            e.set_global(RADIUS_01013974, 1000.0f32);
            for word in 0..4u32 {
                e.set_global(COLOR_011A9BD0 + 4 * word, 0x30 + word);
            }
            e.register(ARRAY_CONSTRUCT_00401050, |_, _| Ret::default());
            e.register(NI_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(NI_TRI_SHAPE_CONSTRUCT, |e, a| {
                let bound = e.mem.alloc(0x20);
                e.mem.set_u32(a[0], REFERENCE_VTABLE);
                e.mem.set_u32(a[0] + 0xb8, bound);
                a[0].into_ret()
            });
            e.register(SHADER_DATA_CONSTRUCT, |_, _| Ret::default());
            e.register(SHADER_DATA_CONVERT, |e, a| {
                assert_eq!((e.mem.u32(a[0]), e.mem.u32(a[0] + 0x90)), (6, 4));
                Ret::default()
            });
            let old = object(e, 1);
            let slot = e.mem.alloc(4);
            e.mem.set_u32(slot, old);
            args![slot].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn create() {
    Diff::new(entry!(0x00b8_a390, sky_programs::create() ->Ptr))
        .with(check)
        .setup(move |e, _| {
            super::beam::creator(e, 0x00b8_a1f0, &[0x00b8_74f0, 0x00b8_87c0]);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn construct() {
    Diff::new(entry!(0x00b8_a1f0, sky_programs::construct(Ptr) ->Ptr))
        .with(check)
        .setup(move |e, _| {
            rig(e);
            e.map(0x011a_9000, 0x1000);
            e.map(0x011f_f000, 0x1000);
            for word in 0..4u32 {
                e.set_global::<u32>(COLOR_011A9BD0 + 4 * word, 0x30 + word);
            }
            let this = e.mem.alloc(0xe4);

            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn load() {
    Diff::new(entry!(0x00b8_74f0, sky_programs::load(Ptr)))
        .with(check)
        .setup(move |e, _| {
            loader_rig(e);
            e.register(VERTEX_PROFILE_00B4F3E0, |_, _| VERTEX_PROFILE.into_ret());
            e.register(SKY_PIXEL_PROFILE_00B4F380, |_, a| {
                assert_eq!(a[0], 0);
                PIXEL_PROFILE.into_ret()
            });
            e.register(GCVT, |e, a| {
                let value = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
                assert_eq!(a[2], 0xc);
                e.mem.set_u32(
                    a[3],
                    u32::from_ne_bytes(engine_core::x87::fistp_chop(value).to_ne_bytes()),
                );
                Ret::default()
            });
            e.map(0x011f_f000, 0x1000);
            e.set_global::<f32>(SUN_VALUE_011FF8AC, 3.0);
            e.set_global::<f32>(SI_VALUE_011FF8B0, 5.0);
            let this = e.mem.alloc(0xe4);

            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn load_passes() {
    Diff::new(entry!(0x00b8_87c0, sky_programs::load_passes(Ptr) ->bool))
        .with(check)
        .setup(move |e, _| {
            pass_rig(e);
            let this = e.mem.alloc(0xe4);
            for offset in (0x98u32..=0xe0).step_by(4) {
                let shader = object(e, 1);
                e.mem.set_u32(this + offset, shader);
            }

            let kept = e.mem.alloc(0x70);
            e.mem.set_u32(this + 0x88, kept);

            vec![this]
        })
        .run()
        .assert_same();
}
