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
        .family_with_doubles(&HAVOK)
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
        .family_with_doubles(&HAVOK)
        .goes_by_address(&[0x004b_0220])
        .setup(|e, _| vec![list_fixture(e)])
        .run()
        .assert_same();
}
#[test]
fn mopp_construct_list() {
    Diff::new(entry!(0x0062_27e0, cell_mopp::construct_list(Ptr, u32, u32) -> Ptr))
        .family_with_doubles(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 0x10000, 0x20005])])
        .setup(|e, c| vec![list_fixture(e), c.word(0), 0x10003])
        .goes_by_address(&[0x005e_0ba0])
        .run()
        .assert_same();
}
#[test]
fn mopp_delete_list_base() {
    Diff::new(entry!(0x0062_2810, cell_mopp::delete_list_base(Ptr, u32) -> Ptr))
        .family_with_doubles(&HAVOK)
        .goes_by_address(&[0x004b_0220, 0x0040_1030])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| vec![list_fixture(e), c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn mopp_delete_list() {
    Diff::new(entry!(0x0062_2840, cell_mopp::delete_list(Ptr, u32) -> Ptr))
        .family_with_doubles(&HAVOK)
        .goes_by_address(&[0x004b_0220, 0x0040_1030])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| vec![list_fixture(e), c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn mopp_construct_list_base() {
    Diff::new(entry!(0x0062_2870, cell_mopp::construct_list_base(Ptr, u16, u16) -> Ptr))
        .family_with_doubles(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 0x10000, 0x20005])])
        .setup(|e, c| vec![list_fixture(e), c.word(0), 0x10003])
        .goes_by_address(&[0x005e_0ba0])
        .run()
        .assert_same();
}

pub(super) const SLOT_CALLS: &[u32] = &[
    0x0060_bef0,
    0x0063_1820,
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
        .family_with_doubles(&HAVOK)
        .goes_by_address(SLOT_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| slot_case(e, c.word(0)))
        .run()
        .assert_same();
}
#[test]
fn assign_slot() {
    Diff::new(entry!(0x0062_2920, cell_mopp::assign_slot(Ptr, u32, u32)))
        .family_with_doubles(&HAVOK)
        .goes_by_address(SLOT_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| slot_case(e, c.word(0)))
        .run()
        .assert_same();
}

fn debug_world(e: &mut Engine) -> u32 {
    super::camera_constants(e);
    super::camera_allocator(e);
    let world = e.mem.alloc(0x90);
    let data = e.mem.alloc(64);
    e.mem.set_u32(world + 0x7c, data);
    e.mem.set_u32(world + 0x80, 0);
    e.mem.set_u32(world + 0x84, 8);
    world
}
fn body(e: &mut Engine) -> u32 {
    let object = e.mem.alloc(16);
    let table = e.mem.alloc(0xa0);
    e.mem.set_u32(table + 0x9c, 0x0700_009c);
    e.mem.set_u32(table + 0x94, 0x0700_0094);
    e.mem.set_u32(object, table);
    e.mem.set_u32(object + 8, object);
    object
}
#[test]
fn set_caster_world() {
    Diff::new(entry!(0x0062_1370, cell_mopp::set_caster_world(Ptr, u32)))
        .family_with_doubles(&HAVOK)
        .family(&engine_core::typed::leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, c| {
            let world = debug_world(e);
            e.register(0x0700_009c, |_, _| Ret::default());
            let caster = e.mem.alloc(8);
            let first = body(e);
            let second = body(e);
            e.mem.set_u32(caster, first * c.word(0));
            e.mem.set_u32(caster + 4, second * c.word(1));
            vec![caster, world * c.word(2)]
        })
        .run()
        .assert_same();
}
#[test]
fn place_grid() {
    Diff::new(entry!(0x0062_2590,cell_mopp::place_grid(Ptr,u32,Ptr,u32)->bool))
        .family_with_doubles(&HAVOK)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[0x0099_38b0, 0x0041_69a0, 0x0056_1150, 0x0056_d2c0])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let world = debug_world(e);
            e.map(0x0101_6000, 4096);
            e.map(0x0101_f000, 4096);
            e.set_global(0x0101_1588, 0.5f64);
            e.set_global(0x0101_6968, 2048f64);
            e.mem.set_f32(0x0101_ff38, std::f32::consts::FRAC_PI_2);
            e.mem.set_f32(0x0104_dc8c, -2048.);
            let list = e.mem.alloc(24);
            let entries = e.mem.alloc(16);
            e.mem.set_u32(list + 12, entries);
            for i in 0..4 {
                let item = body(e);
                e.mem.set_u32(entries + i * 4, item);
            }
            let count = if c.word(0) == 1 { 0u32 } else { 4 };
            let owner = u32::from(c.word(0) == 2);
            e.register_double(0x0099_38b0, move |_, _| count.into_ret());
            e.register_double(0x0062_1480, move |_, _| owner.into_ret());
            for addr in [0x0041_69a0, 0x0056_1150, 0x0056_d2c0, 0x0700_0094] {
                e.register(addr, |_, _| Ret::default());
            }
            e.register(0x0056_10f0, |e, a| {
                let x = e.mem.u32(a[1]);
                let y = e.mem.u32(a[1] + 4);
                e.mem.set_u32(a[0] + 4, x);
                e.mem.set_u32(a[0] + 12, y);
                Ret::default()
            });
            let pos = e.mem.alloc(12);
            e.mem.set_f32(pos, 12.5);
            e.mem.set_f32(pos + 4, -13.75);
            vec![list, if c.word(0) == 0 { 0 } else { world }, pos, 0]
        })
        .goes_by_address(&[0x0056_10f0])
        .run()
        .assert_same();
}

#[test]
fn mopp_construct_bool() {
    Diff::new(entry!(0x0062_2570,cell_mopp::construct_bool(Ptr,u8)->Ptr))
        .family_with_doubles(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0x80, 0xff, 0xbeef])])
        .setup(|e, c| {
            let at = e.mem.alloc(4);
            e.mem.set_u32(at, 0xdeadbeef);
            vec![at, c.word(0)]
        })
        .run()
        .assert_same();
}
