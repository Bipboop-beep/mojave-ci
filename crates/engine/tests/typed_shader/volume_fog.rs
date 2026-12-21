use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{volume_fog, SHADER};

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
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
}
#[test]
fn reset() {
    Diff::new(entry!(0x00bc_5320, volume_fog::reset(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(VECTOR_DESTRUCT, |_, _| Ret::default());
            e.register(BS_SHADER_DESTRUCT, |_, _| Ret::default());
            let this = e.mem.alloc(0xa8);
            let last = object(e, 1);
            let kept = object(e, 2);
            e.mem.set_u32(this + 0x78, last);
            e.mem.set_u32(this + 0x84, kept);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn construct() {
    Diff::new(entry!(0x00bc_58a0,volume_fog::construct(Ptr)->Ptr))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let this = e.mem.alloc(0xa8);
            e.mem.write(this, &[0xcc; 0xa8]);
            vec![this]
        })
        .run()
        .assert_same();
}
#[test]
fn create() {
    Diff::new(entry!(0x00bc_59b0,volume_fog::create()->Ptr))
        .with(check)
        .setup(|e, _| {
            super::beam::creator(e, 0x00bc_58a0, &[]);
            vec![]
        })
        .run()
        .assert_same();
}
