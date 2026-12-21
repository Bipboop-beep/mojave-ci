use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::havok::{report_entries, HAVOK};
fn pair(e: &mut Engine) -> u32 {
    let base = e.mem.alloc(16);
    e.mem.set_u32(base, 0x1122_3344);
    e.mem.set_u32(base + 4, 0xaabb_ccdd);
    base
}
fn map(e: &mut Engine) -> u32 {
    e.register(0x004a_4840, |_, _| 0x7000u32.into_ret());
    e.register(0x00cb_1870, |_, _| Ret::default());
    e.register(0x00cb_1fe0, |_, _| Ret::default());
    pair(e)
}
#[test]
fn construct_map() {
    Diff::new(entry!(0x0062_6560, report_entries::construct_map(Ptr, u32) -> Ptr))
        .family_with_doubles(&HAVOK)
        .goes_by_address(&[0x004a_4840])
        .inputs(&[Input::Word])
        .setup(|e, c| vec![map(e), c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn insert() {
    Diff::new(entry!(0x0062_65c0, report_entries::insert(Ptr, u32, u32)))
        .family_with_doubles(&HAVOK)
        .goes_by_address(&[0x004a_4840])
        .inputs(&[Input::Word])
        .setup(|e, c| vec![map(e), c.word(0), 0xfedc_ba98])
        .run()
        .assert_same();
}
#[test]
fn reserve_map() {
    Diff::new(entry!(0x0062_6600, report_entries::reserve_map(Ptr, u32)))
        .family_with_doubles(&HAVOK)
        .goes_by_address(&[0x004a_4840])
        .inputs(&[Input::Word])
        .setup(|e, c| vec![map(e), c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn empty_map() {
    Diff::new(entry!(0x0062_6630, report_entries::empty_map(Ptr) -> Ptr))
        .family_with_doubles(&HAVOK)
        .setup(|e, _| vec![pair(e)])
        .run()
        .assert_same();
}
#[test]
fn element() {
    Diff::new(entry!(0x0062_6660, report_entries::element(Ptr, u32) -> u32))
        .family_with_doubles(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 0x2000_0000, u32::MAX])])
        .setup(|e, c| vec![pair(e), c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn append() {
    Diff::new(entry!(0x0062_66f0, report_entries::append(Ptr, u32, u32)))
        .family_with_doubles(&HAVOK)
        .family(&engine_typed::pathing::PATHING)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let block = e.mem.alloc(32);
            let array = e.mem.alloc(12);
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 4, 1);
            e.mem.set_u32(array + 8, 1 + c.word(0));
            let allocator = e.mem.alloc(4);
            let table = e.mem.alloc(24);
            e.mem.set_u32(allocator, table);
            e.mem.set_u32(table + 20, 0x0700_0014);
            e.register(0x0700_0014, |_, a| a[1].into_ret());
            vec![array, allocator, pair(e)]
        })
        .run()
        .assert_same();
}
#[test]
fn copy_entry() {
    Diff::new(entry!(0x0062_67c0, report_entries::copy_entry(u32, u32)))
        .family_with_doubles(&HAVOK)
        .inputs(&[Input::Of(&[0, 4, 8])])
        .setup(|e, c| {
            let data = pair(e);
            vec![data + c.word(0), data]
        })
        .run()
        .assert_same();
}
#[test]
fn fill() {
    Diff::new(entry!(0x0062_6800, report_entries::fill(u32, i32, u32)))
        .family_with_doubles(&HAVOK)
        .family(&engine_typed::pathing::PATHING)
        .inputs(&[Input::Of(&[u32::MAX, 0, 1, 3])])
        .setup(|e, c| vec![e.mem.alloc(24), c.word(0), pair(e)])
        .run()
        .assert_same();
}
