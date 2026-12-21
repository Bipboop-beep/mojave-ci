use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{fog_stages, SHADER};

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

const SHADER_CALL_00BE0870: u32 = 0x00be_0870;

const THIRD_PASS_ENABLED_011AD80E: u32 = 0x011a_d80e;

fn shader(e: &mut Engine) -> (u32, [u32; 4]) {
    let this = e.mem.alloc(0x90);
    let mut shaders = [0u32; 4];
    for (index, offset) in [0x78u32, 0x7c, 0x80, 0x84].iter().enumerate() {
        shaders[index] = object(e, 1);
        e.mem.set_u32(this + offset, shaders[index]);
    }
    (this, shaders)
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
}
#[test]
fn stop() {
    Diff::new(entry!(0x00bc_5450, fog_stages::stop(Ptr) -> u8))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(SHADER_CALL_00BE0870, |_, _| 0x1234_5602u32.into_ret());
            let this = e.mem.alloc(0x88);
            let pass = e.mem.alloc(0x70);
            e.mem.set_u32(pass + 0x64, 1);
            let shader = object(e, 1);
            e.mem.set_u32(this + 0x70, pass);
            e.mem.set_u32(this + 0x80, shader);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup() {
    Diff::new(entry!(0x00bc_5510, fog_stages::setup(Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            pass_rig(e);
            e.map(0x011a_d000, 0x1000);
            e.set_global::<u8>(THIRD_PASS_ENABLED_011AD80E, 1);
            let (this, _) = shader(e);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_5510, fog_stages::setup(Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            pass_rig(e);
            e.map(0x011a_d000, 0x1000);
            let (this, _) = shader(e);
            let pass = e.mem.alloc(0x70);
            e.mem.set_u32(this + 0x6c, pass);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
