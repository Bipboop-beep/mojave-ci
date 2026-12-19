use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::havok::{melee_casters, HAVOK};
#[test]
fn reset_layer() {
    Diff::new(entry!(0x0062_6da0, melee_casters::reset_layer(Ptr)))
        .family(&HAVOK)
        .setup(|e, _| {
            e.map(0x0126_7000, 8192);
            e.register(0x00ec_7810, |_, a| (1u64 << a[2]).into_ret());
            vec![e.mem.alloc(4)]
        })
        .run()
        .assert_same();
}
#[test]
fn lookup() {
    Diff::new(entry!(0x0062_6dd0,melee_casters::lookup(u32,u8)->u32))
        .family(&HAVOK)
        .goes_by_address(&[0x0055_3300, 0x005d_be10, 0x0040_3e20])
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag, Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.map(0x011c_c000, 4096);
            if c.word(2) == 1 {
                e.mem.set_u32(0x011c_c2f8, 0x1000);
                e.mem.set_u32(0x011c_c2fc, 0x2000);
            }
            e.mem.set_f32(0x011c_c30c, 2.5);
            e.mem.set_u32(0x011c_c320, 0x7f80_0001);
            let block = if c.word(2) == 2 {
                0
            } else {
                e.mem.alloc(0x3b0)
            };
            e.register_double(0x0055_3300, move |_, _| block.into_ret());
            e.register(0x005d_be10, |_, _| 0x4123u32.into_ret());
            e.register(0x0040_3e20, |_, a| a[0].into_ret());
            e.register(0x0062_68b0, |_, a| a[0].into_ret());
            vec![c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}
fn release_setup(e: &mut Engine) {
    e.register(0x0062_6930, |_, _| Ret::default());
    e.register(0x0087_e9b0, |_, _| Ret::default());
}
#[test]
fn clear() {
    Diff::new(entry!(0x0062_6f10, melee_casters::clear()))
        .family(&HAVOK)
        .goes_by_address(&[0x0087_e9b0])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            release_setup(e);
            e.map(0x011c_c000, 4096);
            e.mem.set_u32(0x011c_c2f8, c.word(0) * 0x1000);
            e.mem.set_u32(0x011c_c2fc, c.word(1) * 0x2000);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn delete() {
    Diff::new(entry!(0x0062_6fa0,melee_casters::delete(Ptr,u32)->Ptr))
        .family(&HAVOK)
        .goes_by_address(&[0x0087_e9b0])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            release_setup(e);
            vec![e.mem.alloc(0x3b0), c.word(0)]
        })
        .run()
        .assert_same();
}
