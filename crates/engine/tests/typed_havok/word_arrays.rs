use engine_core::prelude::*;
use engine_core::typed::{
    diff::{Diff, Input},
    leaf::LEAVES,
};
use engine_typed::havok::{arrays, HAVOK};
fn allocator(e: &mut Engine) -> u32 {
    let table = e.mem.alloc(20);
    let object = e.mem.alloc(4);
    e.mem.set_u32(table + 16, 0x0700_0010);
    e.mem.set_u32(object, table);
    e.register(0x0700_0010, |_, _| Ret::default());
    object
}
fn array(e: &mut Engine, capacity: u32) -> u32 {
    let object = e.mem.alloc(12);
    let block = e.mem.alloc(32);
    e.mem.set_u32(object, block);
    e.mem.set_u32(object + 4, 3);
    e.mem.set_u32(object + 8, capacity);
    object
}
#[test]
fn release_words() {
    Diff::new(entry!(0x0062_a0b0, arrays::release_words(Ptr, Ptr)))
        .family(&HAVOK)
        .family(&LEAVES)
        .inputs(&[Input::Of(&[8, 0x4000_0008, 0x8000_0008, 0xffff_ffff])])
        .setup(|e, c| vec![array(e, c.word(0)), allocator(e)])
        .run()
        .assert_same();
}
#[test]
fn word_capacity() {
    Diff::new(entry!(0x0062_a100,arrays::word_capacity(Ptr)->u32))
        .family(&HAVOK)
        .family(&LEAVES)
        .inputs(&[Input::Of(&[8, 0x4000_0008, 0x8000_0008, 0xffff_ffff])])
        .setup(|e, c| vec![array(e, c.word(0))])
        .run()
        .assert_same();
}
#[test]
fn clear_words() {
    Diff::new(entry!(0x0062_a120, arrays::clear_words(Ptr)))
        .family(&HAVOK)
        .family(&LEAVES)
        .inputs(&[Input::Of(&[8, 0x4000_0008, 0x8000_0008, 0xffff_ffff])])
        .setup(|e, c| vec![array(e, c.word(0))])
        .run()
        .assert_same();
}
#[test]
fn free_words() {
    Diff::new(entry!(0x0062_a160, arrays::free_words(Ptr, u32, u32)))
        .family(&HAVOK)
        .family(&LEAVES)
        .inputs(&[Input::Of(&[8, 0x4000_0008, 0x8000_0008, 0xffff_ffff])])
        .setup(|e, c| vec![allocator(e), e.mem.alloc(32), c.word(0)])
        .run()
        .assert_same();
}
