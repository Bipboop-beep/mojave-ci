use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::havok::{cell_mopp, HAVOK};

fn list_fixture(e: &mut Engine) -> u32 {
    e.register(0x004b_0220, |_, _| Ret::default());
    e.register(0x0040_1030, |_, _| Ret::default());
    e.register(0x005e_0ba0, |_, a| (0x1000 + a[0]).into_ret());
    let list = e.mem.alloc(16);
    for offset in [0, 4, 8, 12] {
        e.mem.set_u32(list + offset, 0xdddd_dddd);
    }
    list
}
#[test]
fn mopp_set_rotation() {
    Diff::new(entry!(0x0062_2730, cell_mopp::set_rotation(Ptr, f32)))
        .family(&HAVOK)
        .goes_by_address(&[0x0041_69a0])
        .inputs(&[Input::F32])
        .setup(|e, c| {
            e.map(0x0101_1000, 4096);
            e.set_global(0x0101_1588, 0.5f64);
            e.register(0x0041_69a0, |_, _| Ret::default());
            vec![list_fixture(e), c.f32(0).to_bits()]
        })
        .run()
        .assert_same();
}
#[test]
fn mopp_release_list() {
    Diff::new(entry!(0x0062_2780, cell_mopp::release_list(Ptr)))
        .family(&HAVOK)
        .goes_by_address(&[0x004b_0220])
        .setup(|e, _| vec![list_fixture(e)])
        .run()
        .assert_same();
}
#[test]
fn mopp_construct_list() {
    Diff::new(entry!(0x0062_27e0, cell_mopp::construct_list(Ptr, u32, u32) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 0x10000, 0x20005])])
        .setup(|e, c| vec![list_fixture(e), c.word(0), 0x10003])
        .run()
        .assert_same();
}
#[test]
fn mopp_delete_list_base() {
    Diff::new(entry!(0x0062_2810, cell_mopp::delete_list_base(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .goes_by_address(&[0x004b_0220, 0x0040_1030])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| vec![list_fixture(e), c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn mopp_delete_list() {
    Diff::new(entry!(0x0062_2840, cell_mopp::delete_list(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .goes_by_address(&[0x004b_0220, 0x0040_1030])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| vec![list_fixture(e), c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn mopp_construct_list_base() {
    Diff::new(entry!(0x0062_2870, cell_mopp::construct_list_base(Ptr, u16, u16) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 0x10000, 0x20005])])
        .setup(|e, c| vec![list_fixture(e), c.word(0), 0x10003])
        .run()
        .assert_same();
}

pub(super) const SLOT_CALLS: &[u32] = &[
    0x0060_bef0,
    0x0063_3c90,
    0x00ec_658f,
    0x004b_0460,
    0x006e_5cc0,
];
pub(super) fn populate(e: &mut Engine, list: u32) {
    let data = e.mem.alloc(32);
    e.mem.set_u32(list + 4, data);
    e.mem.set_u32(list + 8, 4);
    e.mem.set_u32(list + 12, 0x20000);
    e.mem.set_u32(0x011c_c1f8, 1);
    e.mem.set_u32(0x011c_c1f4, 0);
    e.register(0x0060_bef0, |e, a| {
        e.mem.set_u16(a[0] + 8, a[1] as u16);
        Ret::default()
    });
    e.register(0x0063_1820, |e, a| {
        u32::from(e.mem.u32(a[0]) != e.mem.u32(a[1])).into_ret()
    });
    e.register(0x004b_0460, |e, a| {
        u32::from(e.mem.u32(a[0]) == e.mem.u32(a[1])).into_ret()
    });
    e.register(0x006e_5cc0, |e, a| {
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], value);
        a[0].into_ret()
    });
}
fn slot_case(e: &mut Engine, variant: u32) -> Vec<u32> {
    e.map(0x011c_c000, 4096);
    let list = e.mem.alloc(16);
    populate(e, list);
    e.register(0x0063_3c90, |_, a| a[0].into_ret());
    e.register(0x00ec_658f, |_, _| Ret::default());
    e.mem.set_u32(0x011c_c1f8, variant & 1);
    let value = e.mem.alloc(4);
    e.mem.set_u32(value, variant & 2);
    let data = e.mem.u32(list + 4);
    e.mem.set_u32(data, variant & 1);
    e.mem.set_u16(list + 10, 1);
    e.mem.set_u16(list + 12, (variant & 1) as u16);
    vec![list, if variant < 4 { 0 } else { 4 }, value]
}
#[test]
fn set_at() {
    Diff::new(entry!(0x0062_28e0,cell_mopp::set_at(Ptr,u32,u32)->u32))
        .family(&HAVOK)
        .goes_by_address(SLOT_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| slot_case(e, c.word(0)))
        .run()
        .assert_same();
}
#[test]
fn assign_slot() {
    Diff::new(entry!(0x0062_2920, cell_mopp::assign_slot(Ptr, u32, u32)))
        .family(&HAVOK)
        .goes_by_address(SLOT_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| slot_case(e, c.word(0)))
        .run()
        .assert_same();
}
