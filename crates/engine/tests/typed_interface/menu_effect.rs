use engine_core::{
    entry,
    typed::diff::{Diff, Input},
    Ptr,
};
use engine_typed::{
    cell_refs,
    interface::{menu_effect, INTERFACE},
};

#[test]
fn enable_preserves_adjacent_bytes() {
    Diff::new(entry!(0x0071_23a0, menu_effect::enable(Ptr, u8)))
        .family_with_doubles(&cell_refs::CELL_REFS)
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&INTERFACE)
        .inputs(&[
            Input::Of(&[0, 0x80, 0xff]),
            Input::Of(&[
                0,
                0x80,
                0xff,
                0x8000_0000,
                0x3f80_0001,
                0x7f80_1234,
                0xffc0_0001,
            ]),
        ])
        .setup(|e, c| {
            let effect = e.mem.alloc(0x64);
            e.mem.set_u32(effect + 0x60, 0xaabb_cc00 | c.word(0));
            e.mem.set_u32(effect + 0x5c, 0x1234_5678);

            let manager = e.mem.alloc(12);
            let slots = e.mem.alloc(64);
            e.mem.set_u32(manager + 8, slots);
            e.mem.set_u32(slots + 60, effect);
            vec![manager, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn set_flag_preserves_adjacent_bytes() {
    Diff::new(entry!(0x0071_23d0, menu_effect::set_flag(Ptr, u8)))
        .inputs(&[
            Input::Of(&[0, 0x80, 0xff]),
            Input::Of(&[
                0,
                0x80,
                0xff,
                0x8000_0000,
                0x3f80_0001,
                0x7f80_1234,
                0xffc0_0001,
            ]),
        ])
        .setup(|e, c| {
            let effect = e.mem.alloc(0x64);
            e.mem.set_u32(effect + 0x60, 0xaabb_cc00 | c.word(0));
            e.mem.set_u32(effect + 0x5c, 0x1234_5678);
            vec![effect, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn update_preserves_adjacent_bytes() {
    Diff::new(entry!(0x0071_23f0, menu_effect::update(Ptr, f32)))
        .family_with_doubles(&cell_refs::CELL_REFS)
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&INTERFACE)
        .inputs(&[
            Input::Of(&[0, 0x80, 0xff]),
            Input::Of(&[
                0,
                0x80,
                0xff,
                0x8000_0000,
                0x3f80_0001,
                0x7f80_1234,
                0xffc0_0001,
            ]),
        ])
        .setup(|e, c| {
            let effect = e.mem.alloc(0x64);
            e.mem.set_u32(effect + 0x60, 0xaabb_cc00 | c.word(0));
            e.mem.set_u32(effect + 0x5c, 0x1234_5678);

            let manager = e.mem.alloc(12);
            let slots = e.mem.alloc(64);
            e.mem.set_u32(manager + 8, slots);
            e.mem.set_u32(slots + 60, effect);
            vec![manager, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn set_value_preserves_adjacent_bytes() {
    Diff::new(entry!(0x0071_2420, menu_effect::set_value(Ptr, f32)))
        .inputs(&[
            Input::Of(&[0, 0x80, 0xff]),
            Input::Of(&[
                0,
                0x80,
                0xff,
                0x8000_0000,
                0x3f80_0001,
                0x7f80_1234,
                0xffc0_0001,
            ]),
        ])
        .setup(|e, c| {
            let effect = e.mem.alloc(0x64);
            e.mem.set_u32(effect + 0x60, 0xaabb_cc00 | c.word(0));
            e.mem.set_u32(effect + 0x5c, 0x1234_5678);
            vec![effect, c.word(1)]
        })
        .run()
        .assert_same();
}
