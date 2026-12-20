use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::dispatch::{debug_queue, DISPATCH};

use engine_core::types::{BSSimpleArray, NiColorA, NiTPointerList};

use debug_queue::DebugText;
use debug_queue::DebugTextData;
use debug_queue::SPrintData;
const ENTRY_SIZE: u32 = 0x2c;
const INSTANCE: u32 = 0x011f_33a8;
const NODE_RTTI: u32 = 0x011f_4428;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const NEW_OBJECT: u32 = 0x00aa_13e0;
const DELETE_OBJECT: u32 = 0x00aa_1460;
const SET_NODE: u32 = 0x0066_b0d0;
const STRING_SET: u32 = 0x0040_37f0;
const STRING_COPY: u32 = 0x0043_8470;
const STRING_COMPARE: u32 = 0x0040_8a80;
const STRING_FROM_TEXT: u32 = 0x0040_c0e0;
const GET_DEBUG_TEXT_ROOT: u32 = 0x0070_6d10;
const IS_IN_MENU_MODE: u32 = 0x0070_2360;
const GET_FULL_HELP: u32 = 0x0070_3150;
const IS_CONSOLE_VISIBLE: u32 = 0x0070_3d50;
const IS_DEBUG_TEXT_VISIBLE: u32 = 0x0070_2fc0;
const GET_SCREEN_HEIGHT: u32 = 0x0070_6df0;
const MAKE_STRING: u32 = 0x00a1_2460;
const LINE_BREAK_TEXT: u32 = 0x00a1_60c0;
const GET_PROPERTY: u32 = 0x00a5_9d30;
const UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const UPDATE: u32 = 0x00a5_9c60;
const ATTACH_PROPERTY: u32 = 0x0043_9410;
const SET_NAME: u32 = 0x00a5_b950;
const ADD_EXTRA_DATA: u32 = 0x00a5_bca0;
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const FIXED_STRING_RELEASE: u32 = 0x0043_81d0;
const NODE_CONSTRUCTOR: u32 = 0x00a5_ecb0;
const FLOATING_NODE_CONSTRUCTOR: u32 = 0x0051_cf00;
const PROPERTY_CONSTRUCTOR: u32 = 0x0043_91c0;
const PROPERTY_SETTER: u32 = 0x0063_3ba0;
const UPDATE_DATA_CONSTRUCTOR: u32 = 0x0043_d410;
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const PREPARE_OBJECT: u32 = 0x00b5_7e30;
const LIST_ADD_TAIL: u32 = 0x00a1_1c00;
const LIST_REMOVE_NODE: u32 = 0x00a1_1e10;
const ARRAY_GROW: u32 = 0x00a1_1ee0;
const ARRAY_CLEAR: u32 = 0x00a1_bfa0;
const ARRAY_CONSTRUCTOR: u32 = 0x00af_cde0;
const EXTRA_DATA_CONSTRUCTOR: u32 = 0x00a7_b2e0;
const STRNCPY: u32 = 0x00ec_c7b0;
const FABS: u32 = 0x00ec_6cde;
const FTOL: u32 = 0x00ec_62c0;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
const VECTOR_DESTRUCTOR_ITERATOR: u32 = 0x00ec_5fce;
const REPORT_ERROR: u32 = 0x005b_5e40;
const MINUS_ONE: u32 = 0x0101_2054;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const COLOR_DIVISOR: u32 = 0x0101_e568;
const SCREEN_HALF_WIDTH: u32 = 0x0107_4b88;
const WIDE_SCALE: u32 = 0x0109_4f98;
const TWO_DOUBLE: u32 = 0x0101_1590;
const TEXT_DEPTH: u32 = 0x0104_f7c4;
const ANGLE_FIRST: u32 = 0x0101_ff38;
const ANGLE_SECOND: u32 = 0x0101_6b78;
const ANGLE_THIRD: u32 = 0x0102_b3c8;
const HALF: u32 = 0x0101_6248;
const LINE_HEIGHT_BIAS: u32 = 0x0102_1928;
const WRAP_WIDTH_SCALE: u32 = 0x0109_4f90;
const FRAME_TIME: u32 = 0x011f_63a0;
const FONT_SETTING_VALUE: u32 = 0x011f_33cc;
const COLOR_SETTING_VALUE: u32 = 0x011f_33c0;
const LINE_HEIGHT_SETTING_VALUE: u32 = 0x011d_ebb0;
const LEFT_MARGIN_SETTING_VALUE: u32 = 0x011d_eec4;
const FONT_MANAGER: u32 = 0x011f_33f8;
const WIDE_FLAG: u32 = 0x011c_70eb;
const DEFAULT_BOUND: u32 = 0x011f_4288;

fn entry_at(this: Ptr<DebugText>, index: u32) -> Ptr<DebugTextData> {
    this.at(DebugText::pDebugTextList).index(index, ENTRY_SIZE)
}

const ROOT: u32 = 0x0800_2000;
const ROOT_VTABLE: u32 = 0x0800_0000;
const NODE_VTABLE: u32 = 0x0800_1000;
const OTHER_VTABLE: u32 = 0x0800_1400;
const ATTACH: u32 = 0x0900_00dc;
const REMOVE: u32 = 0x0900_00e8;
const DELETE_THIS: u32 = 0x0900_0004;
const NODE_RTTI_TARGET: u32 = 0x0900_0008;
const OTHER_RTTI_TARGET: u32 = 0x0900_000c;
const OTHER_RTTI_RECORD: u32 = 0x0800_3000;
const EXTRA_CLASS_VTABLE: u32 = 0x0800_1800;

fn ret(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

pub(super) fn put_text(e: &mut Engine, text: &str) -> u32 {
    let block = e.mem.alloc(text.len() as u32 + 1);
    e.mem.set_cstr(block, text.as_bytes());
    block
}

fn set_string(e: &mut Engine, string: u32, text: &str) {
    let copy = put_text(e, text);
    e.mem.set_u32(string, copy);
    e.mem.set_u16(string + 4, text.len() as u16);
}

fn vtable(e: &mut Engine, address: u32, slots: &[(u32, u32)]) {
    e.mem.map(address, 0x100);
    for (slot, target) in slots {
        e.mem.set_u32(address + slot, *target);
    }
}

fn string_set_double(e: &mut Engine, a: &[u32]) -> Ret {
    let (string, text) = (a[0], a[1]);
    if text == 0 {
        e.mem.set_u32(string, 0);
        e.mem.set_u16(string + 4, 0);
    } else {
        let bytes = e.mem.cstr(text);
        let copy = put_text(e, std::str::from_utf8(&bytes).unwrap());
        e.mem.set_u32(string, copy);
        e.mem.set_u16(string + 4, bytes.len() as u16);
    }
    ret(string)
}

fn string_copy_double(e: &mut Engine, a: &[u32]) -> Ret {
    let source = e.mem.u32(a[1]);
    string_set_double(e, &[a[0], source, 0]);
    ret(a[0])
}

fn set_node_double(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0], a[1]);
    ret(a[0])
}

fn array_grow_double(e: &mut Engine, a: &[u32]) -> Ret {
    let array = a[0];
    let size = e.mem.u32(array + 8);
    let reserved = e.mem.u32(array + 12);
    if size == reserved {
        let new_reserved = reserved + 8;
        let block = e.mem.alloc(new_reserved * 4);
        let old = e.mem.u32(array + 4);
        for i in 0..size {
            let word = e.mem.u32(old + 4 * i);
            e.mem.set_u32(block + 4 * i, word);
        }
        e.mem.set_u32(array + 4, block);
        e.mem.set_u32(array + 12, new_reserved);
    }
    e.mem.set_u32(array + 8, size + 1);
    ret(size)
}

fn array_clear_double(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0] + 8, 0);
    ret(0)
}

fn list_remove_node_double(e: &mut Engine, a: &[u32]) -> Ret {
    let node = e.mem.u32(a[1]);
    ret(e.mem.u32(node + 8))
}

fn list_add_tail_double(e: &mut Engine, a: &[u32]) -> Ret {
    let list = a[0];
    let element = e.mem.u32(a[1]);
    let node = e.mem.alloc(12);
    e.mem.set_u32(node + 8, element);
    let tail = e.mem.u32(list + 4);
    if tail == 0 {
        e.mem.set_u32(list, node);
    } else {
        e.mem.set_u32(tail, node);
        e.mem.set_u32(node + 4, tail);
    }
    e.mem.set_u32(list + 4, node);
    let count = e.mem.u32(list + 8);
    e.mem.set_u32(list + 8, count + 1);
    ret(node)
}

fn interlocked_decrement_double(e: &mut Engine, a: &[u32]) -> Ret {
    let value = e.mem.i32(a[0]).wrapping_sub(1);
    e.mem.set_i32(a[0], value);
    ret(value as u32)
}

fn world(e: &mut Engine) {
    for page in [
        0x0101_1000u32,
        0x0101_2000,
        0x0101_6000,
        0x0101_e000,
        0x0101_f000,
        0x0102_1000,
        0x0102_b000,
        0x0104_f000,
        0x0107_4000,
        0x0109_4000,
        0x0109_b000,
        0x011a_9000,
        0x011c_7000,
        0x011d_e000,
        0x011f_3000,
        0x011f_4000,
        0x011f_6000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(MINUS_ONE, -1.0f32);
    e.set_global(ZERO_DOUBLE, 0.0f64);
    e.set_global(COLOR_DIVISOR, 255.0f64);
    e.set_global(SCREEN_HALF_WIDTH, 640.0f64);
    e.set_global(WIDE_SCALE, 1.33333f32);
    e.set_global(TWO_DOUBLE, 2.0f64);
    e.set_global(TEXT_DEPTH, -50.0f32);
    e.set_global(ANGLE_FIRST, std::f32::consts::FRAC_PI_2);
    e.set_global(ANGLE_SECOND, -std::f32::consts::FRAC_PI_2);
    e.set_global(ANGLE_THIRD, std::f32::consts::PI);
    e.set_global(HALF, 0.5f32);
    e.set_global(LINE_HEIGHT_BIAS, 3.0f64);
    e.set_global(WRAP_WIDTH_SCALE, 1.5f64);
    e.set_global(FRAME_TIME, 1.0f32);
    e.set_global(COLOR_SETTING_VALUE, 0xff80_4000u32);
    e.set_global(FONT_SETTING_VALUE, 1i32);
    e.set_global(LINE_HEIGHT_SETTING_VALUE, 5i32);
    e.set_global(LEFT_MARGIN_SETTING_VALUE, 20i32);

    let fonts = e.mem.alloc(16);
    let font_one = e.mem.alloc(0x40);
    let font_two = e.mem.alloc(0x40);
    let metrics = e.mem.alloc(4);
    e.mem.set_f32(metrics, 14.0);
    e.mem.set_u32(font_one + 0x38, metrics);
    e.mem.set_u32(fonts, font_one);
    e.mem.set_u32(fonts + 4, font_two);
    e.set_global(FONT_MANAGER, fonts);

    vtable(e, ROOT_VTABLE, &[(0xdc, ATTACH), (0xe8, REMOVE)]);
    vtable(
        e,
        NODE_VTABLE,
        &[
            (4, DELETE_THIS),
            (8, NODE_RTTI_TARGET),
            (0xdc, ATTACH),
            (0xe8, REMOVE),
        ],
    );
    vtable(
        e,
        OTHER_VTABLE,
        &[(4, DELETE_THIS), (8, OTHER_RTTI_TARGET), (0xe8, REMOVE)],
    );
    vtable(e, EXTRA_CLASS_VTABLE, &[(8, 0x00a1_1b70)]);
    e.mem.map(OTHER_RTTI_RECORD, 0x10);
    e.mem.map(ROOT, 0x100);
    e.mem.set_u32(ROOT, ROOT_VTABLE);

    e.register(SET_NODE, set_node_double);
    e.register(STRING_SET, string_set_double);
    e.register(STRING_COPY, string_copy_double);
    e.register(IS_DEBUG_TEXT_VISIBLE, |_, _| ret(1));
    e.register(GET_DEBUG_TEXT_ROOT, |_, _| ret(ROOT));
    e.register(IS_IN_MENU_MODE, |_, _| ret(0));
    e.register(ENTER_CRITICAL_SECTION, |_, _| ret(0));
    e.register(LEAVE_CRITICAL_SECTION, |_, _| ret(0));
    e.register(INTERLOCKED_DECREMENT, interlocked_decrement_double);
    e.register(ATTACH, |_, _| ret(0));
    e.register(REMOVE, |_, _| ret(0));
    e.register(DELETE_THIS, |_, _| ret(0));
    e.register(NODE_RTTI_TARGET, |_, _| ret(NODE_RTTI));
    e.register(OTHER_RTTI_TARGET, |_, _| ret(OTHER_RTTI_RECORD));
    e.register(NEW_OBJECT, |e, a| ret(e.mem.alloc(a[0])));
    e.register(DELETE_OBJECT, |e, a| {
        e.mem.free(a[0]);
        ret(0)
    });
    e.register(VECTOR_CONSTRUCTOR_ITERATOR, |_, _| ret(0));
    e.register(VECTOR_DESTRUCTOR_ITERATOR, |_, _| ret(0));
    e.register(ARRAY_CONSTRUCTOR, |_, a| ret(a[0]));
    e.register(ARRAY_CLEAR, array_clear_double);
    e.register(ARRAY_GROW, array_grow_double);
    e.register(LIST_REMOVE_NODE, list_remove_node_double);
    e.register(LIST_ADD_TAIL, list_add_tail_double);
}

fn new_debug_text(e: &mut Engine) -> Ptr<DebugText> {
    e.new_object()
}

fn show(
    e: &mut Engine,
    this: Ptr<DebugText>,
    index: u32,
    text: &str,
    x: f32,
    y: f32,
    justify: i32,
) -> u32 {
    let entry = entry_at(this, index);
    let node = e.mem.alloc(0xb4);
    e.mem.set_u32(node, NODE_VTABLE);
    e.mem.set_u32(node + 4, 1);
    e.set(entry, DebugTextData::spNode, Ptr::new(node));
    e.set(entry, DebugTextData::fX, x);
    e.set(entry, DebugTextData::fY, y);
    e.set(entry, DebugTextData::iJustify, justify);
    e.set(entry, DebugTextData::fDie, -1.0);
    set_string(e, entry.at(DebugTextData::pText).addr(), text);
    node
}

fn queue(
    e: &mut Engine,
    this: Ptr<DebugText>,
    kind: u32,
    text: &str,
    x: f32,
    y: f32,
    justify: i32,
) -> Ptr<SPrintData> {
    let data = Ptr::<DebugTextData>::new(e.mem.alloc(0x2c));
    e.set(data, DebugTextData::fX, x);
    e.set(data, DebugTextData::fY, y);
    e.set(data, DebugTextData::iJustify, justify);
    set_string(e, data.at(DebugTextData::pText).addr(), text);
    let print_data = Ptr::<SPrintData>::new(e.mem.alloc(0x18));
    e.set(print_data, SPrintData::pTextData, data);
    e.set(print_data, SPrintData::eType, kind);
    e.set(print_data, SPrintData::fDie, 2.5);
    let queue = this.at(DebugText::xPrintData);
    let slot = e.mem.alloc(4);
    e.mem.set_u32(slot, print_data.addr());
    array_grow_double(e, &[queue.addr()]);
    let size = e.get(queue, BSSimpleArray::iSize);
    let buffer = e.get(queue, BSSimpleArray::pBuffer);
    e.mem.set_u32(buffer + 4 * (size - 1), print_data.addr());
    e.mem.free(slot);
    print_data
}

fn one_floating_text(e: &mut Engine, this: Ptr<DebugText>, die: f32) -> Ptr<DebugTextData> {
    let element = Ptr::<DebugTextData>::new(e.mem.alloc(0x2c));
    let billboard = e.mem.alloc(0xb4);
    e.mem.set_u32(billboard, NODE_VTABLE);
    e.mem.set_u32(billboard + 4, 2);
    e.mem.set_u32(billboard + 0x18, ROOT);
    e.set(element, DebugTextData::spNode, Ptr::new(billboard));
    e.set(element, DebugTextData::fDie, die);
    let node = e.mem.alloc(12);
    e.mem.set_u32(node + 8, element.addr());
    e.set(
        this.at(DebugText::xFloatingTextList),
        NiTPointerList::m_pkHead,
        node,
    );
    element
}

fn drain_world(e: &mut Engine) -> Ptr<DebugText> {
    builder_world(e);
    let this = new_debug_text(e);
    e.register(LINE_BREAK_TEXT, |_, _| ret(0));
    e.register(STRING_COMPARE, |e, a| {
        let shown = e.mem.u32(a[0]);
        ret((e.mem.cstr(shown) != e.mem.cstr(a[1])) as u32)
    });
    e.register(REPORT_ERROR, |_, _| ret(0));
    this
}

fn builder_world(e: &mut Engine) {
    world(e);
    e.register(IS_CONSOLE_VISIBLE, |_, _| ret(1));
    e.register(GET_SCREEN_HEIGHT, |_, _| Ret {
        st0: 1080.0,
        ..Ret::default()
    });
    e.register(NODE_CONSTRUCTOR, |e, a| {
        e.mem.set_u32(a[0], NODE_VTABLE);
        e.mem.set_u32(a[0] + 0x30, 3);
        ret(a[0])
    });
    e.register(FLOATING_NODE_CONSTRUCTOR, |e, a| {
        e.mem.set_u32(a[0], NODE_VTABLE);
        ret(a[0])
    });
    e.register(STRING_FROM_TEXT, |e, a| {
        string_set_double(e, &[a[0], a[1], 0]);
        ret(a[0])
    });
    e.register(GET_PROPERTY, |e, _| ret(e.mem.alloc(0x80)));
    e.register(PROPERTY_CONSTRUCTOR, |_, a| ret(a[0]));
    e.register(PROPERTY_SETTER, |_, _| ret(0));
    e.register(ATTACH_PROPERTY, |_, _| ret(0));
    e.register(UPDATE_PROPERTIES, |_, _| ret(0));
    e.register(UPDATE, |_, _| ret(0));
    e.register(UPDATE_DATA_CONSTRUCTOR, |_, _| ret(0));
    e.register(SET_NAME, |_, _| ret(0));
    e.register(FIXED_STRING_CREATE, |e, _| ret(e.mem.alloc(16) + 8));
    e.register(FIXED_STRING_RELEASE, |_, _| ret(0));
    e.register(PREPARE_OBJECT, |_, _| ret(0));
    e.register(ADD_EXTRA_DATA, |_, _| ret(0));
    e.register(EXTRA_DATA_CONSTRUCTOR, |_, a| ret(a[0]));
    e.register(FABS, |_, a| Ret {
        st0: f64::from_bits(a[0] as u64 | (a[1] as u64) << 32).abs(),
        ..Ret::default()
    });

    e.register(MATRIX_MULTIPLY, |e, a| {
        for i in 0..9 {
            let word = e.mem.u32(a[0] + 4 * i);
            e.mem.set_u32(a[1] + 4 * i, word);
        }
        ret(a[1])
    });
    e.register(MAKE_STRING, |e, _| ret(e.mem.alloc(0xa0)));
}

fn set_extras(e: &mut Engine, node: u32, objects: &[u32]) {
    let array = e.mem.alloc(4 * objects.len().max(1) as u32);
    for (i, object) in objects.iter().enumerate() {
        e.mem.set_u32(array + 4 * i as u32, *object);
    }
    e.mem.set_u32(node + 0x10, array);
    e.mem.set_u16(node + 0x14, objects.len() as u16);
}

fn new_extra(e: &mut Engine, height: i32, old_center: i32, billboard: u32) -> u32 {
    let extra = e.mem.alloc(0x20);
    e.mem.set_u32(extra, EXTRA_CLASS_VTABLE);
    e.mem.set_u32(extra + 0xc, billboard);
    e.mem.set_i32(extra + 0x18, height);
    e.mem.set_i32(extra + 0x1c, old_center);
    extra
}

fn new_node(e: &mut Engine) -> u32 {
    let node = e.mem.alloc(0xb4);
    e.mem.set_u32(node, NODE_VTABLE);
    node
}

pub(super) fn floating_world(e: &mut Engine) -> (Ptr<DebugText>, u32) {
    builder_world(e);
    e.map(INSTANCE & !0xfff, 0x1000);
    e.mem.set_f32(DEFAULT_BOUND + 8, 12.0);
    let this = e.call(0x00a0_d9e0, &[1]).ptr::<DebugText>();
    let node = new_node(e);
    (this, node)
}

pub(super) fn check(diff: Diff) -> Diff {
    diff.control_words(&[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f])
        .family_with_doubles(&DISPATCH)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::extra_data::EXTRA_DATA)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&engine_typed::game_update::GAME_UPDATE)
        .family_with_doubles(&engine_typed::interface::INTERFACE)
        .family_with_doubles(&engine_typed::magic::MAGIC)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .family_with_doubles(&engine_typed::sky::SKY)
}

#[test]
fn tick() {
    Diff::new(entry!(0x00a0_df80, debug_queue::tick()))
        .with(check)
        .setup(|e, _| {
            world(e);
            e.register(IS_IN_MENU_MODE, |_, _| ret(1));

            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_df80, debug_queue::tick()))
        .with(check)
        .setup(|e, _| {
            world(e);
            e.map(INSTANCE & !0xfff, 0x1000);
            let this = e.call(0x00a0_d9e0, &[1]).ptr::<DebugText>();

            let _node_zero = show(e, this, 0, "a", 1.0, 1.0, 1);
            e.set(entry_at(this, 0), DebugTextData::fDie, 0.5);
            show(e, this, 1, "b", 2.0, 2.0, 1);
            e.set(entry_at(this, 1), DebugTextData::fDie, 5.0);
            show(e, this, 2, "c", 3.0, 3.0, 1);

            let list = this.at(DebugText::xFloatingTextList);

            let mut elements: Vec<(Ptr<DebugTextData>, u32, u32)> = vec![];
            for (references, die) in [(1u32, 9.0f32), (2, 0.25), (2, 4.0)] {
                let element = Ptr::<DebugTextData>::new(e.mem.alloc(0x2c));
                let billboard = e.mem.alloc(0xb4);
                e.mem.set_u32(billboard, NODE_VTABLE);
                e.mem.set_u32(billboard + 4, references);
                e.mem.set_u32(billboard + 0x18, ROOT);
                e.set(element, DebugTextData::spNode, Ptr::new(billboard));
                e.set(element, DebugTextData::fDie, die);
                let node = e.mem.alloc(12);
                e.mem.set_u32(node + 8, element.addr());
                match elements.last() {
                    Some((_, _, previous)) => e.mem.set_u32(*previous, node),
                    None => e.set(list, NiTPointerList::m_pkHead, node),
                }
                elements.push((element, billboard, node));
            }

            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_df80, debug_queue::tick()))
        .with(check)
        .setup(|e, _| {
            world(e);
            e.map(INSTANCE & !0xfff, 0x1000);
            let this = e.call(0x00a0_d9e0, &[1]).ptr::<DebugText>();

            let _node = show(e, this, 0, "a", 1.0, 1.0, 1);
            e.set(entry_at(this, 0), DebugTextData::fDie, 1.0);
            let _element = one_floating_text(e, this, 1.0);

            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_df80, debug_queue::tick()))
        .with(check)
        .setup(|e, _| {
            world(e);
            e.map(INSTANCE & !0xfff, 0x1000);
            e.set_global(FRAME_TIME, f32::NAN);
            let this = e.call(0x00a0_d9e0, &[1]).ptr::<DebugText>();

            let _node = show(e, this, 0, "a", 1.0, 1.0, 1);
            e.set(entry_at(this, 0), DebugTextData::fDie, 0.5);
            let _element = one_floating_text(e, this, 0.5);

            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn reset() {
    Diff::new(entry!(0x00a0_e2a0, debug_queue::reset(Ptr<DebugText>)))
        .with(check)
        .setup(|e, _| {
            world(e);
            let this = new_debug_text(e);
            e.register(GET_FULL_HELP, |_, _| ret(0));
            e.register(FTOL, |_, a| {
                let value = f64::from_bits(a[0] as u64 | (a[1] as u64) << 32);
                ret(u32::from_ne_bytes(
                    engine_core::x87::fistp_chop(value).to_ne_bytes(),
                ))
            });
            args![this].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn drain() {
    Diff::new(entry!(0x00a0_e770, debug_queue::drain(Ptr<DebugText>)))
        .with(check)
        .setup(|e, _| {
            let this = drain_world(e);
            let tls = e.tls();
            e.mem.set_u32(tls + 0x2b4, 9);
            let print_data = queue(e, this, 1, "abc", 10.0, 20.0, 1);
            let data = e.get(print_data, SPrintData::pTextData);
            e.set(data.at(DebugTextData::Color), NiColorA::g, 0.5);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_e770, debug_queue::drain(Ptr<DebugText>)))
        .with(check)
        .setup(|e, _| {
            let this = drain_world(e);
            show(e, this, 0, "abc", 10.0, 20.0, 1);
            queue(e, this, 1, "abc", 10.0, 20.0, 1);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_e770, debug_queue::drain(Ptr<DebugText>)))
        .with(check)
        .setup(|e, _| {
            let this = drain_world(e);
            show(e, this, 2, "old", 10.0, 20.0, 1);
            queue(e, this, 1, "new", 10.0, 20.0, 1);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_e770, debug_queue::drain(Ptr<DebugText>)))
        .with(check)
        .setup(|e, _| {
            let this = drain_world(e);
            let print_data = queue(e, this, 1, "one\ntwo\nthree", 10.0, 20.0, 1);
            e.set(print_data, SPrintData::iLineNumber, 2);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_e770, debug_queue::drain(Ptr<DebugText>)))
        .with(check)
        .setup(|e, _| {
            let this = drain_world(e);
            let print_data = queue(e, this, 1, "one\ntwo", 10.0, 20.0, 1);
            e.set(print_data, SPrintData::iLineNumber, 3);
            queue(e, this, 1, "next", 11.0, 20.0, 1);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_e770, debug_queue::drain(Ptr<DebugText>)))
        .with(check)
        .setup(|e, _| {
            let this = drain_world(e);
            queue(e, this, 1, "", 10.0, 20.0, 1);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_e770, debug_queue::drain(Ptr<DebugText>)))
        .with(check)
        .setup(|e, _| {
            let this = drain_world(e);
            for index in 0..200 {
                e.set(entry_at(this, index), DebugTextData::iJustify, 1);
                e.set(
                    entry_at(this, index),
                    DebugTextData::fX,
                    index as f32 + 100.0,
                );
            }
            queue(e, this, 1, "abc", 10.0, 20.0, 1);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_e770, debug_queue::drain(Ptr<DebugText>)))
        .with(check)
        .setup(|e, _| {
            let this = drain_world(e);
            e.register(GET_DEBUG_TEXT_ROOT, |_, _| ret(0));
            let tls = e.tls();
            e.mem.set_u32(tls + 0x2b4, 9);
            queue(e, this, 1, "abc", 10.0, 20.0, 1);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_e770, debug_queue::drain(Ptr<DebugText>)))
        .with(check)
        .setup(|e, _| {
            let this = drain_world(e);
            show(e, this, 4, "old", 12.0, 14.0, 2);
            let print_data = queue(e, this, 0, "fresh", 0.0, 0.0, 0);
            e.set(print_data, SPrintData::iIndex, 4);

            args![this].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn queue_update() {
    Diff::new(entry!(
        0x00a0_f730,
        debug_queue::queue_update(Ptr<DebugText>, u32, i32) -> i32
    ))
    .with(check)
    .setup(|e, _| {
        world(e);
        let this = new_debug_text(e);
        let text = put_text(e, "first");
        args![this, text, 4i32].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn print() {
    Diff::new(entry!(
        0x00a0_f8b0,
        debug_queue::print(Ptr<DebugText>, u32, f32, f32, i32, i32, f32, i32, Ptr) -> u32
    ))
    .with(check)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        let this = new_debug_text(e);
        let text = put_text(e, "abc");
        let (x, y, die) = if c.word(0) == 0 {
            (10.0f32, 20.0f32, 4.5f32)
        } else {
            (
                f32::from_bits(0x7f80_0011),
                f32::from_bits(0xff80_0022),
                f32::from_bits(0x7f80_0033),
            )
        };
        args![this, text, x, y, 2i32, 3i32, die, 6i32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_f8b0,
        debug_queue::print(Ptr<DebugText>, u32, f32, f32, i32, i32, f32, i32, Ptr) -> u32
    ))
    .with(check)
    .inputs(&[Input::Of(&[0x4110_0000, 0x7f80_0033])])
    .setup(|e, c| {
        world(e);
        let this = new_debug_text(e);
        let _first = queue(e, this, 1, "old", 10.0, 20.0, 2);
        let colors = e.mem.alloc(16);
        for (i, lane) in [0.25f32, 0.5, 0.75, 1.0].iter().enumerate() {
            e.mem.set_f32(colors + 4 * i as u32, *lane);
        }
        let text = put_text(e, "new");
        args![
            this,
            text,
            10.0f32,
            20.0f32,
            2i32,
            5i32,
            c.word(0),
            7i32,
            colors
        ]
        .to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn create_rounds_before_scaling_and_centering() {
    Diff::new(entry!(
        0x00a0_fe20,
        debug_queue::create(Ptr<DebugText>, u32, f32, f32, i32, i32, Ptr) -> Ptr
    ))
    .with(check)
    .control_words(&[0x007f, 0x027f])
    .setup(|e, _| {
        builder_world(e);
        let this = new_debug_text(e);
        e.mem.set_u8(WIDE_FLAG, 1);
        e.register(GET_SCREEN_HEIGHT, |_, _| Ret {
            st0: 720.0,
            ..Ret::default()
        });
        e.register(UPDATE_PROPERTIES, |e, a| {
            let expected = match engine_core::x87::control_word() {
                0x007f => (0xc455_4cab, 0x43b3_f334),
                0x027f => (0xc455_4caa, 0x43b3_f333),
                word => panic!("unexpected control word {word:x}"),
            };
            assert_eq!((e.mem.u32(a[0] + 0x58), e.mem.u32(a[0] + 0x60)), expected);
            ret(0)
        });
        let text = put_text(e, "hi");
        args![this, text, 0.1f32, 0.1f32, 3i32, 0i32, 0u32].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn create() {
    Diff::new(entry!(
        0x00a0_fe20,
        debug_queue::create(Ptr<DebugText>, u32, f32, f32, i32, i32, Ptr) -> Ptr
    ))
    .with(check)
    .setup(|e, _| {
        builder_world(e);
        let this = new_debug_text(e);
        let tls = e.tls();
        e.mem.set_u32(tls + 0x2b4, 5);
        let text = put_text(e, "hi");

        args![this, text, 700.0f32, 100.0f32, 3i32, 0i32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_fe20,
        debug_queue::create(Ptr<DebugText>, u32, f32, f32, i32, i32, Ptr) -> Ptr
    ))
    .with(check)
    .setup(|e, _| {
        builder_world(e);
        let this = new_debug_text(e);
        e.mem.set_u8(WIDE_FLAG, 1);
        let color = e.mem.alloc(16);
        for (i, lane) in [0.1f32, 0.2, 0.3, 0.4].iter().enumerate() {
            e.mem.set_f32(color + 4 * i as u32, *lane);
        }
        let text = put_text(e, "hi");
        args![this, text, 700.0f32, 100.0f32, 2i32, 2i32, color].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_fe20,
        debug_queue::create(Ptr<DebugText>, u32, f32, f32, i32, i32, Ptr) -> Ptr
    ))
    .with(check)
    .setup(|e, _| {
        builder_world(e);
        let this = new_debug_text(e);
        let empty = put_text(e, "");
        args![this, empty, 1.0f32, 2.0f32, 1i32, 0i32, 0u32].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn copy_at() {
    Diff::new(entry!(
        0x00a1_03e0,
        debug_queue::copy_at(Ptr<DebugText>, u32, f32, f32, i32) -> bool
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let (x, y, justify) = match c.word(0) {
            0 => (10.0f32, 20.0f32, 1i32),
            1 => (30.0, 40.0, 2),
            _ => (1.0, 1.0, 1),
        };
        world(e);
        e.register(STRNCPY, |e, a| {
            let text = e.mem.cstr(a[1]);
            e.mem.set_cstr(a[0], &text);
            ret(a[0])
        });
        let this = new_debug_text(e);
        queue(e, this, 1, "queued", 10.0, 20.0, 1);
        show(e, this, 7, "shown", 10.0, 20.0, 1);
        show(e, this, 8, "other", 30.0, 40.0, 2);
        let out = e.mem.alloc(0x800);
        e.mem.set_cstr(out, b"junk");
        args![this, out, x, y, justify].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn text_at() {
    Diff::new(entry!(
        0x00a1_0630,
        debug_queue::text_at(Ptr<DebugText>, f32, f32, i32) -> u32
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let (x, y, justify) = match c.word(0) {
            0 => (10.0f32, 20.0f32, 1i32),
            1 => (30.0, 40.0, 2),
            _ => (1.0, 1.0, 1),
        };
        world(e);
        let this = new_debug_text(e);
        queue(e, this, 1, "queued", 10.0, 20.0, 1);
        show(e, this, 199, "last", 30.0, 40.0, 2);

        args![this, x, y, justify].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn create_floating() {
    Diff::new(entry!(
        0x00a1_0770,
        debug_queue::create_floating(u32, f32, f32, f32, u32, u32, u32, u8) -> Ptr
    ))
    .with(check)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        builder_world(e);
        let flag = c.word(0);
        if flag == 0 {
            e.register(MAKE_STRING, |_, _| ret(0));
        }
        let text = put_text(e, "float");
        let color = if flag == 0 { 0u32 } else { 0x0800_6000 };
        args![text, 1.5f32, 2.5f32, -3.0f32, flag, 2u32, color, flag].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn update_floating() {
    Diff::new(entry!(0x00a1_0c00, debug_queue::update_floating(Ptr, u32, i32, f32) -> bool))
        .goes_by_address(&[0x00b5_7e30])
        .with(check)
        .inputs(&[Input::Of(&[0x4090_0000, 0x7f80_0033])])
        .setup(|e, c| {
            let (_, node) = floating_world(e);
            let text = put_text(e, "msg");

            args![node, text, 30i32, c.word(0)].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_0c00, debug_queue::update_floating(Ptr, u32, i32, f32) -> bool))
        .goes_by_address(&[0x00b5_7e30])
        .with(check)
        .inputs(&[Input::Of(&[0x40f0_0000, 0x7f80_0033])])
        .setup(|e, c| {
            let (this, node) = floating_world(e);
            let billboard = new_node(e);
            let extra = new_extra(e, 30, 12, billboard);
            set_extras(e, node, &[extra]);
            let element = Ptr::<DebugTextData>::new(e.mem.alloc(0x2c));
            e.set(element, DebugTextData::spNode, Ptr::new(billboard));
            let list_node = e.mem.alloc(12);
            e.mem.set_u32(list_node + 8, element.addr());
            let list = this.at(DebugText::xFloatingTextList);
            e.set(list, NiTPointerList::m_pkHead, list_node);
            let text = put_text(e, "msg");

            args![node, text, 30i32, c.word(0)].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_0c00, debug_queue::update_floating(Ptr, u32, i32, f32) -> bool))
        .goes_by_address(&[0x00b5_7e30])
        .with(check)
        .setup(|e, _| {
            let (_, node) = floating_world(e);
            let old_billboard = new_node(e);
            let extra = new_extra(e, 30, 12, old_billboard);
            set_extras(e, node, &[extra]);
            let text = put_text(e, "msg");

            args![node, text, 30i32, 7.5f32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_0c00, debug_queue::update_floating(Ptr, u32, i32, f32) -> bool))
        .goes_by_address(&[0x00b5_7e30])
        .with(check)
        .setup(|e, _| {
            floating_world(e);
            let text = put_text(e, "msg");
            args![0u32, text, 30i32, 1.0f32].to_vec()
        })
        .run()
        .assert_same();
}
