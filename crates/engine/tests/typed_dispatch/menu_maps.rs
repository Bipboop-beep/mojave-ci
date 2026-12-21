//! A sparse bucket array with a chain, a gap and a final singleton.
use super::{allocator, ni_allocator, ret};
use engine_core::{
    prelude::*,
    typed::diff::{Case, Diff, Input},
};
use engine_typed::{
    crt::CRT,
    dispatch::{menu_maps, DISPATCH},
};

pub(super) fn heap(e: &mut Engine) {
    allocator::install(e, |e, a| {
        let size = allocator::size(e, a);
        let block = e.mem.alloc(size);
        e.mem.write(block, &vec![0x6b; size as usize]);
        ret(block)
    });
    e.register(ni_allocator::FREE, |e, a| {
        e.mem.set_u32(a[1], 0xfade_0000);
        ret(0)
    });
    e.register(0x00aa_4060, |e, a| {
        e.mem.set_u32(a[1], 0xdd00_5511);
        ret(0)
    });
}

pub(super) const MAP_CASES: &[Input] = &[Input::Of(&[0, 1, 2, 3]), Input::Flag, Input::Flag];

pub(super) fn map(e: &mut Engine, c: &Case) -> Vec<u32> {
    heap(e);
    let map = e.mem.alloc(0x20);
    let buckets = e.mem.alloc(12);
    e.mem.set_u32(map, 0xdead_1111);
    e.mem.set_u32(map + 4, if c.word(2) != 0 { 3 } else { 0 });
    e.mem.set_u32(map + 8, buckets);
    e.mem.set_u32(map + 12, if c.word(2) != 0 { 3 } else { 0 });
    e.mem.set_u8(map + 16, c.word(1) as u8);
    if c.word(2) != 0 {
        for i in [0, 0, 2] {
            let node = e.mem.alloc(12);
            let key = e.mem.alloc(4);
            e.mem.set_u32(key, 0xbbee_3322 + i);
            e.mem.set_u32(node, e.mem.u32(buckets + 4 * i));
            e.mem.set_u32(node + 4, key);
            e.mem.set_u32(buckets + 4 * i, node);
        }
    }
    e.register(0x00ae_91f0, |e, a| {
        let map = a[0];
        let slots = e.mem.u32(map + 8);
        for i in 0..e.mem.u32(map + 4) {
            e.mem.set_u32(slots + 4 * i, 0);
        }
        let seen = e.mem.u32(map + 20).rotate_left(7) ^ e.mem.u32(map);
        e.mem.set_u32(map + 20, seen);
        e.mem.set_u32(map + 12, 0);
        ret(0)
    });
    vec![map, c.word(0)]
}

fn body(e: &mut Engine, c: &Case) -> Vec<u32> {
    vec![map(e, c)[0]]
}

fn buckets(e: &mut Engine, c: &Case) -> Vec<u32> {
    heap(e);
    let this = e.mem.alloc(0x14);
    e.mem.write(this, &[0x6b; 0x14]);
    vec![this, c.word(0)]
}

#[test]
fn tile() {
    Diff::new(entry!(0x00a0_d5f0, menu_maps::init_tile_map(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(&[Input::Of(&[0, 1, 7])])
        .setup(buckets)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_d390, menu_maps::destroy_tile_base(Ptr)))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(MAP_CASES)
        .setup(body)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_d3c0, menu_maps::destroy_tile_pointers(Ptr)))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(MAP_CASES)
        .setup(body)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_d4d0, menu_maps::delete_tile_base(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(MAP_CASES)
        .setup(map)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_d520, menu_maps::delete_tile_pointers(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(MAP_CASES)
        .setup(map)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_d2a0, menu_maps::destroy_tile_strings(Ptr)))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(MAP_CASES)
        .setup(body)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
}

#[test]
fn integer() {
    Diff::new(entry!(0x00a0_d710, menu_maps::init_integer_map(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(&[Input::Of(&[0, 1, 7])])
        .setup(buckets)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_d790, menu_maps::destroy_integer_base(Ptr)))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(MAP_CASES)
        .setup(body)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_d7f0, menu_maps::delete_integer_base(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(MAP_CASES)
        .setup(map)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_d670, menu_maps::delete_integer_pointers(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(MAP_CASES)
        .setup(map)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
}

#[test]
fn reaction() {
    Diff::new(entry!(0x00a0_d8e0, menu_maps::init_reaction_map(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(&[Input::Of(&[0, 1, 7])])
        .setup(buckets)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_d960, menu_maps::destroy_reaction_base(Ptr)))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(MAP_CASES)
        .setup(body)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_d990, menu_maps::delete_reaction_base(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(MAP_CASES)
        .setup(map)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_d840, menu_maps::delete_reaction_pointers(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(MAP_CASES)
        .setup(map)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
}

#[test]
fn xml() {
    Diff::new(entry!(0x00a1_eaa0, menu_maps::init_xml_map(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(&[Input::Of(&[0, 1, 7])])
        .setup(buckets)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_e880, menu_maps::destroy_xml_base(Ptr)))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(MAP_CASES)
        .setup(body)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_e9f0, menu_maps::destroy_xml_pointers(Ptr)))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(MAP_CASES)
        .setup(body)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_e8b0, menu_maps::delete_xml_base(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(MAP_CASES)
        .setup(map)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_e7e0, menu_maps::delete_xml_pointers(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(MAP_CASES)
        .setup(map)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_e900, menu_maps::destroy_xml_strings(Ptr)))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(MAP_CASES)
        .setup(body)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
}

#[test]
fn build() {
    Diff::new(entry!(0x00a1_ede0, menu_maps::init_build_map(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(&[Input::Of(&[0, 1, 7])])
        .setup(buckets)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_ebc0, menu_maps::destroy_build_base(Ptr)))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(MAP_CASES)
        .setup(body)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_ed60, menu_maps::destroy_build_pointers(Ptr)))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(MAP_CASES)
        .setup(body)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_ebf0, menu_maps::delete_build_base(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(MAP_CASES)
        .setup(map)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_eb20, menu_maps::delete_build_pointers(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(MAP_CASES)
        .setup(map)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_ec70, menu_maps::destroy_build_strings(Ptr)))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(MAP_CASES)
        .setup(body)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
}

#[test]
fn maps() {
    Diff::new(entry!(0x00a0_d220, menu_maps::delete_menu_strings(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(MAP_CASES)
        .setup(map)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_ee60, menu_maps::delete_tile_array(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            heap(e);
            let array = e.mem.alloc(16);
            let items = if c.word(1) == 0 { 0 } else { e.mem.alloc(12) };
            e.mem.set_u32(array, 0x6b6b_6b6b);
            e.mem.set_u32(array + 4, items);
            vec![array, c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_d440, menu_maps::hash_tile_key(Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let map = e.mem.alloc(8);
            e.mem.set_u32(map + 4, 37);
            let key = e.mem.alloc(12);
            let bytes: &[u8] = match c.word(0) {
                0 => b"\0",
                1 => b"MiXeD\0",
                _ => b"\x87ab\xfeeFgHi\0",
            };
            e.mem.write(key, bytes);
            vec![map, key]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_d4a0, menu_maps::clear_tile_key(Ptr, u32)))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            heap(e);
            let map = e.mem.alloc(20);
            e.mem.set_u8(map + 16, c.word(0) as u8);
            let node = e.mem.alloc(12);
            let key = e.mem.alloc(4);
            e.mem.set_u32(node + 4, key);
            vec![map, node]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00a1_e770,
        menu_maps::set_xml_key(Ptr, u32, u32, u32)
    ))
    .family(&DISPATCH)
    .family(&CRT)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        heap(e);
        let map = e.mem.alloc(20);
        e.mem.set_u8(map + 16, c.word(0) as u8);
        let node = e.mem.alloc(12);
        let key = e.mem.alloc(12);
        if c.word(1) != 0 {
            e.mem.write(key, b"xml-name\0");
        }
        vec![map, node, key, 0x8734_1155]
    })
    .run()
    .assert_same();
}
