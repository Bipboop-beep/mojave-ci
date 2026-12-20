use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{frond, SHADER};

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
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
}
#[test]
fn construct() {
    Diff::new(entry!(0x00bd_2b60, frond::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let this = e.mem.alloc(0xa8);
            e.mem.write(this, &[0xcc; 0xa8]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00bd_2c40, frond::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(VECTOR_DESTRUCT, |_, _| Ret::default());
            e.register(BS_SHADER_DESTRUCT, |_, _| Ret::default());
            let this = e.mem.alloc(0xa8);
            let shader = object(e, 1);
            e.mem.set_u32(this + 0x70, shader);
            let pass = e.mem.alloc(0x70);
            e.mem.set_u32(pass + 0x64, 1);
            e.mem.set_u32(this + 0x84, pass);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn load() {
    for model in [1i32, 2] {
        Diff::new(entry!(0x00bd_2730, frond::load(Ptr)))
            .with(check)
            .setup(move |e, _| {
                super::bolt::loader_rig(e);
                e.map(0x011f_9000, 0x1000);
                e.mem.set_i32(0x011f_91c0, model);
                e.mem.set_u32(0x011f_91bc, 7);
                vec![e.mem.alloc(0xa8)]
            })
            .run()
            .assert_same();
    }
}
#[test]
fn load_pass() {
    Diff::new(entry!(0x00bd_2d50, frond::load_pass(Ptr)))
        .with(check)
        .setup(|e, _| {
            super::beam::pass_rig(e);
            let this = e.mem.alloc(0xa8);
            for at in [0x6c, 0x7c] {
                let prog = object(e, 1);
                e.mem.set_u32(this + at, prog);
            }
            vec![this]
        })
        .run()
        .assert_same();
}
#[test]
fn create() {
    Diff::new(entry!(0x00bd_2e70,frond::create()->Ptr))
        .with(check)
        .setup(|e, _| {
            super::beam::creator(e, 0x00bd_2b60, &[0x00bd_2d50]);
            vec![]
        })
        .run()
        .assert_same();
}
