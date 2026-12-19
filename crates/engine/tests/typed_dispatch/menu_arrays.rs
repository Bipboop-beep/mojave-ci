use super::{menu_maps::heap, ret};
use engine_core::{
    prelude::*,
    typed::diff::{Case, Diff, Input},
};
use engine_typed::{
    crt::CRT,
    dispatch::{menu_arrays, DISPATCH},
};

fn seed(e: &mut Engine, array: u32) {
    heap(e);
    let items = e.mem.alloc(20);
    e.mem.set_u32(items, 0x1177);
    e.mem.set_u32(items + 8, 0x2266);
    e.mem.set_u32(array, 0xcccc_0001);
    e.mem.set_u32(array + 4, items);
    e.mem.set_u16(array + 8, 5);
    e.mem.set_u16(array + 10, 3);
    e.mem.set_u16(array + 12, 2);
    e.mem.set_u16(array + 14, 3);
}

fn write(e: &mut Engine, c: &Case) -> Vec<u32> {
    let array = e.mem.alloc(16);
    seed(e, array);
    let value = e.mem.alloc(4);
    e.mem.set_u32(value, c.word(1));
    vec![array, c.word(0), value]
}

fn construct(e: &mut Engine, c: &Case) -> Vec<u32> {
    heap(e);
    let array = e.mem.alloc(16);
    e.mem.write(array, &[0x6b; 16]);
    vec![array, c.word(0), 0x10003]
}

#[test]
fn storage() {
    Diff::new(entry!(0x00a1_e450, menu_arrays::init_xml_array(Ptr, u16, u16) -> Ptr))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 4, 0x10003, 0x10000])])
        .setup(construct)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_eeb0, menu_arrays::init_tile_array(Ptr, u32, u32) -> Ptr))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 4, 0x10003, 0x10000])])
        .setup(construct)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_e1a0, menu_arrays::destroy_xml_array(Ptr)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let array = e.mem.alloc(16);
            seed(e, array);
            vec![array]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_e400, menu_arrays::delete_xml_array(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let array = e.mem.alloc(16);
            seed(e, array);
            vec![array, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn resize_and_fill() {
    Diff::new(entry!(0x00a1_e520, menu_arrays::resize_xml_array(Ptr, u32)))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 3, 4, 5, 8, 0x10006])])
        .setup(|e, c| {
            let array = e.mem.alloc(16);
            seed(e, array);
            vec![array, c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00a1_e680,
        menu_arrays::set_menu_entry(Ptr, u32, Ptr)
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 0x1234])])
    .setup(write)
    .run()
    .assert_same();
    // The source can alias the size and live count that SetAt just changed.
    Diff::new(entry!(
        0x00a1_e680,
        menu_arrays::set_menu_entry(Ptr, u32, Ptr)
    ))
    .family(&DISPATCH)
    .setup(|e, _| {
        let array = e.mem.alloc(16);
        seed(e, array);
        vec![array, 3, array + 10]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00a1_e4d0, menu_arrays::grow_and_set(Ptr, u32, Ptr) -> u32))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[1, 4, 5, 8]), Input::Of(&[0, 0x1256])])
        .setup(write)
        .run()
        .assert_same();
}

#[test]
fn by_id() {
    Diff::new(entry!(
        0x00a1_e130,
        menu_arrays::set_menu_tile_by_id(i32, u32)
    ))
    .family(&DISPATCH)
    .inputs(&[
        Input::Of(&[1000, 1001, 1002, 1005, 1006, u32::MAX]),
        Input::Of(&[0, 0x4321]),
    ])
    .setup(|e, c| {
        e.map(0x011f_3508, 16);
        seed(e, 0x011f_3508);
        vec![c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn xml_keys() {
    Diff::new(entry!(0x00a1_e740, menu_arrays::xml_keys_equal(Ptr, u32, u32) -> bool))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            e.map(0x0126_fdf4, 4);
            let a = e.mem.alloc(12);
            let b = e.mem.alloc(12);
            e.mem.set_cstr(a, b"menu.XML");
            e.mem.set_cstr(
                b,
                if c.word(0) == 0 {
                    b"Menu.xml"
                } else {
                    b"Menu.xma"
                },
            );
            vec![0, a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn list_insertion() {
    Diff::new(entry!(0x00a0_c7c0, menu_arrays::prepend_item(Ptr, Ptr)))
        .family(&DISPATCH)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            let list = list(e, c);
            let item = e.mem.alloc(4);
            e.mem.set_u32(item, c.word(0) * 0x9876);
            vec![list, item]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_dd80, menu_arrays::prepend_template(Ptr, Ptr)))
        .family(&DISPATCH)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| vec![list(e, c) - 8, c.word(0) * 0x4367])
        .run()
        .assert_same();
}

fn list(e: &mut Engine, c: &Case) -> u32 {
    let menu = e.mem.alloc(16);
    let list = menu + 8;
    if c.word(1) != 0 {
        let next = e.mem.alloc(8);
        e.mem.set_u32(next, 0x1267);
        e.mem.set_u32(list, 0x1111);
        e.mem.set_u32(list + 4, next);
    }
    e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1])));
    list
}
