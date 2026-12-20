use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{pass_reset, SHADER};

const OBJECTS_011FDD88: u32 = 0x011f_dd88;

const OBJECTS_011FDD88_BYTES: u32 = 0x270;

const OBJECTS_011FDA48: u32 = 0x011f_da48;

const OBJECTS_011FDA48_BYTES: u32 = 0x340;

const TAIL_00E814B0: u32 = 0x00e8_14b0;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
}
#[test]
fn reset() {
    Diff::new(entry!(0x00b7_1b90, pass_reset::reset(Ptr)))
        .with(check)
        .setup(|e, _| {
            e.map(0x011f_d000, 0x1000);
            e.put_vtable(0x0f00_1000, &[0x0f00_0000; 0x29]);
            e.mem.set_u32(0x0f00_1088, 0x0f00_0088);
            e.mem.set_u32(0x0f00_10a0, 0x0f00_00a0);
            e.register(0x0f00_0088, |_, _| Ret::default());
            e.register(0x0f00_00a0, |_, _| Ret::default());
            e.register(TAIL_00E814B0, |_, _| Ret::default());
            let a = e.mem.alloc(4);
            let b = e.mem.alloc(4);
            e.mem.set_u32(a, 0x0f00_1000);
            e.mem.set_u32(b, 0x0f00_1000);
            e.set_global(OBJECTS_011FDD88, a);
            e.set_global(OBJECTS_011FDD88 + OBJECTS_011FDD88_BYTES - 4, b);
            e.set_global(OBJECTS_011FDA48, b);
            e.set_global(OBJECTS_011FDA48 + OBJECTS_011FDA48_BYTES - 4, a);
            let this = e.mem.alloc(0x30);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_1b90, pass_reset::reset(Ptr)))
        .with(check)
        .setup(|e, _| {
            e.map(0x011f_d000, 0x1000);
            e.put_vtable(0x0f00_1000, &[0x0f00_0000; 0x29]);
            e.mem.set_u32(0x0f00_1088, 0x0f00_0088);
            e.mem.set_u32(0x0f00_10a0, 0x0f00_00a0);
            e.register(0x0f00_0088, |_, _| Ret::default());
            e.register(0x0f00_00a0, |_, _| Ret::default());
            e.register(TAIL_00E814B0, |_, _| Ret::default());
            let a = e.mem.alloc(4);
            let b = e.mem.alloc(4);
            e.mem.set_u32(a, 0x0f00_1000);
            e.mem.set_u32(b, 0x0f00_1000);
            e.set_global(OBJECTS_011FDD88, a);
            e.set_global(OBJECTS_011FDD88 + OBJECTS_011FDD88_BYTES - 4, b);
            e.set_global(OBJECTS_011FDA48, b);
            e.set_global(OBJECTS_011FDA48 + OBJECTS_011FDA48_BYTES - 4, a);
            let this = e.mem.alloc(0x30);
            e.mem.set_u32(this + 0x28, 1);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
