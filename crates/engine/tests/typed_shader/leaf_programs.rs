use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{leaf_programs, SHADER};

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const STAGE_DELETE_00E7ECD0: u32 = 0x00e7_ecd0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const MEMSET: u32 = 0x00ec_61c0;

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

const FLOATS_01200638: u32 = 0x0120_0638;

fn object(e: &mut Engine, count: u32) -> u32 {
    let object = e.mem.alloc(0x70);
    e.mem.set_u32(object, REFERENCE_VTABLE);
    e.mem.set_u32(object + 4, count);
    object
}

const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;

const BS_SHADER_DESTRUCT: u32 = 0x00be_0f10;

fn noop(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register(*addr, |_, _| Ret::default());
    }
}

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

const RELEASE_RENDER_STATES_00E7F6B0: u32 = 0x00e7_f6b0;

const DIFFUSE_VALUE_010231A8: u32 = 0x0102_31a8;

const SCALE_01200608: u32 = 0x0120_0608;

const SCALE_0120060C: u32 = 0x0120_060c;

const MEMCPY: u32 = 0x00ec_44d0;

const GET_FOG_PROPERTY: u32 = 0x00b5_5520;

const EYE_011FA2A0: u32 = 0x011f_a2a0;

const CRT_SQRT_00EC6040: u32 = 0x00ec_6040;

const GET_NUMBER_OF_ACTIVE_LIGHTS: u32 = 0x00b7_0790;

const PASS_SET_VERTEX_SHADER_00B79950: u32 = 0x00b7_9950;

const PASS_SET_PIXEL_SHADER_00B80600: u32 = 0x00b8_0600;

struct Leaf {
    this: u32,
    positioned: u32,
    instance: u32,
    widening: u32,
}

fn leaf_rig(e: &mut Engine) -> Leaf {
    rig(e);
    for page in [0x0102_3000u32, 0x011f_9000, 0x011f_a000, 0x0120_0000] {
        e.map(page, 0x1000);
    }
    for target in [
        MEMCPY,
        SET_RENDER_STATE_00E7F430,
        PASS_SET_VERTEX_SHADER_00B79950,
        PASS_SET_PIXEL_SHADER_00B80600,
    ] {
        e.register(target, |_, _| Ret::default());
    }
    e.register(NEW_RENDER_STATES_00E7F5D0, |_, _| 0x0e5f_0000u32.into_ret());
    e.register(CRT_SQRT_00EC6040, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
        ..Ret::default()
    });
    let fog = e.mem.alloc(0x70);
    for (offset, value) in [
        (0x20u32, 0.25f32),
        (0x24, 0.5),
        (0x28, 0.75),
        (0x2c, 100.0),
        (0x30, 600.0),
    ] {
        e.mem.set_f32(fog + offset, value);
    }
    e.register_double(GET_FOG_PROPERTY, move |_, _| fog.into_ret());
    let data = e.mem.alloc(0x20);
    for (offset, value) in [
        (0xcu32, 1.0f32),
        (0x10, 2.0),
        (0x14, 3.0),
        (0x18, 4.0),
        (0x1c, 5.0),
    ] {
        e.mem.set_f32(data + offset, value);
    }
    let leaf = vobject(
        e,
        0x20,
        &[(0x100, 0x0e10_0000), (0xfc, data), (0xb4, 0xb4b4)],
    );
    e.mem.set_u32(leaf + 0x1c, 6);
    let instance = e.mem.alloc(0x10);
    e.mem.set_u32(instance, 0x1234);
    e.mem.set_u32(instance + 0xc, leaf);
    let positioned = e.mem.alloc(0xa0);
    e.mem.set_f32(positioned + 0x8c, 10.31);
    e.mem.set_f32(positioned + 0x90, 20.0);
    e.mem.set_f32(positioned + 0x94, 20.0);
    e.set_global(EYE_011FA2A0, 0.0f32);
    let widening = e.mem.alloc(0x10);
    let this = vobject(e, 0x38c, &[]);
    let target = vobject(e, 0x10, &[]);
    e.mem.set_u32(this + 0x1c, target);
    for offset in (0x36cu32..=0x380).step_by(4) {
        let shader = object(e, 1);
        e.mem.set_u32(this + offset, shader);
    }
    let stage = e.mem.alloc(0x70);
    e.mem.set_u32(stage + 0x60, 1);
    let stages = e.mem.alloc(4);
    e.mem.set_u32(stages, stage);
    let pass = e.mem.alloc(0x70);
    e.mem.set_u32(pass + 0x24, stages);
    e.mem.set_u32(this + 0x384, pass);
    e.set_global(SCALE_01200608, 0.5f32);
    e.set_global(SCALE_0120060C, 2.0f32);
    e.set_global(DIFFUSE_VALUE_010231A8, 0.4f32);
    Leaf {
        this,
        positioned,
        instance,
        widening,
    }
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::draw::DRAW)
}
#[test]
fn construct() {
    Diff::new(entry!(0x00bb_2a00, leaf_programs::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(MEMSET, |_, a| a[0].into_ret());
            e.map(0x0120_0000, 0x1000);
            e.mem.write(FLOATS_01200638, &[0xff; 0x40]);
            let this = e.mem.alloc(0x390);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00bb_1c10, leaf_programs::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            noop(e, &[VECTOR_DESTRUCT, BS_SHADER_DESTRUCT]);
            let this = e.mem.alloc(0x38c);
            let shader = object(e, 1);
            e.mem.set_u32(this + 0x380, shader);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn bind() {
    Diff::new(
        entry!(0x00bb_2580, leaf_programs::bind(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32),
    )
    .with(check)
    .setup(|e, _| {
        let leaf = leaf_rig(e);
        e.register(GET_NUMBER_OF_ACTIVE_LIGHTS, |_, _| 0u32.into_ret());
        e.map(0x0126_f000, 0x1000);
        let args = args![
            leaf.this,
            leaf.positioned,
            0u32,
            0u32,
            leaf.instance,
            0u32,
            0u32,
            leaf.widening
        ];
        args.to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn reload() {
    Diff::new(entry!(0x00bb_2be0, leaf_programs::reload(Ptr)))
        .with(check)
        .setup(|e, _| {
            pass_rig(e);
            e.register(RELEASE_RENDER_STATES_00E7F6B0, |_, _| Ret::default());
            let this = vobject(e, 0x38c, &[]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}

use super::branch::vobject;

#[test]
fn create() {
    Diff::new(entry!(0x00bb_2c00, leaf_programs::create() -> Ptr))
        .with(check)
        .setup(move |e, _| {
            super::beam::creator(e, 0x00bb_2a00, &[0x00bb_1d40]);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn load_passes() {
    Diff::new(entry!(0x00bb_1d40, leaf_programs::load_passes(Ptr)))
        .with(check)
        .setup(move |e, _| {
            pass_rig(e);
            noop(e, &[0x00e7_f6b0]);
            let this = e.mem.alloc(0x38c);
            for o in [0x370, 0x378, 0x380] {
                let shader = object(e, 1);
                e.mem.set_u32(this + o, shader);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn update_pipeline() {
    Diff::new(entry!(
        0x00bb_1f60,
        leaf_programs::update_pipeline(Ptr, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(check)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 6, 9])])
    .setup(|e, c| {
        let l = leaf_rig(e);
        let lights = c.word(0);
        e.register_double(GET_NUMBER_OF_ACTIVE_LIGHTS, move |_, _| lights.into_ret());
        match c.word(1) {
            0 => e.register(GET_FOG_PROPERTY, |_, _| Ret::default()),
            1 => e.mem.set_f32(l.widening + 0xc, 80.0),
            2 => e.mem.set_f32(l.positioned + 0x8c, 110.0),
            _ => {}
        }
        let mode = c.word(2);
        e.mem.set_u32(0x011f_91b8, mode);
        e.mem.set_u8(0x011f_91a7, u8::from(mode != 0));
        e.mem.set_u8(0x011f_941c, u8::from(mode == 6));
        vec![l.this, l.positioned, 0, 0, l.instance, 0, 0, l.widening]
    })
    .run()
    .assert_same();
}

#[test]
fn create_maps() {
    for dimmer in [0u8, 1] {
        Diff::new(entry!(0x00bb_2d10, leaf_programs::create_maps(Ptr)))
            .with(check)
            .setup(move |e, _| {
                rig(e);
                e.map(0x011f_9000, 0x1000);
                e.map(0x0120_0000, 0x1000);
                e.mem.set_u8(0x011f_941e, dimmer);
                let targets: Vec<_> = (0..32).map(|i| 0x0e30_0000 + 4 * i).collect();
                e.put_vtable(0x0e31_0000, &targets);
                e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
                e.register(0x00b7_e330, |e, a| {
                    e.mem.set_u32(a[0], 0x0e31_0000);
                    a[0].into_ret()
                });
                noop(e, &[0x0e30_0008, 0x00bb_2f50]);
                vec![e.mem.alloc(0x38c)]
            })
            .run()
            .assert_same();
    }
}
