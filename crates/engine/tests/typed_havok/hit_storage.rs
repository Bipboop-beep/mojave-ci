use engine_core::typed::diff::{Diff, Input};
use engine_core::{entry, Engine, Ptr, Ret};
use engine_typed::havok::{camera_caster as caster, HAVOK};
fn hits(e: &mut Engine, n: u32) -> (u32, u32, u32, u32) {
    let allocator = allocator_fixture(e);
    let header = e.mem.alloc(12);
    let storage = if n == 0 { 0 } else { e.mem.alloc(112) };
    let capacity = [0, 1, 7, 0x4000_0001, 0x8000_0001, 0xffff_ffff][n as usize];
    e.mem.set_u32(header, storage);
    e.mem.set_u32(header + 4, u32::from(n != 0));
    e.mem.set_u32(header + 8, capacity);
    (header, allocator, storage, capacity)
}
#[test]
fn free_hit_storage() {
    Diff::new(entry!(0x0062_1ce0, caster::free_hit_storage(Ptr, u32, u32)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            let (_, allocator, storage, count) = hits(e, c.word(0));
            vec![allocator, storage, count]
        })
        .run()
        .assert_same();
}
#[test]
fn release_hit_array() {
    Diff::new(entry!(0x0062_1c90, caster::release_hit_array(Ptr, Ptr)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            let (array, allocator, _, _) = hits(e, c.word(0));
            vec![array, allocator]
        })
        .run()
        .assert_same();
}
#[test]
fn destroy_hit_array() {
    Diff::new(entry!(0x0062_1c60, caster::destroy_hit_array(Ptr)))
        .family(&HAVOK)
        .goes_by_address(&[0x004a_4840])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| vec![hits(e, c.word(0)).0])
        .run()
        .assert_same();
}

pub(super) fn allocator_fixture(e: &mut Engine) -> u32 {
    let allocator = e.mem.alloc(4);
    let vt = e.mem.alloc(20);
    e.mem.set_u32(allocator, vt);
    e.mem.set_u32(vt + 16, 0x0130_0040);
    e.register(0x0130_0040, |_, _| Ret::default());
    e.register(0x0062_a100, |e, a| Ret {
        eax: e.mem.u32(a[0] + 8) & 0x3fff_ffff,
        ..Ret::default()
    });
    e.register_double(0x004a_4840, move |_, _| Ret {
        eax: allocator,
        ..Ret::default()
    });
    e.register(0x0048_3710, |_, _| Ret::default());
    allocator
}

#[test]
fn destroy_hit_container() {
    Diff::new(entry!(0x0062_1b60, caster::destroy_hit_container(Ptr)))
        .family(&HAVOK)
        .goes_by_address(&[0x004a_4840, 0x0048_3710])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| vec![hits(e, c.word(0)).0])
        .run()
        .assert_same();
}
