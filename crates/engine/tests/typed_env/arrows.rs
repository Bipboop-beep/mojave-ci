use super::*;
use env::arrows;

#[test]
fn delete_listener() {
    Diff::new(entry!(0x0062_a4e0, arrows::delete_listener(Ptr, u32) -> Ptr))
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::dispatch::DISPATCH)
        .translation_calls_plainly(&[0x0065_3290])
        .family(&engine_typed::draw_f::DRAW_F)
        .inputs(&[Input::Of(&[0, 1, 2, u32::MAX])])
        .setup(|e, c| {
            let listener = e.mem.alloc(24);
            e.mem.set_u32(listener, 0xdead_beef);
            e.mem.set_u32(listener + 12, 0x1234);
            e.register_double(0x004e_e920, move |e, a| {
                assert_eq!(a, [listener + 12]);
                e.mem.set_u32(listener + 12, 0);
                Ret::default()
            });
            let flags = c.word(0);
            e.register_double(0x00aa_4060, move |e, a| {
                assert_eq!(flags & 1, 1);
                assert_eq!(a, [0x011f_6238, listener]);
                assert_eq!(e.mem.u32(listener), 0x0102_f13c);
                Ret::default()
            });
            vec![listener, flags]
        })
        .goes_by_address(&[0x004e_e920])
        .run()
        .assert_same();
}

trait ArrowCases {
    fn arrow_cases(self, deleted: bool) -> Diff;
}
impl ArrowCases for Diff {
    fn arrow_cases(self, deleted: bool) -> Diff {
        self.family(&env::ENV)
            .family(&engine_typed::cell_refs::CELL_REFS)
            .family(&engine_typed::dispatch::DISPATCH)
            .translation_calls_plainly(&[0x0065_3290])
            .family(&engine_typed::forms::FORMS)
            .family(&engine_typed::process::PROCESS)
            .family(&engine_typed::havok::HAVOK)
            .family(&engine_core::typed::leaf::LEAVES)
            .goes_by_address(&[0x0056_f930, 0x009b_c8f0])
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
            .setup(move |e, c| {
                let mode = c.word(0);
                let entity = e.mem.alloc(16);
                let reference = e.mem.alloc(20);
                let table = e.mem.alloc(0x228);
                e.mem
                    .set_u32(entity + 12, if mode == 0 { 0 } else { reference });
                e.mem.set_u32(reference, table);
                e.mem.set_u32(table + 8, 0x0f01_6000);
                e.register_double(0x0f01_6000, |_, _| 0x0126_81c0u32.into_ret());
                e.mem
                    .set_u32(reference + 16, if mode == 1 { 0 } else { 0x100 });
                let held = e.mem.alloc(0x80);
                let property = e.mem.alloc(16);
                let owner = e.mem.alloc(12);
                let owner_table = e.mem.alloc(12);
                e.mem.set_u32(owner, owner_table);
                e.mem.set_u32(owner_table + 8, 0x0f01_6004);
                e.register_double(0x0f01_6004, |_, _| 0x0120_43f8u32.into_ret());
                e.mem.set_u32(owner + 8, 0x4444);
                e.mem.set_u32(reference + 8, held);
                e.mem.set_u32(held + 0x78, property);
                e.mem.set_u32(held + 0x7c, u32::from(mode >= 3));
                e.mem.set_u32(property, 0x0126_7b70);
                e.mem.set_u32(property + 8, owner);
                e.register_double(0x0056_f930, move |_, a| {
                    assert_eq!(a, [if mode == 2 { 0 } else { 0x4444 }]);
                    0x1234u32.into_ret()
                });
                let list = e.mem.alloc(0x24);
                let slots = e.mem.alloc(36);
                e.mem.set_u32(list + 4, slots);
                e.mem.set_u32(list + 0x20, if mode == 3 { 0 } else { 9 });
                e.register_double(0x0071_7e50, move |_, a| {
                    assert!(mode >= 2);
                    assert_eq!(a, [0x011e_0e80]);
                    list.into_ret()
                });
                e.mem.set_u32(table + 0x224, 0x0f01_6008);
                for i in 1..9 {
                    let item = e.mem.alloc(0x154);
                    let target = e.mem.alloc(32);
                    e.mem.set_u32(slots + 4 * i, item);
                    e.mem.set_u32(item, table);
                    e.mem.set_u8(item + 4, if i == 3 { 0x3c } else { 0x3d });
                    e.mem.set_u32(item + 8, if i == 4 { 0x20 } else { 0 });
                    e.mem.set_u32(item + 0x88, target);
                    e.mem.set_u32(item + 0xc8, if i == 2 { 0 } else { 0x80 });
                    e.mem.set_u32(target + 28, if i == 5 { 0 } else { entity });
                    e.mem.set_u32(item + 0x150, if i == 6 { 3 } else { 4 });
                }
                e.register_double(0x0f01_6008, move |e, a| {
                    (0x100u32 | u32::from(a[0] != e.mem.u32(slots + 4))).into_ret()
                });
                e.register_double(0x009b_c8f0, move |e, a| {
                    assert!(
                        (deleted && a[0] == e.mem.u32(slots + 16))
                            || a[0] == e.mem.u32(slots + 28)
                            || a[0] == e.mem.u32(slots + 32)
                    );
                    if mode == 5 {
                        e.mem.set_u32(list + 0x20, 0);
                    }
                    e.mem.set_u32(a[0] + 0x150, 0);
                    Ret::default()
                });
                vec![0, entity]
            })
    }
}

#[test]
fn entity_removed() {
    Diff::new(entry!(0x0062_a510, arrows::entity_removed(Ptr, u32)))
        .arrow_cases(false)
        .goes_by_address(&[0x0071_7e50])
        .run()
        .assert_same();
}
#[test]
fn entity_deleted() {
    Diff::new(entry!(0x0062_a690, arrows::entity_deleted(Ptr, u32)))
        .arrow_cases(true)
        .goes_by_address(&[0x0071_7e50])
        .run()
        .assert_same();
}
