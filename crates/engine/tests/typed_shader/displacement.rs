use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{displacement, SHADER};

const EFFECT_CONSTRUCT_00BA4080: u32 = 0x00ba_4080;

const ARRAY_SET_SIZE_00A90180: u32 = 0x00a9_0180;

const FLAG_011F4AC0: u32 = 0x011f_4ac0;

const CONSTANT_0101E2BC: u32 = 0x0101_e2bc;

const CONSTANT_01018180: u32 = 0x0101_8180;

const CONSTANT_010231A4: u32 = 0x0102_31a4;

const CONSTANT_01013EA4: u32 = 0x0101_3ea4;

const CONSTANT_010231A8: u32 = 0x0102_31a8;

const CONSTANT_010181BC: u32 = 0x0101_81bc;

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

const ARRAY_SET_AT_00BA3AA0: u32 = 0x00ba_3aa0;

const EFFECT_DESTRUCT_00BA3D30: u32 = 0x00ba_3d30;

const SIZE_ARRAYS_00BA3F90: u32 = 0x00ba_3f90;

const PARAM_CONSTRUCT_00B8A9E0: u32 = 0x00b8_a9e0;

const PARAM_INIT_CONSTANT_MAP_00B8AB10: u32 = 0x00b8_ab10;

const PARAM_SET_UP_00B8A7C0: u32 = 0x00b8_a7c0;

const SET_EFFECT_00BA3C70: u32 = 0x00ba_3c70;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn construct() {
    Diff::new(entry!(0x00ba_02f0, displacement::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.register(EFFECT_CONSTRUCT_00BA4080, |_, a| a[0].into_ret());
            e.register(ARRAY_SET_SIZE_00A90180, |_, a| a[0].into_ret());
            for page in [
                0x0101_e000u32,
                0x0101_8000,
                0x0102_3000,
                0x0101_3000,
                0x011f_f000,
                0x0120_0000,
                0x011f_4000,
            ] {
                e.map(page, 0x1000);
            }
            let constants = [
                (CONSTANT_0101E2BC, 0.1f32.to_bits()),
                (CONSTANT_01018180, 0x7f80_0001),
                (CONSTANT_010231A4, 0.985f32.to_bits()),
                (CONSTANT_01013EA4, 0.01f32.to_bits()),
                (CONSTANT_010231A8, 0.4f32.to_bits()),
                (CONSTANT_010181BC, 0.05f32.to_bits()),
            ];
            for (address, bits) in constants {
                e.set_global(address, bits);
            }
            e.set_global(FLAG_011F4AC0, 7u8);
            let this = e.mem.alloc(0x74);
            e.mem.write(this, &[0xcc; 0x74]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00ba_0400, displacement::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            for callee in [ARRAY_SET_AT_00BA3AA0, EFFECT_DESTRUCT_00BA3D30, 0x0e72_0000] {
                e.register(callee, |_, _| Ret::default());
            }
            e.put_vtable(0x0e73_0000, &[0x0e72_0000]);
            let this = e.mem.alloc(0x74);
            let list = e.mem.alloc(0x24);
            let param = e.mem.alloc(8);
            e.mem.set_u32(param, 0x0e73_0000);
            e.mem.set_u32(list + 4 * 8, param);
            e.mem.set_u32(this + 0x1c, list);
            let pointer = object(e, 1);
            e.mem.set_u32(this + 0x58, pointer);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup() {
    Diff::new(entry!(0x00ba_04c0, displacement::setup(Ptr, u32, u32)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.map(0x0e74_0000, 0x1000);
            let mut next = 0x0e74_0000u32;
            e.register_double(PARAM_CONSTRUCT_00B8A9E0, move |_, _| {
                next += 0x100;
                next.into_ret()
            });
            for callee in [
                SIZE_ARRAYS_00BA3F90,
                ARRAY_SET_SIZE_00A90180,
                PARAM_INIT_CONSTANT_MAP_00B8AB10,
                PARAM_SET_UP_00B8A7C0,
                ARRAY_SET_AT_00BA3AA0,
                SET_EFFECT_00BA3C70,
            ] {
                e.register(callee, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x74);
            let manager = e.mem.alloc(0x10);
            let effects = e.mem.alloc(0x1c8);
            for index in 0..9u32 {
                e.mem
                    .set_u32(effects + 0x1a4 + 4 * index, 0x0e75_0000 + index);
            }
            e.mem.set_u32(manager + 8, effects);
            args![this, manager, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
