use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{branch, SHADER};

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

const SHADER_BASE_CONSTRUCT_00B79B00: u32 = 0x00b7_9b00;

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

const SHADOW_LIGHT_SETUP_PASS_CONSTANTS: u32 = 0x00b7_b450;

const GCVT: u32 = 0x00ec_dd16;

const SPECULAR_VALUE_011ADBCC: u32 = 0x011a_dbcc;

const PIXEL_PROFILE_00B4F380: u32 = 0x00b4_f380;

const GET_PROPERTY: u32 = 0x00a5_9d30;

const PASSES_01202350: u32 = 0x0120_2350;

const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;

const BASE_DESTRUCT_00B79DE0: u32 = 0x00b7_9de0;

const CALL_00BE0870: u32 = 0x00be_0870;

const SLOTS: u32 = 0x0e00_0000;

const VTABLE: u32 = 0x0e80_0000;

fn vtable(e: &mut Engine) -> u32 {
    let targets: Vec<u32> = (0..0x60u32).map(|i| SLOTS + 4 * i).collect();
    e.put_vtable(VTABLE, &targets);
    VTABLE
}

fn noop(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register(*addr, |_, _| Ret::default());
    }
}

fn shader_with_pointers(e: &mut Engine) -> (u32, u32, u32, u32) {
    e.map(0x0120_2000, 0x1000);
    let this = e.mem.alloc(0x12c);
    let first = object(e, 1);
    let last = object(e, 2);
    e.mem.set_u32(this + 0x8c, first);
    e.mem.set_u32(this + 0x104 + 4 * 9, last);
    let pass = e.mem.alloc(0x70);
    e.mem.set_u32(pass + 0x64, 1);
    e.set_global(PASSES_01202350 + 4, pass);
    (this, first, last, pass)
}

const PASSES_END_012023C8: u32 = 0x0120_23c8;

const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::draw::DRAW)
        .goes_by_address(&[0x00b7_9de0, 0x00be_0870])
}
#[test]
fn construct() {
    Diff::new(entry!(0x00bd_44c0, branch::construct(Ptr, Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(SHADER_BASE_CONSTRUCT_00B79B00, |_, a| a[0].into_ret());
            let this = e.mem.alloc(0x12c);
            let declaration = object(e, 0);
            args![this, declaration].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup_constants() {
    Diff::new(entry!(0x00bd_3270, branch::setup_constants(Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(SHADOW_LIGHT_SETUP_PASS_CONSTANTS, |_, a| {
                (a[1] + 1).into_ret()
            });
            args![0x1000u32, 0x41u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn load_pixel() {
    Diff::new(entry!(0x00bd_3c60, branch::load_pixel(Ptr)))
        .with(check)
        .setup(|e, _| {
            loader_rig(e);
            e.map(0x011a_d000, 0x1000);
            e.set_global(SPECULAR_VALUE_011ADBCC, 0.5f32);
            e.register(GCVT, |e, a| {
                assert_eq!(f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32), 0.5);
                assert_eq!(a[2], 0xc);
                e.mem.set_u32(a[3], 0x2e30);
                a[3].into_ret()
            });
            e.register(PIXEL_PROFILE_00B4F380, |_, _| 0x0e55_0000u32.into_ret());
            let this = e.mem.alloc(0x12c);
            let old = object(e, 1);
            e.mem.set_u32(this + 0x104 + 4 * 9, old);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup_geometry() {
    Diff::new(entry!(0x00bd_3fc0, branch::setup_geometry(Ptr, Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let table = vtable(e);
            noop(e, &[SLOTS + 0x9c]);
            let property = e.mem.alloc(0x60);
            e.mem.set_u32(property, table);
            e.mem.set_u32(property + 0x1c, 0xa);
            e.register_double(GET_PROPERTY, move |_, a| {
                assert_eq!(a[1], 3);
                property.into_ret()
            });
            let geometry = e.mem.alloc(0x10);
            args![0u32, geometry].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_3fc0, branch::setup_geometry(Ptr, Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let table = vtable(e);
            noop(e, &[SLOTS + 0x9c]);
            let property = e.mem.alloc(0x60);
            e.mem.set_u32(property, table);
            e.register_double(GET_PROPERTY, move |_, a| {
                assert_eq!(a[1], 3);
                property.into_ret()
            });
            let geometry = e.mem.alloc(0x10);
            e.mem.set_u32(property + 0x1c, 9);
            e.map(0, 0x1000);
            e.mem.set_u32(0, table);
            args![0u32, geometry].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00bd_4570, branch::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            noop(e, &[VECTOR_DESTRUCT, BASE_DESTRUCT_00B79DE0]);
            let (this, _first, _last, _pass) = shader_with_pointers(e);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn reset() {
    Diff::new(entry!(0x00bd_46a0, branch::reset(Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            rig(e);
            noop(e, &[CALL_00BE0870]);
            let (this, _first, _, pass) = shader_with_pointers(e);
            e.mem.set_u32(pass + 0x64, 2);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn load() {
    Diff::new(entry!(0x00bd_3f80, branch::load(Ptr)))
        .with(check)
        .setup(|e, _| {
            e.map(0x011f_9000, 0x1000);
            let this = vobject(e, 8, &[]);
            e.set_global(SHADER_MODEL_011F91C0, 1i32);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_3f80, branch::load(Ptr)))
        .with(check)
        .setup(|e, _| {
            e.map(0x011f_9000, 0x1000);
            let this = vobject(e, 8, &[]);
            e.set_global(SHADER_MODEL_011F91C0, 2i32);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn load_table() {
    Diff::new(entry!(0x00bd_4000, branch::load_table(Ptr)))
        .with(check)
        .setup(|e, _| {
            e.map(0x0120_2000, 0x1000);
            let this = vobject(e, 8, &[]);
            e.set_global(PASSES_01202350, 5u32);
            e.set_global(PASSES_END_012023C8 - 4, 6u32);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}

pub(super) fn vobject(e: &mut Engine, size: u32, answers: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x400);
    for slot in (0..0x400).step_by(4) {
        let target = 0x4000_0000 + vtable + slot;
        e.mem.set_u32(vtable + slot, target);
        let answer = answers
            .iter()
            .find(|(s, _)| *s == slot)
            .map_or(0, |(_, word)| *word);
        e.register_double(target, move |_, _| answer.into_ret());
    }
    let object = e.mem.alloc(size.max(4));
    e.mem.set_u32(object, vtable);
    object
}

#[test]
fn load_vertex() {
    for model in [1i32, 2] {
        Diff::new(entry!(0x00bd_3280, branch::load_vertex(Ptr)))
            .with(check)
            .setup(move |e, _| {
                loader_rig(e);
                e.map(0x011f_9000, 0x1000);
                e.set_global(SHADER_MODEL_011F91C0, model);
                vec![e.mem.alloc(0x12c)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn create() {
    Diff::new(entry!(0x00bd_4750, branch::create() -> Ptr))
        .with(check)
        .setup(move |e, _| {
            super::beam::creator(e, 0x00bd_44c0, &[]);
            vec![]
        })
        .run()
        .assert_same();
}
