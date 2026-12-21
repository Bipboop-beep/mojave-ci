use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::dispatch::{menu_archive, DISPATCH};

use engine_typed::dispatch::widget::Tile;
use menu_archive::Menu;
const FADE_SHOWN: i32 = 1;
const FADING_OUT: i32 = 2;
const FADING_IN: i32 = 8;

pub(crate) const TILE_PTR_STRING: u32 = 0x011f_34cc;

pub(crate) const XML_HASH: u32 = 0x011f_34e0;

pub(crate) const XML_PARSED_HASH: u32 = 0x011f_34f4;

const RENDER_BUILD_STORAGE: u32 = 0x011f_32d0;
const ALLOC_BYTES: u32 = 0x00aa_1070;
const FREE_BYTES: u32 = 0x00aa_10f0;
const NI_FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const MAP_NEXT: u32 = 0x00a0_c850;
const MAP_SET_AT: u32 = 0x00a0_c900;
const MAP_REMOVE_ALL: u32 = 0x00ae_91f0;
const XML_STORAGE_SCALAR_DELETING_DESTRUCTOR: u32 = 0x00a0_be10;
const BUILD_STORAGE_CONSTRUCT: u32 = 0x00a0_ac80;
const BUILD_STORAGE_DESTROY: u32 = 0x00a0_ad40;
const TILE_PARSE_FILE: u32 = 0x00a0_1e20;
const TEMPLATE_ITEM_POOL_FREE: u32 = 0x00a0_ba50;
const TILE_INSERT_INCLUDED_FILES: u32 = 0x00a0_2d40;
const TILE_BUILD_AND_NAME_TREE: u32 = 0x00a0_31b0;
const TILE_CONNECT_TRAITS_TO_TREE: u32 = 0x00a0_33b0;
const TILE_GET_FLOAT: u32 = 0x00a0_11b0;
const TILE_IS_TRUE: u32 = 0x00a0_1230;
const TILE_SET_FLOAT: u32 = 0x00a0_12d0;
const TILE_GET_MENU: u32 = 0x00a0_3c90;
const INTERFACE_NEW_TIMER: u32 = 0x0070_6f50;
const INTERFACE_UPDATE_ALL_TIMERS: u32 = 0x0070_6f70;
const INTERFACE_CLEAR_TIMER: u32 = 0x0070_6f90;
const INTERFACE_POP_FROM_ENTER_STACK: u32 = 0x0070_6fd0;
const INTERFACE_ADD_TO_ENTER_STACK: u32 = 0x0070_6fb0;
const INTERFACE_SET_CURRENT_FOCUS_TARGET: u32 = 0x0070_6ff0;
const INTERFACE_RECURSIVE_FADE: u32 = 0x0070_7010;
const INTERFACE_GET_MENUS_ROOT: u32 = 0x0070_6cd0;
const INTERFACE_GET_CC: u32 = 0x0070_7040;
const INTERFACE_SET_CC: u32 = 0x0070_7050;
const INTERFACE_GET_D0: u32 = 0x0070_7070;
const INTERFACE_SET_D0: u32 = 0x0070_7080;
const INTERFACE_DEPTH_TILE: u32 = 0x0070_70a0;
const FILE_FINDER_GET_FILE_OV2: u32 = 0x00af_df20;
const FILE_FINDER_GET_FILE: u32 = 0x00af_df00;
const BS_FILE_READ: u32 = 0x00b0_0650;
const BS_FILE_CONSTRUCT: u32 = 0x00b0_0260;
const FILE_READ_FUNCTION: u32 = 0x08;
const FILE_WRITE_FUNCTION: u32 = 0x0c;
const FILE_OPENED: u32 = 0x2c;
const STRRCHR: u32 = 0x00ec_6e30;
const STRSTR: u32 = 0x00ec_7750;
const STRLEN: u32 = 0x00ec_6130;
const STRCMP: u32 = 0x00ec_6da0;
const STRCPY_S: u32 = 0x00ec_65a6;
const MEMSET: u32 = 0x00ec_61c0;
const MEMCPY: u32 = 0x00ec_44d0;
const FTOL: u32 = 0x00ec_62c0;
const FORMAT: u32 = 0x0040_6d00;
const ERROR: u32 = 0x0040_fbe0;
const STRING_ARRAY_CONSTRUCT: u32 = 0x005e_0a30;
const STRING_ARRAY_ADD: u32 = 0x0096_a610;
const FILE_SEPARATOR: u32 = 0x0109_54dc;
const XML_EXTENSION: u32 = 0x0109_54d4;
const ZERO: u32 = 0x0101_2060;
const TWO: u32 = 0x0101_1590;
const DEFAULT_FADE_IN_TIME: u32 = 0x0101_622c;
const MENU_TYPE_VALUES: [u32; 4] = [0x0107_04e8, 0x0107_04f0, 0x0109_4bb8, 0x0109_5578];
const MIN_DEPTH: u32 = 0x0101_7b78;
const DEPTH_OFFSET: u32 = 0x0101_7a40;
const DEPTH_SCALE: u32 = 0x0106_f290;
const TRAIT_VISIBLE: u32 = 0xfa3;
const TRAIT_MENU_TYPE: u32 = 0xfa7;
const TRAIT_DEPTH: u32 = 0xfad;
const TRAIT_FADE_TIME: u32 = 0xfc1;
const TRAIT_FADE_TIME_DEFAULT: u32 = 0xfc2;
const TRAIT_POPS_ENTER_STACK: u32 = 0x1772;
const MENU_SLOT_GET_CLASS: u32 = 0x34;
const TEST_MAP_VTABLE: u32 = 0x0300_0000;
const TEST_HASH: u32 = 0x7000_1000;
const TEST_EQUAL: u32 = 0x7000_1004;
const TEST_CLEAR: u32 = 0x7000_1008;
const TEST_DELETE: u32 = 0x7000_100c;
const TEST_FILE_VTABLE: u32 = 0x0300_0100;
const TEST_FILE_DELETE: u32 = 0x7000_2000;
const TEST_FILE_SIZE: u32 = 0x7000_2004;
const TEST_FILE_REWIND: u32 = 0x7000_2008;
const TEST_FILE_READ: u32 = 0x7000_200c;
const TEST_FILE_WRITE: u32 = 0x7000_2010;
const TEST_GET_CLASS: u32 = 0x7000_3000;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn stub(e: &mut Engine, addr: u32) {
    e.register(addr, |_, _| Ret::default());
}

fn string(e: &mut Engine, text: &str) -> u32 {
    let at = e.mem.alloc(text.len() as u32 + 1);
    e.mem.set_cstr(at, text.as_bytes());
    at
}

fn engine(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x0106_f000,
        0x0107_0000,
        0x0109_4000,
        0x0109_5000,
        0x0109_b000,
        0x011f_3000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(ZERO, 0.0f64);
    e.set_global(TWO, 2.0f64);
    e.set_global(DEFAULT_FADE_IN_TIME, 0.25f32);
    for (at, value) in MENU_TYPE_VALUES
        .iter()
        .zip([102.0f64, 6006.0, 103.0, 6007.0])
    {
        e.set_global(*at, value);
    }
    e.set_global(MIN_DEPTH, 10.0f32);
    e.set_global(DEPTH_OFFSET, 100.0f64);
    e.set_global(DEPTH_SCALE, f64::from(-0.008f32));
    e.register(ALLOC_BYTES, |e, a| ret(e.mem.alloc(a[0])));
    stub(e, FREE_BYTES);
    e.register(STRLEN, |e, a| ret(e.mem.cstr(a[0]).len() as u32));
    e.register(STRSTR, |e, a| {
        let hay = e.mem.cstr(a[0]);
        let needle = e.mem.cstr(a[1]);
        let at = hay
            .windows(needle.len())
            .position(|w| w == needle.as_slice());
        ret(at.map_or(0, |p| a[0] + p as u32))
    });
    e.register(STRRCHR, |e, a| {
        let text = e.mem.cstr(a[0]);
        let at = text.iter().rposition(|c| *c as u32 == a[1]);
        ret(at.map_or(0, |p| a[0] + p as u32))
    });
    e.register(MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        ret(a[0])
    });
    e.register(MEMCPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        ret(a[0])
    });
    e.register(STRCPY_S, |e, a| {
        let text = e.mem.cstr(a[2]);
        e.mem.set_cstr(a[0], &text);
        ret(0)
    });
    e.register(STRCMP, |e, a| {
        ret((e.mem.cstr(a[0]) != e.mem.cstr(a[1])) as u32)
    });
    e.register(MAP_NEXT, |e, a| {
        let node = e.mem.u32(a[1]);
        let key = e.mem.u32(node + 4);
        e.mem.set_u32(a[2], key);
        let value = e.mem.u32(node + 8);
        e.mem.set_u32(a[3], value);
        let next = e.mem.u32(node);
        e.mem.set_u32(a[1], next);
        Ret::default()
    });
    e.put_vtable(
        TEST_MAP_VTABLE,
        &[0, TEST_HASH, TEST_EQUAL, 0, TEST_CLEAR, 0, TEST_DELETE],
    );
    e.register(TEST_HASH, |_, _| ret(0));
    e.register(TEST_EQUAL, |e, a| {
        ret((e.mem.cstr(a[1]) == e.mem.cstr(a[2])) as u32)
    });
    stub(e, TEST_CLEAR);
    stub(e, TEST_DELETE);
    let mut file_slots = [0u32; 11];
    file_slots[0] = TEST_FILE_DELETE;
    file_slots[8] = TEST_FILE_REWIND;
    file_slots[10] = TEST_FILE_SIZE;
    e.put_vtable(TEST_FILE_VTABLE, &file_slots);
    stub(e, TEST_FILE_DELETE);
    stub(e, TEST_FILE_REWIND);
}

fn make_map(e: &mut Engine, map: u32) {
    e.mem.set_u32(map, TEST_MAP_VTABLE);
    e.mem.set_u32(map + 4, 1);
    let buckets = e.mem.alloc(4);
    e.mem.set_u32(map + 8, buckets);
    e.mem.set_u32(map + 0xc, 0);
}

fn add_node(e: &mut Engine, map: u32, key: &str, value: u32) -> u32 {
    let node = e.mem.alloc(12);
    let key = string(e, key);
    e.mem.set_u32(node + 4, key);
    e.mem.set_u32(node + 8, value);
    let buckets = e.mem.u32(map + 8);
    let head = e.mem.u32(buckets);
    e.mem.set_u32(node, head);
    e.mem.set_u32(buckets, node);
    let count = e.mem.u32(map + 0xc);
    e.mem.set_u32(map + 0xc, count + 1);
    node
}

fn make_file(e: &mut Engine, content: &[u8], opened: bool) -> u32 {
    let file = e.mem.alloc(0x158);
    e.mem.set_u32(file, TEST_FILE_VTABLE);
    e.mem.set_u32(file + FILE_READ_FUNCTION, TEST_FILE_READ);
    e.mem.set_u32(file + FILE_WRITE_FUNCTION, TEST_FILE_WRITE);
    e.mem.set_u8(file + FILE_OPENED, opened as u8);
    let length = content.len() as u32;
    e.register_double(TEST_FILE_SIZE, move |_, _| ret(length));
    let bytes = content.to_vec();
    e.register_double(TEST_FILE_READ, move |e, a| {
        let n = a[2].min(bytes.len() as u32);
        e.mem.write(a[1], &bytes[..n as usize]);
        ret(n)
    });
    file
}

fn new_menu(e: &mut Engine) -> (Ptr<Menu>, u32) {
    let menu: Ptr<Menu> = e.new_object();
    let tile = e.mem.alloc(0x40);
    let model = e.mem.alloc(0x70);
    e.mem.set_u32(tile + 0x2c, model);
    e.set(menu, Menu::pMenu, Ptr::new(tile));
    (menu, tile)
}

fn tile_traits(e: &mut Engine, true_traits: &'static [u32], floats: &'static [(u32, f32)]) {
    e.register_double(TILE_IS_TRUE, move |_, a| {
        ret(true_traits.contains(&a[1]) as u32)
    });
    e.register_double(TILE_GET_FLOAT, move |_, a| {
        let value = floats.iter().find(|(t, _)| *t == a[1]).map_or(0.0, |v| v.1);
        Ret {
            st0: f64::from(value),
            ..Ret::default()
        }
    });
    for addr in [
        TILE_SET_FLOAT,
        INTERFACE_NEW_TIMER,
        INTERFACE_UPDATE_ALL_TIMERS,
        INTERFACE_CLEAR_TIMER,
        INTERFACE_POP_FROM_ENTER_STACK,
        INTERFACE_SET_CURRENT_FOCUS_TARGET,
        INTERFACE_RECURSIVE_FADE,
        INTERFACE_ADD_TO_ENTER_STACK,
        INTERFACE_SET_CC,
        INTERFACE_SET_D0,
    ] {
        stub(e, addr);
    }
}

fn packed_entries() -> (Vec<u8>, Vec<u8>) {
    let mut data = vec![];
    for (name, xml) in [
        ("a.xml", b"<a/>".as_slice()),
        ("b.xml", b"<bb/>".as_slice()),
    ] {
        let mut field = name.as_bytes().to_vec();
        field.resize(0x80, 0);
        data.extend(field);
        data.extend((xml.len() as u32).to_le_bytes());
        data.extend_from_slice(xml);
    }
    let mut header = vec![];
    for word in [100u32, 2, data.len() as u32] {
        header.extend(word.to_le_bytes());
    }
    (header, data)
}

fn depth_world(e: &mut Engine, depth_tile: u32) -> u32 {
    let root = e.mem.alloc(0x40);
    let first = e.mem.alloc(12);
    let second = e.mem.alloc(12);
    let third = e.mem.alloc(12);
    let tile_with_menu = e.mem.alloc(0x40);
    let shallower = e.mem.alloc(0x40);
    let tile_without = e.mem.alloc(0x40);
    e.mem.set_u32(root + 4, first);
    e.mem.set_u32(first, second);
    e.mem.set_u32(first + 8, tile_with_menu);
    e.mem.set_u32(second, third);
    e.mem.set_u32(second + 8, shallower);
    e.mem.set_u32(third + 8, tile_without);
    let menu = e.mem.alloc(0x28);
    e.mem.set_i32(menu + 0x18, 3);
    let thinner = e.mem.alloc(0x28);
    e.mem.set_i32(thinner + 0x18, 1);
    e.register_double(INTERFACE_GET_MENUS_ROOT, move |_, _| ret(root));
    e.register_double(TILE_GET_MENU, move |_, a| {
        ret(if a[0] == tile_with_menu {
            menu
        } else if a[0] == shallower {
            thinner
        } else {
            0
        })
    });
    e.register(FTOL, |_, a| {
        ret(u32::from_ne_bytes(
            engine_core::x87::fistp_chop(f64::take(a, &mut 0)).to_ne_bytes(),
        ))
    });
    e.register_double(INTERFACE_DEPTH_TILE, move |_, _| ret(depth_tile));
    tile_with_menu
}

fn check(diff: Diff) -> Diff {
    diff.control_words(&[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f])
        .family_with_doubles(&DISPATCH)
        .family_with_doubles(&engine_typed::ai::AI)
        .family_with_doubles(&engine_typed::archives::ARCHIVES)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&engine_typed::interface::INTERFACE)
        .family_with_doubles(&leaf::LEAVES)
}

#[test]
fn init_tile_name() {
    Diff::new(entry!(0x00a1_c6f0, menu_archive::init_tile_name()))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(NI_FIXED_STRING_CREATE, |_, _| ret(0x1234));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn release_tile_name() {
    Diff::new(entry!(0x00a1_c790, menu_archive::release_tile_name()))
        .with(check)
        .setup(|e, _| {
            engine(e);
            stub(e, INTERLOCKED_DECREMENT);
            let block = e.mem.alloc(4);
            e.mem.set_u32(block, 0x5008);
            e.set_global(TILE_PTR_STRING, block);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn clear() {
    Diff::new(entry!(0x00a1_c800, menu_archive::clear()))
        .with(check)
        .setup(|e, _| {
            engine(e);
            make_map(e, XML_HASH);
            make_map(e, XML_PARSED_HASH);
            add_node(e, XML_HASH, "a.xml", 0x100);
            add_node(e, XML_HASH, "b.xml", 0x200);
            let parsed = e.mem.alloc(0x14);
            add_node(e, XML_PARSED_HASH, "a.xml", parsed);
            stub(e, XML_STORAGE_SCALAR_DELETING_DESTRUCTOR);
            stub(e, BUILD_STORAGE_DESTROY);
            stub(e, MAP_REMOVE_ALL);
            vec![]
        })
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
}

#[test]
fn strip_file_name() {
    Diff::new(entry!(0x00a1_c970, menu_archive::strip_file_name(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let path = string(e, "Data\\Menus\\a.xml");
            [path].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn get_xml() {
    Diff::new(entry!(0x00a1_c9b0, menu_archive::get_xml(Ptr, bool) -> Ptr<XmlStorage>))
        .with(check)
        .setup(|e, _| {
            engine(e);
            make_map(e, XML_HASH);
            add_node(e, XML_HASH, "a.xml", 0x100);
            stub(e, MAP_SET_AT);
            let path = string(e, "Menus\\a.xml");
            [path, 1].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn remove_xml() {
    Diff::new(entry!(
        0x00a1_ca20,
        menu_archive::remove_xml(Ptr, Ptr<Menu>)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        make_map(e, XML_HASH);
        make_map(e, XML_PARSED_HASH);
        add_node(e, XML_HASH, "a.xml", 0x100);
        let parsed = e.mem.alloc(0x14);
        e.mem.set_u8(parsed + 0x10, 1);
        add_node(e, XML_PARSED_HASH, "a.xml", parsed);
        stub(e, XML_STORAGE_SCALAR_DELETING_DESTRUCTOR);
        stub(e, BUILD_STORAGE_DESTROY);
        let menu: Ptr<Menu> = e.new_object();
        let path = string(e, "x\\a.xml");
        args![path, menu].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn parsed_template() {
    Diff::new(entry!(0x00a1_cb30, menu_archive::parsed_template(Ptr) -> Ptr<BuildStorage>))
        .with(check)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            engine(e);
            make_map(e, XML_PARSED_HASH);
            add_node(e, XML_PARSED_HASH, "a.xml", 0x300);
            vec![string(e, if c.word(0) == 0 { "a.xml" } else { "b.xml" })]
        })
        .run()
        .assert_same();
}

#[test]
fn read_master() {
    Diff::new(entry!(0x00a1_cb80, menu_archive::read_master() -> i32))
        .with(check)
        .setup(|e, _| {
            engine(e);

            e.mem.set_cstr(FILE_SEPARATOR, b"@#$%");
            e.mem.set_cstr(XML_EXTENSION, b".xml");
            let file = make_file(e, b"<a/>\n menus\\x.xml@#$%<b/> -y.xml@#$%", true);
            e.register_double(FILE_FINDER_GET_FILE_OV2, move |_, _| ret(file));
            stub(e, MAP_SET_AT);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn compress_and_store() {
    Diff::new(entry!(0x00a1_ce70, menu_archive::compress_and_store(Ptr, Ptr) -> Ptr<XmlStorage>))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let text = string(e, "<a  x=\"1\" />\n\t<!-- c --><b >");
            [0, text].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_ce70, menu_archive::compress_and_store(Ptr, Ptr) -> Ptr<XmlStorage>))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let mut text = b"<a>".to_vec();
            text.resize(3 + 100_000, b'x');
            text.extend_from_slice(b"</a><b>");
            let at = e.mem.alloc(text.len() as u32 + 1);
            e.mem.set_cstr(at, &text);
            [0, at].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_ce70, menu_archive::compress_and_store(Ptr, Ptr) -> Ptr<XmlStorage>))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let file = make_file(e, b"<a>\r\n</a>", true);
            e.register_double(FILE_FINDER_GET_FILE_OV2, move |_, _| ret(file));
            let path = string(e, "a.xml");
            [path, 0].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn read_packed() {
    Diff::new(entry!(0x00a1_d280, menu_archive::read_packed() -> bool))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let file = make_file(e, b"", true);
            e.register_double(FILE_FINDER_GET_FILE, move |_, _| ret(file));
            let (header, data) = packed_entries();
            let mut reads = vec![header, data].into_iter();
            e.register_double(BS_FILE_READ, move |e, a| {
                let bytes = reads.next().unwrap();
                e.mem.write(a[1], &bytes);
                ret(bytes.len() as u32)
            });
            e.register(TILE_PARSE_FILE, |e, a| ret(0x9000 + e.mem.u32(a[0] + 0x80)));
            stub(e, MAP_SET_AT);
            stub(e, TEMPLATE_ITEM_POOL_FREE);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_d280, menu_archive::read_packed() -> bool))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let file = make_file(e, b"", true);
            e.register_double(FILE_FINDER_GET_FILE, move |_, _| ret(file));
            e.register(BS_FILE_READ, |e, a| {
                e.mem.set_u32(a[1], 99);
                ret(12)
            });
            stub(e, TILE_PARSE_FILE);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn write_packed() {
    Diff::new(entry!(0x00a1_d410, menu_archive::write_packed() -> bool))
        .with(check)
        .setup(|e, _| {
            engine(e);
            make_map(e, XML_HASH);
            let data = string(e, "abc");
            let xml = e.mem.alloc(8);
            e.mem.set_u32(xml, 3);
            e.mem.set_u32(xml + 4, data);
            add_node(e, XML_HASH, "a.xml", xml);
            stub(e, TILE_INSERT_INCLUDED_FILES);
            stub(e, FORMAT);
            stub(e, ERROR);
            e.register(STRING_ARRAY_CONSTRUCT, |e, a| {
                let buffer = e.mem.alloc(0x40);
                e.mem.set_u32(a[0] + 4, buffer);
                ret(a[0])
            });
            e.register(STRING_ARRAY_ADD, |e, a| {
                let index = e.mem.u16(a[0] + 0xa) as u32;
                let item = e.mem.u32(a[1]);
                let base = e.mem.u32(a[0] + 4);
                e.mem.set_u32(base + index * 4, item);
                e.mem.set_u16(a[0] + 0xa, index as u16 + 1);
                Ret::default()
            });
            e.register(BS_FILE_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0], TEST_FILE_VTABLE);
                e.mem.set_u32(a[0] + FILE_WRITE_FUNCTION, TEST_FILE_WRITE);
                ret(a[0])
            });
            e.register(TEST_FILE_WRITE, |_, a| ret(a[2]));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn start_fade_out() {
    Diff::new(entry!(0x00a1_d910, menu_archive::start_fade_out(Ptr<Menu>)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let (menu, _) = new_menu(e);
            tile_traits(
                e,
                &[TRAIT_VISIBLE, TRAIT_POPS_ENTER_STACK],
                &[(TRAIT_FADE_TIME_DEFAULT, 0.5)],
            );
            e.set(menu, Menu::iIsModal, 1004);
            args![menu].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn hide_now() {
    Diff::new(entry!(0x00a1_d9e0, menu_archive::hide_now(Ptr<Menu>)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let (menu, _) = new_menu(e);
            tile_traits(e, &[], &[]);
            e.set(menu, Menu::xFadeState, FADE_SHOWN);
            args![menu].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn end_fade_out() {
    Diff::new(entry!(0x00a1_daa0, menu_archive::end_fade_out(Ptr<Menu>)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let (menu, _) = new_menu(e);
            tile_traits(e, &[], &[]);
            e.set(menu, Menu::xFadeState, FADING_OUT);
            args![menu].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn start_fade_in() {
    Diff::new(entry!(0x00a1_db20, menu_archive::start_fade_in(Ptr<Menu>)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            tile_traits(e, &[], &[(TRAIT_FADE_TIME, 0.75)]);
            let menu: Ptr<Menu> = e.new_object();
            args![menu].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn end_fade_in() {
    Diff::new(entry!(0x00a1_dba0, menu_archive::end_fade_in(Ptr<Menu>)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let (menu, _) = new_menu(e);
            tile_traits(e, &[], &[]);
            e.set(menu, Menu::xFadeState, FADING_IN);
            args![menu].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn prepare_visibility() {
    Diff::new(entry!(
        0x00a1_dc20,
        menu_archive::prepare_visibility(Ptr<Menu>, bool)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let (menu, _) = new_menu(e);
        tile_traits(e, &[], &[(TRAIT_FADE_TIME, 1.0)]);
        depth_world(e, 0);
        args![menu, true].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn set_tile() {
    Diff::new(entry!(
        0x00a1_dc70,
        menu_archive::set_tile(Ptr<Menu>, Ptr<Tile>, bool)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let (menu, _) = new_menu(e);
        tile_traits(e, &[], &[(TRAIT_MENU_TYPE, 103.0)]);
        let vtable = 0x0300_0200;
        let mut slots = [0u32; 14];
        slots[(MENU_SLOT_GET_CLASS / 4) as usize] = TEST_GET_CLASS;
        e.put_vtable(vtable, &slots);
        e.register(TEST_GET_CLASS, |_, _| ret(1004));
        e.mem.set_u32(menu.addr(), vtable);
        let focus = e.mem.alloc(0x40);
        e.register(INTERFACE_GET_D0, |_, _| ret(0));
        e.register_double(INTERFACE_GET_CC, move |_, _| ret(focus));
        let tile = e.mem.alloc(0x40);
        args![menu, tile, false].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn render_template() {
    Diff::new(entry!(
        0x00a1_ddb0,
        menu_archive::render_template(Ptr<Menu>, Ptr<Tile>, Ptr, Ptr<Tile>) -> Ptr<Tile>
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        engine(e);
        let menu: Ptr<Menu> = e.new_object();
        let first = e.mem.alloc(0x14);
        let second = e.mem.alloc(0x14);
        let first_name = string(e, "other");
        let second_name = string(e, "main");
        e.mem.set_u32(first, first_name);
        e.mem.set_u32(second, second_name);
        let node = e.mem.alloc(8);
        e.mem.set_u32(menu.addr() + 8, first);
        e.mem.set_u32(menu.addr() + 0xc, node);
        e.mem.set_u32(node, second);
        let name = string(e, "main");
        let (name, handle, last) = match c.word(0) {
            0 => (name, string(e, "main"), 0x8888u32),
            1 => (name, first_name, 0),
            2 => (0, 0, 0),
            3 => (name, string(e, "missing"), 0),
            4 => {
                e.mem.set_u32(menu.addr() + 8, 0);
                e.mem.set_u32(second, 0);
                (name, second_name, 0)
            }
            _ => {
                e.mem.set_u32(node, 0);
                (name, second_name, 0)
            }
        };
        e.register_double(NI_FIXED_STRING_CREATE, move |_, _| ret(handle));
        e.register(BUILD_STORAGE_CONSTRUCT, |_, a| ret(a[0]));
        e.register(TILE_BUILD_AND_NAME_TREE, |e, _| {
            let storage = e.global::<u32>(RENDER_BUILD_STORAGE);
            ret(0x5000 + e.mem.u32(storage))
        });
        stub(e, TILE_CONNECT_TRAITS_TO_TREE);
        stub(e, BUILD_STORAGE_DESTROY);
        stub(e, INTERLOCKED_DECREMENT);
        e.set_global(RENDER_BUILD_STORAGE, 0x6666u32);
        let parent = 0x7777u32;
        args![menu, parent, name, last].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn max_depth() {
    Diff::new(entry!(0x00a1_dfb0, menu_archive::max_depth() -> f32))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let depth_tile = e.mem.alloc(0x40);
            let model = e.mem.alloc(0x70);
            e.mem.set_u32(depth_tile + 0x2c, model);
            e.mem.set_f32(model + 0x58, 1.0);
            e.mem.set_f32(model + 0x60, 3.0);
            tile_traits(e, &[], &[(TRAIT_DEPTH, 14.0)]);
            depth_world(e, depth_tile);
            vec![]
        })
        .run()
        .assert_same();
}
