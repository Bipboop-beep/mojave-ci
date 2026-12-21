//! Havok data dictionary, monitor trees and MOPP command assembly.
use super::height_field_bv_tree::allocator as router_allocator;
use super::height_field_bv_tree::allocator as assembler_router_allocator;
use super::height_field_bv_tree::allocator as heap_allocator;
use super::hkdataobjectdict_b::array_push_word;
use super::hkdataobjectdict_e::release_object_if_set;
use crate::havok::convex_hulls::reset_array_header as array_init_empty;
use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;

type Lanes = [u32; 4];
pub mod tracker {

    pub const CLASS_MAP: u32 = 0x00;

    pub const DERIVED_MAP: u32 = 0x10;

    pub const OBJECT_MAP: u32 = 0x30;

    pub const INTERNED_NAMES: u32 = 0x4c;

    pub const CLASS_HANDLES: u32 = 0x5c;

    pub const ARRAY_MAP: u32 = 0x6c;
}
pub mod multi_map {
    pub const ENTRIES: u32 = 0x00;
    pub const MAP: u32 = 0x0c;
    pub const FREE_HEAD: u32 = 0x18;
}
layout! {

    pub struct ArrayOfTuplesView: 0x14 {

        0x0c tuples: Ptr<ArrayOfTuplesImplementation>,

        0x10 first_index: i32,
    }

    pub struct ArrayOfTuplesImplementation: 0x28 {

        0x0c view: Inline<ArrayOfTuplesView>,

        0x20 elements: Ptr,

        0x24 tuple_size: i32,
    }

    pub struct HkDataWorldDict: 0x0c {

        0x06 kind: u16,

        0x08 tracker: Ptr<ObjectTracker>,
    }

    pub struct ObjectTracker: 0x88 {

        0x2c contents: Ptr,
    }

    pub struct HkDataClassDict: 0x40 {
        0x08 reference_count: i32,

        0x0c world: Ptr<HkDataWorldDict>,

        0x14 version: i32,

        0x18 parent: Ptr<HkDataClassDict>,

        0x28 members: Ptr,
        0x2c member_count: i32,
    }

    pub struct HkDataObjectDict: 0x1c {

        0x04 memory_size: u16,

        0x06 external_count: i16,
        0x08 reference_count: i32,
        0x0c class: Ptr<HkDataClassDict>,

        0x10 members: Ptr,
        0x14 member_count: i32,
        0x18 capacity_and_flags: u32,
    }
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
const ASSEMBLER_ADD_REFERENCE: u32 = 0x00c9_0510;
const ASSEMBLER_VTABLE: u32 = 0x010e_a5dc;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const CHILDREN: u32 = 0x30;
const CLASS_MEMBER_ACCESSOR_AS_CSTRING: u32 = 0x00d8_7220;
const COUNTS: u32 = 0x20;
const DATA_CLASS_GET_NUM_DECLARED_MEMBERS: u32 = 0x00db_a6f0;
const DATA_OBJECT_TYPE_NAME: u32 = 0x011b_7bfc;
const DEFAULT_CLASS_HANDLE: u32 = 0x011b_7c00;
const ERROR_REPORTER: u32 = 0x0126_8360;
const GLYPH_TABLE: u32 = 0x011b_dea0;
const HK_CLASS_GET_ATTRIBUTE: u32 = 0x00d4_7260;
const HK_CLASS_GET_DECLARED_MEMBER: u32 = 0x00d4_6f80;
const HK_CLASS_GET_DESCRIBED_VERSION: u32 = 0x00d4_7120;
const HK_CLASS_GET_NUM_DECLARED_MEMBERS: u32 = 0x00d4_6f70;
const HK_CLASS_MEMBER_GET_ATTRIBUTE: u32 = 0x00d8_6960;
const HK_CLASS_MEMBER_GET_CSTYLE_ARRAY_SIZE: u32 = 0x00d8_6940;
const LIMIT_UNSET: u32 = 0x0101_2054;
const NODE_FLAGS: u32 = 0x50;
const NODE_KIND: u32 = 0x54;
const NODE_NAME: u32 = 0x4c;
const NODE_SIZE: u32 = 0x58;
const NOT_OWNED: u32 = 0x8000_0000;
const ONE_DOUBLE: u32 = 0x0101_2070;
const PLANE_DIRECTIONS: [(u32, [i8; 3]); 13] = [
    (0x000, [1, 0, 0]),
    (0x020, [0, 1, 0]),
    (0x040, [0, 0, 1]),
    (0x060, [0, 1, 1]),
    (0x080, [1, 0, 1]),
    (0x0a0, [1, 1, 0]),
    (0x0c0, [0, 1, -1]),
    (0x0e0, [1, 0, -1]),
    (0x100, [1, -1, 0]),
    (0x120, [1, 1, 1]),
    (0x140, [1, 1, -1]),
    (0x160, [1, -1, 1]),
    (0x180, [1, -1, -1]),
];
const PLANE_FIFTH: u32 = 0x0101_df44;
const PLANE_HALF: u32 = 0x0101_6248;
const PLANE_NEGATIVE_ONE: u32 = 0x0101_2054;
const PLANE_ONE: u32 = 0x0101_2068;
const PLANE_QUARTER: u32 = 0x0101_622c;
const PLANE_THREE: u32 = 0x0101_7718;
const PLANE_THREE_TENTHS: u32 = 0x0101_7870;
const PLANE_TWENTIETH: u32 = 0x0101_81bc;
const PLANE_VALUE_32: u32 = 0x010e_a5d4;
const PLANE_VALUE_34: u32 = 0x010e_a5d0;

const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const SCALE_FACTOR: u32 = 0x0106_b9e8;
const SCALE_INFO_FACTOR: u32 = 0x0108_e058;
const SCALE_INFO_FLOOR: u32 = 0x0101_2060;
const SCALE_INFO_NUMERATOR: u32 = 0x010e_a5c8;
const SNPRINTF: u32 = 0x00cb_0f60;
const SORT_COMPARE: u32 = 0x00e1_0740;
const SPLIT_LANE_FILL: u32 = 0x0101_1d78;
const START_TIME: u32 = 0x40;
const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
const TEXT_ABOUT_TO_BE_REMOVED: u32 = 0x010d_7310;
const TEXT_FROM_OUTSIDE_THE_WORLD: u32 = 0x010d_7378;
const TEXT_SOURCE_FILE: u32 = 0x010d_72d4;
const TEXT_THE_OBJECT_OF_CLASS: u32 = 0x010d_72f8;
const TEXT_TYPE_NAME: u32 = 0x010d_4790;
const THOUSANDTH: u32 = 0x0101_6978;
const TICK_THRESHOLD: u32 = 0x0101_712c;
const TWO_POW_32: u32 = 0x0109_9378;
const TWO_POW_32_DOUBLE: u32 = 0x0101_a6b8;
const UID_FROM_CLASS_VERSION_CACHE: u32 = 0x00dc_8d20;

fn mul(a: f32, b: f32) -> f32 {
    a * b
}
fn sub(a: f32, b: f32) -> f32 {
    a - b
}
fn add(a: f32, b: f32) -> f32 {
    a + b
}
pub fn add_object_reference(e: &mut Engine, object: u32) {
    let count = e.mem.u32(object + 8).wrapping_add(1);
    e.mem.set_u32(object + 8, count);
}

fn adopt_class_handle(e: &mut Engine, result: u32, out: u32, handle_slot: u32) -> u32 {
    let handle = e.mem.u32(result);
    if handle != 0 {
        e.call(ADD_REFERENCE, &args![handle]);
    }
    e.call(REMOVE_REFERENCE, &args![DEFAULT_CLASS_HANDLE]);
    let held = e.mem.u32(out);
    let handle = e.mem.u32(result);
    e.mem.set_u32(handle_slot, handle);
    if held != 0 {
        e.call(REMOVE_REFERENCE, &args![held]);
    }
    e.mem.set_u32(out, 0);
    handle
}

fn allocate_node(e: &mut Engine, parent: u32, name: u32, kind: u32) -> u32 {
    let allocator = heap_allocator(e);
    let block = e.vcall(allocator, 4, &args![NODE_SIZE]).u32();
    if block == 0 {
        return 0;
    }
    {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_d000,
            crate::havok::allocator_tables::hkmonitorstreamanalyzer_node(
                e,
                crate::word_as(Ptr::<()>::new(block)),
                crate::word_as(Ptr::<()>::new(parent)),
                crate::word_as(name),
                crate::word_as(kind)
            )
        ))
        .ptr::<()>()
    }
    .addr()
}

fn append_named_node(e: &mut Engine, array: u32, name: u32) -> u32 {
    let allocator = object_allocator(e);
    let size = e.mem.u32(array + 4);
    reserve_at_least(e, allocator, array, size.wrapping_add(1), NODE_SIZE);
    let element = e
        .mem
        .u32(array + 4)
        .wrapping_mul(NODE_SIZE)
        .wrapping_add(e.mem.u32(array));
    if element != 0 {
        e.mem.set_u32(element + CHILDREN, 0);
        e.mem.set_u32(element + CHILDREN + 4, 0);
        e.mem.set_u32(element + CHILDREN + 8, NOT_OWNED);
    }
    let grown = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, grown.wrapping_add(1));
    let element = size.wrapping_mul(NODE_SIZE).wrapping_add(e.mem.u32(array));
    if element == 0 {
        0
    } else {
        {
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e0_d000,
                crate::havok::allocator_tables::hkmonitorstreamanalyzer_node(
                    e,
                    crate::word_as(Ptr::<()>::new(element)),
                    crate::word_as(Ptr::<()>::new(0)),
                    crate::word_as(name),
                    crate::word_as(0)
                )
            ))
            .ptr::<()>()
        }
        .addr()
    }
}

pub fn array_free(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}

pub fn array_grow_if_full(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(element_size)
            )
        );
    }
}

fn array_insert(e: &mut Engine, destination: u32, index: u32, source: u32) {
    let data = e.mem.u32(source);
    let count = e.mem.u32(source + 4);
    let allocator = assembler_router_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_1e20,
        crate::havok::operations::hkvisualdebugger_invoke(
            e,
            crate::word_as(destination),
            crate::word_as(allocator),
            crate::word_as(index),
            crate::word_as(data),
            crate::word_as(count)
        )
    );
}

fn array_push_slot(e: &mut Engine, array: u32) -> u32 {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    if e.mem.u32(array + 4) == e.mem.u32(array + 8) & 0x3fff_ffff {
        let allocator = e.mem.u32(router + 0x10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(8u32)
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(8));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    slot
}

fn array_push_word_from(e: &mut Engine, array: u32, source: u32) {
    let allocator = assembler_router_allocator(e);
    if e.mem.u32(array + 4) == e.mem.u32(array + 8) & 0x3fff_ffff {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(4u32)
            )
        );
    }
    let count = e.mem.u32(array + 4);
    let word = e.mem.u32(source);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(count.wrapping_mul(4)), word);
    e.mem.set_u32(array + 4, count.wrapping_add(1));
}

fn array_release(e: &mut Engine, array: u32) {
    let allocator = assembler_router_allocator(e);
    let flags = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if flags & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        e.vcall(allocator, 0x10, &args![data, (flags & 0x3fff_ffff) << 2]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}

pub fn array_reserve(e: &mut Engine, array: u32, wanted: i32, element_size: u32) {
    let allocator = router_allocator(e);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let new_capacity = capacity.wrapping_add(capacity).max(wanted);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(new_capacity),
                crate::word_as(element_size)
            )
        );
    }
}

fn build_root_info(e: &mut Engine, info: Ptr, node: Ptr, origin: Ptr) {
    {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_94a0,
            crate::havok::allocator_tables::hkp_mopp_assembler_node_info_update_extents(
                e,
                crate::word_as(info),
                crate::word_as(node),
                crate::word_as(origin)
            )
        );
    };
    e.mem.set_i32(info.addr(), -1);
    e.mem.set_u8(info.addr() + 4, 0);
    e.mem.set_u32(info.addr() + 0x24, 0x10);
    for offset in [0x28, 0x2c, 0x30, 0x34] {
        e.mem.set_u32(info.addr() + offset, 0);
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00e0_66f0,
        crate::havok::data_objects::hkp_mopp_assembler_node_info_update_offset_and_spread(
            e, info, node
        )
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00e0_9540,
        crate::havok::data_objects::hkp_mopp_assembler_node_info_calc_max_extents_significant_bits(
            e, info
        )
    );
}

fn byte_swapped(word: u32) -> u32 {
    word.swap_bytes()
}

pub(in crate::havok) fn child_at(e: &Engine, node: u32, index: u32) -> u32 {
    let data = e.mem.u32(node + CHILDREN);
    e.mem.u32(data.wrapping_add(index.wrapping_mul(4)))
}

fn child_count(e: &Engine, node: u32) -> i32 {
    e.mem.i32(node + CHILDREN + 4)
}

fn class_member_record(e: &mut Engine, class: u32, index: i32) -> u32 {
    let total = e.vcall(class, 0x24, &args![]).i32();
    let mut remaining = index
        .wrapping_sub(total)
        .wrapping_add(e.mem.i32(class + 0x2c));
    let mut owner = class;
    loop {
        if remaining >= 0 {
            let members = e.mem.u32(owner + 0x28);
            return members.wrapping_add((remaining as u32).wrapping_mul(0x18));
        }
        owner = e.mem.u32(owner + 0x18);
        if owner == 0 {
            return e.mem.u32(class + 0x28).wrapping_sub(0x18);
        }
        remaining = remaining.wrapping_add(e.mem.i32(owner + 0x2c));
    }
}

fn close_text(e: &mut Engine, stream: u32, array: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_00e0,
        crate::havok::methods::hk_ostream_destruct(e, crate::word_as(stream))
    );
    let allocator = heap_allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(allocator, 0x10, &args![data, capacity & CAPACITY_MASK]);
    }
}

fn column_gap(e: &mut Engine, stream: u32, array: u32, config: u32, column: i32) {
    if e.mem.u8(config + 0x1a) != 0 {
        put_char(e, stream, 9);
    } else {
        let gap = column
            .wrapping_sub(e.mem.i32(array + 4))
            .wrapping_add(e.mem.i32(config));
        put_spaces(e, stream, gap);
    }
}

fn count_summary(e: &Engine, node: u32) -> (u32, u32) {
    let (mut largest, mut used) = (0u32, 0u32);
    for slot in 0..8 {
        let value = u32::from(e.mem.u16(node + COUNTS + 2 * slot));
        if value != 0 {
            used += 1;
            if value > largest {
                largest = value;
            }
        }
    }
    (largest, used)
}

pub(super) fn fild_unsigned(e: &Engine, value: u32) -> f64 {
    let loaded = f64::from(value as i32);
    if (value as i32) < 0 {
        x87_add(loaded, x87_m32(e.mem.u32(TWO_POW_32)))
    } else {
        loaded
    }
}

fn find_node_by_name(e: &mut Engine, array: u32, name: u32) -> Option<u32> {
    let mut index = e.mem.i32(array + 4).wrapping_sub(1);
    while index >= 0 {
        let element = e
            .mem
            .u32(array)
            .wrapping_add((index as u32).wrapping_mul(NODE_SIZE));
        let element_name = e.mem.u32(element + NODE_NAME);
        if engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e,crate::word_as(name),crate::word_as(element_name)); registers name, element_name).u32() == 0 {
            return Some(element);
        }
        index -= 1;
    }
    None
}

fn ftol(e: &mut Engine, value: f64) -> i32 {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    ))
    .u32() as i32
}

pub(super) fn generator_push(e: &mut Engine, generator: u32, byte: u8) {
    let at = e
        .mem
        .u32(generator + 0x10)
        .wrapping_sub(e.mem.u32(generator + 0xc))
        .wrapping_add(e.mem.u32(generator + 8))
        .wrapping_sub(1);
    e.mem.set_u8(at, byte);
    let used = e.mem.u32(generator + 0xc).wrapping_add(1);
    e.mem.set_u32(generator + 0xc, used);
    if used as i32 >= e.mem.i32(generator + 8) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_6490,
            crate::havok::methods::hkp_mopp_code_generator_resize(e, crate::word_as(generator))
        );
    }
}

fn generator_used(e: &Engine, this: u32) -> u32 {
    let generator = e.mem.u32(this + 0x10);
    e.mem.u32(generator + 0xc)
}

fn indent_deeper(e: &mut Engine, array: u32) {
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4);
    e.mem.set_u8(data.wrapping_add(size).wrapping_sub(1), 0x20);
    indent_push(e, array, 0x20);
    indent_push(e, array, 0);
}

fn indent_push(e: &mut Engine, array: u32, character: u8) {
    let allocator = object_allocator(e);
    reserve_one_more(e, allocator, array, 1);
    let at = e.mem.u32(array).wrapping_add(e.mem.u32(array + 4));
    e.mem.set_u8(at, character);
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

fn indent_shallower(e: &mut Engine, array: u32) {
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4).wrapping_sub(2);
    e.mem.set_u32(array + 4, size);
    e.mem.set_u8(data.wrapping_add(size).wrapping_sub(1), 0);
}

pub fn intern_name(e: &mut Engine, tracker_address: u32, name: u32) -> u32 {
    if name == 0 {
        0
    } else {
        intern_string(e, tracker_address + tracker::INTERNED_NAMES, name)
    }
}

pub fn intern_string(e: &mut Engine, map: u32, name: u32) -> u32 {
    let mut interned = e
        .call(STRING_MAP_GET_WITH_DEFAULT, &args![map, name, 0u32])
        .u32();
    if interned == 0 {
        interned = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_1410,
            crate::havok::entity_simulation::hk_string_str_dup(e, crate::word_as(name))
        ))
        .u32();
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_74d0, crate::havok::strings_and_transforms::hkstringmap_native_data::hk_cached_hash_map_insert(e,crate::word_as(map),crate::word_as(interned),crate::word_as(interned)));
    }
    interned
}

pub(super) fn lane_sum(lanes: Lanes) -> u32 {
    let low = sse(lanes[1], lanes[0], add);
    sse(lanes[2], low, add)
}

pub(super) fn lanes_op(dest: Lanes, source: Lanes, op: fn(f32, f32) -> f32) -> Lanes {
    [0, 1, 2, 3].map(|lane| sse(dest[lane], source[lane], op))
}

pub(super) fn load_lanes(e: &Engine, addr: u32) -> Lanes {
    [0, 1, 2, 3].map(|lane| e.mem.u32(addr + 4 * lane))
}

fn merge_values(e: &mut Engine, dest: u32, source: u32, dest_first: bool) {
    for slot in 0..8u32 {
        let (d, s) = (e.mem.u32(dest + 4 * slot), e.mem.u32(source + 4 * slot));
        let sum = if slot == 0 && dest_first {
            x87_add(x87_load32(d), x87_m32(s))
        } else {
            x87_add(x87_load32(s), x87_m32(d))
        };
        e.mem.set_u32(dest + 4 * slot, x87_store32(sum));
        let count = e
            .mem
            .u16(dest + COUNTS + 2 * slot)
            .wrapping_add(e.mem.u16(source + COUNTS + 2 * slot));
        e.mem.set_u16(dest + COUNTS + 2 * slot, count);
    }
}

fn multi_map_destroy(e: &mut Engine, multi_map_address: u32) {
    let map = multi_map_address + multi_map::MAP;
    let allocator = router_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1a90,
        crate::havok::operations::hk_map_base_u32_clear_and_deallocate(
            e,
            crate::word_as(map),
            crate::word_as(allocator)
        )
    );
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
    array_free(e, multi_map_address + multi_map::ENTRIES, 8);
}

fn object_allocator(e: &mut Engine) -> u32 {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.u32(router + 0x14)
}

fn object_dict_value_slot(e: &Engine, this: Ptr<HkDataObjectDict>, access: u32) -> u32 {
    let index = e.mem.u32(access + 4);
    let records = e.get(this, HkDataObjectDict::members).addr();
    (index << 4).wrapping_add(records) + 8
}

fn open_text(e: &mut Engine, stream: u32, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0630,
        crate::havok::components::hk_ostream_constructor_ov2(
            e,
            crate::word_as(stream),
            crate::word_as(array)
        )
    );
}

fn pop_timer(e: &mut Engine, stack_a: u32, stack_b: u32) {
    let wanted = e.mem.i32(stack_a + 4).wrapping_sub(1) as u32;
    let size = e.mem.u32(stack_b + 4);
    e.mem.set_u32(stack_b + 4, size.wrapping_sub(1));
    let allocator = heap_allocator(e);
    reserve_at_least(e, allocator, stack_a, wanted, 12);
    e.mem.set_u32(stack_a + 4, wanted);
}

fn push_copy(e: &mut Engine, array: u32, source: u32) {
    let allocator = heap_allocator(e);
    reserve_one_more(e, allocator, array, 12);
    let element = e
        .mem
        .u32(array)
        .wrapping_add(e.mem.u32(array + 4).wrapping_mul(12));
    if element != 0 {
        for slot in 0..3u32 {
            let word = e.mem.u32(source + 4 * slot);
            e.mem.set_u32(element + 4 * slot, word);
        }
    }
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

fn push_word(e: &mut Engine, allocator: u32, array: u32, value: u32) {
    reserve_one_more(e, allocator, array, 4);
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

fn push_words(e: &mut Engine, array: u32, words: [u32; 3]) {
    let allocator = heap_allocator(e);
    reserve_one_more(e, allocator, array, 12);
    let element = e
        .mem
        .u32(array)
        .wrapping_add(e.mem.u32(array + 4).wrapping_mul(12));
    if element != 0 {
        for (slot, word) in (0..3u32).zip(words) {
            e.mem.set_u32(element + 4 * slot, word);
        }
    }
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

fn put_char(e: &mut Engine, stream: u32, character: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_01a0,
        crate::havok::entity_simulation::hk_ostream_shl_ov2(
            e,
            crate::word_as(stream),
            crate::word_as(character)
        )
    );
}

fn put_spaces(e: &mut Engine, stream: u32, count: i32) {
    for _ in 0..count.max(0) {
        put_char(e, stream, 0x20);
    }
}

pub(in crate::havok) fn quiet_f64(value: f64) -> f64 {
    let bits = value.to_bits();
    if value.is_nan() {
        f64::from_bits(bits | 1 << 51)
    } else {
        value
    }
}

fn read_access_make_array(
    e: &mut Engine,
    this: Ptr<HkDataObjectDict>,
    info: u32,
    array_type: u32,
    tuple_size: u32,
) -> u32 {
    let class = e.get(this, HkDataObjectDict::class);
    let world = e.get(class, HkDataClassDict::world).addr();
    let handle = e.mem.u32(info + 4);
    let class_name = e.mem.u32(handle + 8);
    let member_class = e.vcall(world, 0x24, &args![class_name]).u32();
    {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_7de0,
            crate::havok::dictionary_core::hkdataobjectdict_dictionary::hk_data_array_dict_create(
                e,
                array_type,
                member_class,
                tuple_size
            )
        )
    }
}

fn release_member_handles(e: &mut Engine, records: u32, count: i32) {
    let mut handle_slot = records.wrapping_add(4);
    let mut left = count;
    while left != 0 {
        let handle = e.mem.u32(handle_slot);
        if handle != 0 {
            e.call(REMOVE_REFERENCE, &args![handle]);
        }
        e.mem.set_u32(handle_slot, 0);
        handle_slot = handle_slot.wrapping_add(0x18);
        left -= 1;
    }
}

pub fn release_object(e: &mut Engine, object: u32) {
    let count = e.mem.u32(object + 8).wrapping_sub(1);
    e.mem.set_u32(object + 8, count);
    if count == 0 {
        e.vcall(object, 0, &args![1u32]);
    }
}

fn reserve_at_least(e: &mut Engine, allocator: u32, array: u32, wanted: u32, element: u32) {
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if (capacity as i32) < wanted as i32 {
        let doubled = capacity.wrapping_add(capacity);
        let target = if (wanted as i32) < doubled as i32 {
            doubled
        } else {
            wanted
        };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(target),
                crate::word_as(element)
            )
        );
    }
}

fn reserve_one_more(e: &mut Engine, allocator: u32, array: u32, element: u32) {
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(element)
            )
        );
    }
}

fn significant_bits(mut value: u32) -> i32 {
    let mut bits = 0;
    while value != 0 {
        value >>= 1;
        bits += 1;
    }
    bits
}

fn snap_down(value: i32, shift: u32) -> i32 {
    value.wrapping_shr(shift).wrapping_shl(shift)
}

fn snap_up(value: i32, shift: u32) -> i32 {
    value
        .wrapping_shr(shift)
        .wrapping_add(1)
        .wrapping_shl(shift)
}

pub(in crate::havok) fn sse(dest: u32, source: u32, op: fn(f32, f32) -> f32) -> u32 {
    let quiet = 0x0040_0000;
    if f32::from_bits(dest).is_nan() {
        dest | quiet
    } else if f32::from_bits(source).is_nan() {
        source | quiet
    } else {
        op(f32::from_bits(dest), f32::from_bits(source)).to_bits()
    }
}

fn store_lanes(e: &mut Engine, addr: u32, lanes: Lanes) {
    for (lane, value) in (0..4u32).zip(lanes) {
        e.mem.set_u32(addr + 4 * lane, value);
    }
}

pub fn string_map_for_each(e: &mut Engine, map: u32, mut body: impl FnMut(&mut Engine, u32)) {
    let mut iterator = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7410, crate::havok::strings_and_transforms::hkstringmap_dispatch::hk_cached_hash_map_get_iterator(e,crate::word_as(map)); registers map).u32();
    while string_map_is_valid(e, map, iterator) {
        let value = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_7440,
            crate::havok::components::hk_cached_hash_map_get_value(
                e,
                crate::word_as(map),
                crate::word_as(iterator)
            )
        );
        body(e, value);
        iterator = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7480, crate::havok::strings_and_transforms::hkstringmap_dispatch::hk_cached_hash_map_get_next(e,crate::word_as(map),crate::word_as(iterator)); registers map, iterator).u32();
    }
}

pub fn string_map_is_valid(e: &mut Engine, map: u32, iterator: u32) -> bool {
    e.with_stack(4, |e, flag| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_74b0,
            crate::havok::methods::hk_cached_hash_map_is_valid(
                e,
                crate::word_as(map),
                crate::word_as(flag.addr()),
                crate::word_as(iterator)
            )
        );
        e.mem.u8(flag.addr()) != 0
    })
}

fn terminal_embedder(e: &Engine, this: u32) -> u32 {
    let table = e.mem.u32(this + 0x14);
    e.mem.u32(table + 0x1c)
}

fn top_record(e: &Engine, array: u32) -> u32 {
    e.mem
        .u32(array)
        .wrapping_add(e.mem.u32(array + 4).wrapping_mul(12))
        .wrapping_sub(12)
}

fn tracker_report_referenced_object(e: &mut Engine, object: u32, id: u32, line: u32) {
    e.with_stack(0x20c, |e, block| {
        let stream = block.addr();
        let buffer = stream + 0xc;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_1600,
            crate::havok::methods::hk_err_stream_construct(
                e,
                crate::word_as(stream),
                crate::word_as(buffer),
                0x200u32
            )
        );
        let class = e.vcall(object, 8, &args![]).u32();
        let count = i32::from(e.mem.i16(object + 6));
        let name = e.vcall(class, 8, &args![]).u32();
        let stream_now = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_01c0,
            crate::havok::operations::hkostream_query_offset(
                e,
                crate::word_as(stream),
                crate::word_as(TEXT_THE_OBJECT_OF_CLASS)
            )
        )
        .addr();
        let stream_now = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_01c0,
            crate::havok::operations::hkostream_query_offset(
                e,
                crate::word_as(stream_now),
                crate::word_as(name)
            )
        )
        .addr();
        let stream_now = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_01c0,
            crate::havok::operations::hkostream_query_offset(
                e,
                crate::word_as(stream_now),
                crate::word_as(TEXT_ABOUT_TO_BE_REMOVED)
            )
        )
        .addr();
        let stream_now = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_0280,
            crate::havok::display_streams::insert_signed_word(
                e,
                crate::word_as(stream_now),
                crate::word_as(count)
            )
        ))
        .u32();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_01c0,
            crate::havok::operations::hkostream_query_offset(
                e,
                crate::word_as(stream_now),
                crate::word_as(TEXT_FROM_OUTSIDE_THE_WORLD)
            )
        );
        let reporter = e.mem.u32(ERROR_REPORTER);
        e.vcall(
            reporter,
            0xc,
            &args![1u32, id, buffer, TEXT_SOURCE_FILE, line],
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_00e0,
            crate::havok::methods::hk_ostream_destruct(e, crate::word_as(stream))
        );
    });
}

fn with_two_arrays<R>(e: &mut Engine, body: impl FnOnce(&mut Engine, u32, u32) -> R) -> R {
    e.with_stack(0x18, |e, block| {
        let first = block.addr();
        let second = first + 0xc;
        body(e, first, second)
    })
}

fn world_tracker(e: &Engine, this: Ptr<HkDataWorldDict>) -> u32 {
    e.get(this, HkDataWorldDict::tracker).addr()
}

fn wrap_class_attribute_handle(
    e: &mut Engine,
    this: Ptr<HkDataWorldDict>,
    attribute: u32,
    accessor: u32,
    out: u32,
    handle_slot: u32,
) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_71a0,
        crate::havok::operations::hk_class_member_accessor_construct_ov2(
            e,
            crate::word_as(accessor),
            crate::word_as(attribute),
            crate::word_as(TEXT_TYPE_NAME)
        )
    );
    let text = e
        .call(CLASS_MEMBER_ACCESSOR_AS_CSTRING, &args![accessor, 0u32])
        .u32();
    let class_name = e.mem.u32(text);
    let tracker_address = world_tracker(e, this);
    let result = typed_call!(
        crate::havok::FAMILY,
        0x00dc_8d70,
        crate::havok::data_objects::object_tracker_intern_class_name_handle(
            e,
            tracker_address,
            out,
            class_name
        )
    );
    adopt_class_handle(e, result, out, handle_slot)
}

// Typed from 00dc73f0
pub fn hk_data_world_dict_rename_class_member(
    e: &mut Engine,
    this: Ptr<HkDataWorldDict>,
    class_handle: u32,
    old_name: u32,
    new_name: u32,
) {
    let class_address = e.mem.u32(class_handle);
    let tracker_address = world_tracker(e, this);
    let old_interned = intern_name(e, tracker_address, old_name);
    let tracker_address = world_tracker(e, this);
    let new_interned = intern_name(e, tracker_address, new_name);
    with_two_arrays(e, |e, objects, struct_arrays| {
        array_init_empty(e, objects);
        let name = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a680,
            crate::havok::hkdataobject_a::hk_data_class_get_name(e, crate::word_as(class_handle))
        );
        let tracker_address = world_tracker(e, this);
        typed_call!(
            crate::havok::FAMILY,
            0x00dc_92d0,
            crate::havok::data_objects::object_tracker_find_tracked_objects_by_base(
                e,
                tracker_address,
                name,
                1,
                0,
                objects
            )
        );
        let mut i = 0;
        while i < e.mem.i32(objects + 4) {
            let object = e
                .mem
                .u32(e.mem.u32(objects).wrapping_add((i as u32).wrapping_mul(4)));
            let count = e.mem.i32(object + 0x14);
            if count > 0 {
                let records = e.mem.u32(object + 0x10);
                let mut j = 0;
                while j < count {
                    let record = records.wrapping_add((j as u32).wrapping_mul(0x10));
                    if e.mem.u32(record) == old_interned {
                        e.mem.set_u32(record, new_interned);
                        break;
                    }
                    j += 1;
                }
            }
            i += 1;
        }
        array_init_empty(e, struct_arrays);
        let tracker_address = world_tracker(e, this);
        typed_call!(
            crate::havok::FAMILY,
            0x00dc_9180,
            crate::havok::data_objects::object_tracker_get_tracked_struct_arrays(
                e,
                tracker_address,
                class_address,
                1,
                struct_arrays
            )
        );
        let mut i = 0;
        while i < e.mem.i32(struct_arrays + 4) {
            let array = e.mem.u32(
                e.mem
                    .u32(struct_arrays)
                    .wrapping_add((i as u32).wrapping_mul(4)),
            );
            let count = e.mem.i32(array + 0x10);
            if count > 0 {
                let records = e.mem.u32(array + 0xc);
                let mut j = 0;
                while j < count {
                    let record = records.wrapping_add((j as u32).wrapping_mul(8));
                    if e.mem.u32(record) == old_interned {
                        e.mem.set_u32(record, new_interned);
                        break;
                    }
                    j += 1;
                }
            }
            i += 1;
        }
        let class: Ptr<HkDataClassDict> = Ptr::new(class_address);
        let member_count = e.get(class, HkDataClassDict::member_count);
        let mut index = member_count.wrapping_sub(1);
        let mut found = -1;
        if index >= 0 {
            let members = e.get(class, HkDataClassDict::members).addr();
            let mut record = members.wrapping_add((index as u32).wrapping_mul(0x18));
            loop {
                if e.mem.u32(record) == old_interned {
                    found = index;
                    break;
                }
                index -= 1;
                record = record.wrapping_sub(0x18);
                if index < 0 {
                    break;
                }
            }
        }
        let members = e.get(class, HkDataClassDict::members).addr();
        let target = members.wrapping_add((found as u32).wrapping_mul(0x18));
        e.mem.set_u32(target, new_interned);
        array_free(e, struct_arrays, 4);
        array_free(e, objects, 4);
    });
}

// Typed from 00dc7600
pub fn hk_data_world_dict_remove_class_member(
    e: &mut Engine,
    this: Ptr<HkDataWorldDict>,
    class_handle: u32,
    member_name: u32,
) {
    let class_address = e.mem.u32(class_handle);
    let tracker_address = world_tracker(e, this);
    let interned = intern_name(e, tracker_address, member_name);
    with_two_arrays(e, |e, objects, struct_arrays| {
        array_init_empty(e, objects);
        let name = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a680,
            crate::havok::hkdataobject_a::hk_data_class_get_name(e, crate::word_as(class_handle))
        );
        let tracker_address = world_tracker(e, this);
        typed_call!(
            crate::havok::FAMILY,
            0x00dc_92d0,
            crate::havok::data_objects::object_tracker_find_tracked_objects_by_base(
                e,
                tracker_address,
                name,
                1,
                0,
                objects
            )
        );
        let mut i = 0;
        while i < e.mem.i32(objects + 4) {
            let object = e
                .mem
                .u32(e.mem.u32(objects).wrapping_add((i as u32).wrapping_mul(4)));
            typed_call!(
                crate::havok::FAMILY,
                0x00dc_90f0,
                crate::havok::data_objects::hk_data_object_dict_remove_member(
                    e,
                    Ptr::new(object),
                    interned
                )
            );
            i += 1;
        }
        array_init_empty(e, struct_arrays);
        let tracker_address = world_tracker(e, this);
        typed_call!(
            crate::havok::FAMILY,
            0x00dc_9180,
            crate::havok::data_objects::object_tracker_get_tracked_struct_arrays(
                e,
                tracker_address,
                class_address,
                1,
                struct_arrays
            )
        );
        let mut i = 0;
        while i < e.mem.i32(struct_arrays + 4) {
            let array = e.mem.u32(
                e.mem
                    .u32(struct_arrays)
                    .wrapping_add((i as u32).wrapping_mul(4)),
            );
            typed_call!(
                crate::havok::FAMILY,
                0x00dc_8ea0,
                crate::havok::data_objects::struct_array_implementation_remove_member(
                    e, array, interned
                )
            );
            i += 1;
        }
        typed_call!(
            crate::havok::FAMILY,
            0x00dc_9470,
            crate::havok::data_objects::hk_data_class_dict_remove_member(
                e,
                Ptr::new(class_address),
                interned
            )
        );
        array_free(e, struct_arrays, 4);
        array_free(e, objects, 4);
    });
}

// Typed from 00dc7750
pub fn release_reference_tracker(e: &mut Engine, this: Ptr<ObjectTracker>) {
    let tracker_address = this.addr();
    e.with_stack(0x20, |e, block| {
        let objects = block.addr();
        let classes = objects + 0x10;
        array_init_empty(e, objects);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let objects_base = e.mem.u32(router);
        e.mem.set_u32(router, objects_base.wrapping_add(0x800));
        e.mem.set_u32(objects, objects_base);
        e.mem.set_u32(objects + 8, 0x8000_0200);
        e.mem.set_u32(objects + 0xc, objects_base);
        array_init_empty(e, classes);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let classes_base = e.mem.u32(router);
        e.mem.set_u32(router, classes_base.wrapping_add(0x100));
        e.mem.set_u32(classes, classes_base);
        e.mem.set_u32(classes + 0xc, classes_base);
        e.mem.set_u32(classes + 8, 0x8000_0040);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_8fc0,
            crate::havok::hkdataobjectdict_g::multi_map_clear(
                e,
                crate::word_as(tracker_address + tracker::DERIVED_MAP)
            )
        );
        e.mem.set_u32(tracker_address + 0x2c, 0);
        let object_map = tracker_address + tracker::OBJECT_MAP;
        string_map_for_each(e, tracker_address + tracker::CLASS_MAP, |e, class| {
            array_push_word(e, classes, class);
            let mut index = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00dc_8e30,
                crate::havok::hkdataobjectdict_h::fn_00dc8e30(
                    e,
                    crate::word_as(object_map),
                    crate::word_as(class)
                )
            );
            if index != -1 {
                loop {
                    let entries = e.mem.u32(object_map);
                    let entry = entries.wrapping_add((index as u32).wrapping_mul(8));
                    let object = e.mem.u32(entry);
                    array_push_word(e, objects, object);
                    let entries = e.mem.u32(object_map);
                    index = e
                        .mem
                        .i32(entries.wrapping_add((index as u32).wrapping_mul(8)) + 4);
                    if index == -1 {
                        break;
                    }
                }
                typed_call!(
                    crate::havok::FAMILY,
                    0x00dc_9030,
                    crate::havok::data_objects::hk_serialize_multi_map_remove_key(
                        e, object_map, class
                    )
                );
            }
        });
        let mut i = 0;
        while i < e.mem.i32(objects + 4) {
            let object = e
                .mem
                .u32(e.mem.u32(objects).wrapping_add((i as u32).wrapping_mul(4)));
            if e.mem.i16(object + 6) > 0 {
                tracker_report_referenced_object(e, object, 0x760d_3795, 0x6f4);
            }
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00dc_90a0,
                crate::havok::hkdataobjectdict_j::hk_data_object_dict_self_destruct(
                    e,
                    crate::word_as(Ptr::<HkDataObjectDict>::new(object))
                )
            );
            i += 1;
        }
        let mut i = 0;
        while i < e.mem.i32(objects + 4) {
            let object = e
                .mem
                .u32(e.mem.u32(objects).wrapping_add((i as u32).wrapping_mul(4)));
            release_object(e, object);
            i += 1;
        }
        let mut i = 0;
        while i < e.mem.i32(classes + 4) {
            let class = e
                .mem
                .u32(e.mem.u32(classes).wrapping_add((i as u32).wrapping_mul(4)));
            release_object(e, class);
            i += 1;
        }
        string_map_for_each(e, tracker_address + tracker::CLASS_HANDLES, |e, record| {
            e.call(REMOVE_REFERENCE, &args![record]);
        });
        string_map_for_each(e, tracker_address + tracker::INTERNED_NAMES, |e, text| {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_13c0,
                crate::havok::operations::hk_string_str_free(e, crate::word_as(text))
            );
        });
        if classes_base == e.mem.u32(classes) {
            e.mem.set_u32(classes + 4, 0);
        }
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        e.mem.set_u32(router, classes_base);
        array_free(e, classes, 4);
        if objects_base == e.mem.u32(objects) {
            e.mem.set_u32(objects + 4, 0);
        }
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        e.mem.set_u32(router, objects_base);
        array_free(e, objects, 4);
    });
    multi_map_destroy(e, tracker_address + tracker::ARRAY_MAP);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_77d0,
        crate::havok::components::hk_cached_hash_map_dtor(
            e,
            crate::word_as(tracker_address + tracker::CLASS_HANDLES)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_77d0,
        crate::havok::components::hk_cached_hash_map_dtor(
            e,
            crate::word_as(tracker_address + tracker::INTERNED_NAMES)
        )
    );
    multi_map_destroy(e, tracker_address + tracker::OBJECT_MAP);
    multi_map_destroy(e, tracker_address + tracker::DERIVED_MAP);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_77d0,
        crate::havok::components::hk_cached_hash_map_dtor(
            e,
            crate::word_as(tracker_address + tracker::CLASS_MAP)
        )
    );
}

// Typed from 00dc7c40
pub fn hk_data_world_dict_new_object(
    e: &mut Engine,
    this: Ptr<HkDataWorldDict>,
    class_handle: u32,
) -> u32 {
    let allocator = router_allocator(e);
    let object = e.vcall(allocator, 4, &args![0x1cu32]).u32();
    let object_ptr: Ptr<HkDataObjectDict> = Ptr::new(object);
    e.set(object_ptr, HkDataObjectDict::memory_size, 0x1c);
    e.set(object_ptr, HkDataObjectDict::external_count, 0);
    e.set(object_ptr, HkDataObjectDict::reference_count, 0);
    e.mem.set_u32(object, 0x010d_6ee4);
    let class = e.mem.u32(class_handle);
    if class != 0 {
        add_object_reference(e, class);
    }
    e.mem.set_u32(object + 0xc, class);
    e.mem.set_u32(object + 0x10, 0);
    e.mem.set_u32(object + 0x14, 0);
    e.mem.set_u32(object + 0x18, 0x8000_0000);
    add_object_reference(e, object);
    let tracker_address = world_tracker(e, this);
    let key = e.vcall(object, 8, &args![]).u32();
    e.with_stack(4, |e, held| {
        e.mem.set_u32(held.addr(), object);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_9ec0,
            crate::havok::components::hk_serialize_multi_map_char_ptr_insert(
                e,
                crate::word_as(tracker_address + tracker::OBJECT_MAP),
                crate::word_as(key),
                crate::word_as(held.addr())
            )
        );
    });
    if e.mem.u32(tracker_address + 0x2c) == 0 {
        e.mem.set_u32(tracker_address + 0x2c, object);
    }
    object
}

// Typed from 00dc7d20
pub fn hk_data_world_dict_add_class_member(
    e: &mut Engine,
    this: Ptr<HkDataWorldDict>,
    class_handle: u32,
    name: u32,
    member_type: u32,
    class_name: u32,
    extra: u32,
) {
    let class_address = e.mem.u32(class_handle);
    let tracker_address = world_tracker(e, this);
    let interned = intern_name(e, tracker_address, name);
    let existing = e.vcall(class_address, 0x20, &args![name]).i32();
    if existing != -1 {
        typed_call!(
            crate::havok::FAMILY,
            0x00dc_9470,
            crate::havok::data_objects::hk_data_class_dict_remove_member(
                e,
                Ptr::new(class_address),
                interned
            )
        );
    }
    let tracker_address = world_tracker(e, this);
    e.with_stack(4, |e, handle| {
        typed_call!(
            crate::havok::FAMILY,
            0x00dc_8d70,
            crate::havok::data_objects::object_tracker_intern_class_name_handle(
                e,
                tracker_address,
                handle.addr(),
                class_name
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_9f20,
            crate::havok::components::hk_data_class_dict_add_member(
                e,
                crate::word_as(Ptr::<()>::new(class_address)),
                crate::word_as(interned),
                crate::word_as(member_type),
                handle.addr(),
                crate::word_as(extra)
            )
        );
        let held = e.mem.u32(handle.addr());
        if held != 0 {
            e.call(REMOVE_REFERENCE, &args![held]);
        }
    });
}

// Typed from 00dc7fd0
pub fn initialize_reference_tracker(
    e: &mut Engine,
    this: Ptr<ObjectTracker>,
) -> Ptr<ObjectTracker> {
    let address = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7790,
        crate::havok::components::hk_cached_hash_map_hk_cached_hash_map(
            e,
            crate::word_as(address + tracker::CLASS_MAP),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_9e70,
        crate::havok::methods::clear(e, crate::word_as(address + tracker::DERIVED_MAP))
    );
    e.mem.set_u32(address + 0x2c, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_9e70,
        crate::havok::methods::clear(e, crate::word_as(address + tracker::OBJECT_MAP))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7790,
        crate::havok::components::hk_cached_hash_map_hk_cached_hash_map(
            e,
            crate::word_as(address + tracker::INTERNED_NAMES),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7790,
        crate::havok::components::hk_cached_hash_map_hk_cached_hash_map(
            e,
            crate::word_as(address + tracker::CLASS_HANDLES),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_9e70,
        crate::havok::methods::clear(e, crate::word_as(address + tracker::ARRAY_MAP))
    );
    this
}

// Typed from 00dc80c0
pub fn hk_data_world_dict_new_class(
    e: &mut Engine,
    this: Ptr<HkDataWorldDict>,
    description: u32,
) -> u32 {
    let world = this.addr();
    let allocator = router_allocator(e);
    let block = e.vcall(allocator, 4, &args![0x40u32]).u32();
    e.mem.set_u16(block + 4, 0x40);
    let name = e.mem.u32(description);
    let version = e.mem.u32(description + 4);
    let class = {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_abb0,
            crate::havok::data_containers::hk_data_class_dict_construct(
                e,
                crate::word_as(block),
                crate::word_as(world),
                crate::word_as(name),
                crate::word_as(version)
            )
        ))
        .u32()
    };
    let parent_name = e.mem.u32(description + 8);
    if parent_name != 0 {
        let tracker_address = world_tracker(e, this);
        let parent = e
            .call(
                STRING_MAP_GET_WITH_DEFAULT,
                &args![tracker_address + tracker::CLASS_MAP, parent_name, 0u32],
            )
            .u32();
        if parent != 0 {
            add_object_reference(e, parent);
        }
        let old_parent = e.mem.u32(class + 0x18);
        release_object_if_set(e, old_parent);
        e.mem.set_u32(class + 0x18, parent);
    }
    add_object_reference(e, class);
    let tracker_address = world_tracker(e, this);
    typed_call!(
        crate::havok::FAMILY,
        0x00dc_a820,
        crate::havok::data_objects::object_tracker_track_class(e, tracker_address, class)
    );
    let member_count = e.mem.i32(description + 0x10);
    if member_count > 0 {
        e.with_stack(4, |e, handle| {
            let mut index = 0;
            let mut offset = 0u32;
            loop {
                let member = e.mem.u32(description + 0xc).wrapping_add(offset);
                let tracker_address = world_tracker(e, this);
                let member_name = e.mem.u32(member);
                let interned = intern_name(e, tracker_address, member_name);
                let member_type = e.mem.u32(member + 4);
                let extra = e.mem.u32(member + 8);
                let class_name = e.mem.u32(member + 0xc);
                let tracker_address = world_tracker(e, this);
                typed_call!(
                    crate::havok::FAMILY,
                    0x00dc_8d70,
                    crate::havok::data_objects::object_tracker_intern_class_name_handle(
                        e,
                        tracker_address,
                        handle.addr(),
                        class_name
                    )
                );
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00dc_9f20,
                    crate::havok::components::hk_data_class_dict_add_member(
                        e,
                        crate::word_as(Ptr::<()>::new(class)),
                        crate::word_as(interned),
                        crate::word_as(member_type),
                        handle.addr(),
                        crate::word_as(extra)
                    )
                );
                let held = e.mem.u32(handle.addr());
                if held != 0 {
                    e.call(REMOVE_REFERENCE, &args![held]);
                }
                offset = offset.wrapping_add(0x10);
                index += 1;
                e.mem.set_u32(handle.addr(), 0);
                if index >= member_count {
                    break;
                }
            }
        });
    }
    class
}

// Typed from 00dc8210
pub fn hk_data_world_dict_new_array(
    e: &mut Engine,
    _this: Ptr<HkDataWorldDict>,
    object_handle: u32,
    description: u32,
) -> u32 {
    let flags = e.mem.u32(description + 8);
    let (size, tuple_size, flags) = if flags & 0x10 != 0 {
        (0, e.mem.u32(description + 0x10), flags & 0xffff_ffef)
    } else {
        (e.mem.u32(description + 0x10), 0, flags & 0xffff_ffdf)
    };
    let class = e.mem.u32(description + 0xc);
    let array = {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_7de0,
            crate::havok::dictionary_core::hkdataobjectdict_dictionary::hk_data_array_dict_create(
                e, flags, class, tuple_size
            )
        )
    };
    e.vcall(array, 0x10, &args![size]);
    let implementation = e.mem.u32(object_handle);
    let member_index = e.mem.u32(description);
    e.vcall(implementation, 0x54, &args![member_index, array]);
    array
}

// Typed from 00dc8270
pub fn hk_data_world_dict_wrap_class(
    e: &mut Engine,
    this: Ptr<HkDataWorldDict>,
    hk_class: u32,
) -> u32 {
    let world = this.addr();
    let allocator = router_allocator(e);
    let block = e.vcall(allocator, 4, &args![0x40u32]).u32();
    e.mem.set_u16(block + 4, 0x40);
    let version = e
        .call(HK_CLASS_GET_DESCRIBED_VERSION, &args![hk_class])
        .u32();
    let name = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_6d40,
        crate::havok::fields::hk_class_get_name(e, crate::word_as(hk_class))
    );
    let class = {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_abb0,
            crate::havok::data_containers::hk_data_class_dict_construct(
                e,
                crate::word_as(block),
                crate::word_as(world),
                crate::word_as(name),
                crate::word_as(version)
            )
        ))
        .u32()
    };
    let parent_class = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_6d50,
        crate::havok::fields::hk_class_get_parent(e, crate::word_as(hk_class))
    );
    if parent_class != 0 {
        let parent_class = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_6d50,
            crate::havok::fields::hk_class_get_parent(e, crate::word_as(hk_class))
        );
        let parent_name = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_6d40,
            crate::havok::fields::hk_class_get_name(e, crate::word_as(parent_class))
        );
        let tracker_address = world_tracker(e, this);
        let mut parent = 0;
        if parent_name != 0 {
            parent = e
                .call(
                    STRING_MAP_GET_WITH_DEFAULT,
                    &args![tracker_address + tracker::CLASS_MAP, parent_name, 0u32],
                )
                .u32();
        }
        if parent == 0 {
            let parent_class = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d4_6d50,
                crate::havok::fields::hk_class_get_parent(e, crate::word_as(hk_class))
            );
            parent = typed_call!(
                crate::havok::FAMILY,
                0x00dc_8270,
                crate::havok::data_objects::hk_data_world_dict_wrap_class(e, this, parent_class)
            );
        }
        if parent != 0 {
            add_object_reference(e, parent);
        }
        let old_parent = e.mem.u32(class + 0x18);
        release_object_if_set(e, old_parent);
        e.mem.set_u32(class + 0x18, parent);
    }
    add_object_reference(e, class);
    let tracker_address = world_tracker(e, this);
    typed_call!(
        crate::havok::FAMILY,
        0x00dc_a820,
        crate::havok::data_objects::object_tracker_track_class(e, tracker_address, class)
    );
    let count = e
        .call(HK_CLASS_GET_NUM_DECLARED_MEMBERS, &args![hk_class])
        .i32();
    if count <= 0 {
        return class;
    }

    e.with_stack(0x34, |e, locals| {
        let handle_slot = locals.addr();
        let mut index = 0i32;
        loop {
            let member = e
                .call(HK_CLASS_GET_DECLARED_MEMBER, &args![hk_class, index])
                .u32();
            let mut member_type = 0u32;
            e.call(ADD_REFERENCE, &args![DEFAULT_CLASS_HANDLE]);
            let mut handle = DEFAULT_CLASS_HANDLE;
            e.mem.set_u32(handle_slot, handle);
            if e.mem.u16(member + 0x10) & 0x400 != 0x400 {
                let raw_type = u32::from(e.mem.u8(member + 0xc));
                let raw_subtype = u32::from(e.mem.u8(member + 0xd));
                let array_size = e
                    .call(HK_CLASS_MEMBER_GET_CSTYLE_ARRAY_SIZE, &args![member])
                    .u32();
                let member_class = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d8_6920,
                    crate::havok::fields::hk_class_member_get_class(e, crate::word_as(member))
                );
                member_type = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00dc_1c50,
                    crate::havok::object_patches::hk_data_object_util_get_type_from_member_type(
                        e,
                        crate::word_as(raw_type),
                        crate::word_as(raw_subtype),
                        crate::word_as(member_class),
                        crate::word_as(array_size)
                    )
                ))
                .u32();
                let member_class = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d8_6920,
                    crate::havok::fields::hk_class_member_get_class(e, crate::word_as(member))
                );
                if member_class != 0 {
                    let attribute_name = e.mem.u32(DATA_OBJECT_TYPE_NAME);
                    let attribute = e
                        .call(
                            HK_CLASS_MEMBER_GET_ATTRIBUTE,
                            &args![member, attribute_name],
                        )
                        .u32();
                    if attribute != 0 {
                        handle = wrap_class_attribute_handle(
                            e,
                            this,
                            attribute,
                            handle_slot + 0x24,
                            handle_slot + 0x0c,
                            handle_slot,
                        );
                    } else {
                        let attribute_name = e.mem.u32(DATA_OBJECT_TYPE_NAME);
                        let member_class = engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x00d8_6920,
                            crate::havok::fields::hk_class_member_get_class(
                                e,
                                crate::word_as(member)
                            )
                        );
                        let class_attribute = e
                            .call(HK_CLASS_GET_ATTRIBUTE, &args![member_class, attribute_name])
                            .u32();
                        if class_attribute != 0 {
                            handle = wrap_class_attribute_handle(
                                e,
                                this,
                                class_attribute,
                                handle_slot + 0x2c,
                                handle_slot + 0x10,
                                handle_slot,
                            );
                        } else {
                            let member_class = engine_core::typed_call!(
                                crate::havok::FAMILY,
                                0x00d8_6920,
                                crate::havok::fields::hk_class_member_get_class(
                                    e,
                                    crate::word_as(member)
                                )
                            );
                            let class_name = engine_core::typed_call!(
                                crate::havok::FAMILY,
                                0x00d4_6d40,
                                crate::havok::fields::hk_class_get_name(
                                    e,
                                    crate::word_as(member_class)
                                )
                            );
                            let tracker_address = world_tracker(e, this);
                            let out = handle_slot + 0x14;
                            let result = typed_call!(
                                crate::havok::FAMILY,
                                0x00dc_8d70,
                                crate::havok::data_objects::object_tracker_intern_class_name_handle(
                                    e,
                                    tracker_address,
                                    out,
                                    class_name
                                )
                            );
                            handle = adopt_class_handle(e, result, out, handle_slot);
                        }
                    }
                }
            }
            let member_name = e.mem.u32(member);
            let tracker_address = world_tracker(e, this);
            let interned = intern_name(e, tracker_address, member_name);
            let array_size = e
                .call(HK_CLASS_MEMBER_GET_CSTYLE_ARRAY_SIZE, &args![member])
                .u32();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00dc_9f20,
                crate::havok::components::hk_data_class_dict_add_member(
                    e,
                    crate::word_as(Ptr::<()>::new(class)),
                    crate::word_as(interned),
                    crate::word_as(member_type),
                    crate::word_as(handle_slot),
                    crate::word_as(array_size)
                )
            );
            if handle != 0 {
                e.call(REMOVE_REFERENCE, &args![handle]);
            }
            index += 1;
            let count = e
                .call(HK_CLASS_GET_NUM_DECLARED_MEMBERS, &args![hk_class])
                .i32();
            if index >= count {
                break;
            }
        }
    });
    class
}

// Typed from 00dc85a0
pub fn hk_data_world_dict_copy_class_from_world(
    e: &mut Engine,
    this: Ptr<HkDataWorldDict>,
    class_name: u32,
    source_world: u32,
) -> u32 {
    let world = this.addr();
    let existing = e.vcall(world, 0x24, &args![class_name]).u32();
    if existing != 0 {
        return existing;
    }

    e.with_stack(0x40, |e, frame| {
        let base = frame.addr();
        let parent_handle = base;
        let new_class_handle = base + 0x0c;
        let infos = base + 0x14;
        let description = base + 0x20;
        let members = base + 0x2c;
        let source_class = base + 0x3c;
        let source_impl = e.vcall(source_world, 0x24, &args![class_name]).u32();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a650,
            crate::havok::hkdataobject_a::hk_data_class_constructor(
                e,
                crate::word_as(source_class),
                crate::word_as(source_impl)
            )
        );
        e.mem.set_u32(members, 0);
        e.mem.set_u32(members + 4, 0);
        e.mem.set_u32(members + 8, 0x8000_0000);
        let name = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a680,
            crate::havok::hkdataobject_a::hk_data_class_get_name(e, crate::word_as(source_class))
        );
        e.mem.set_u32(description, name);
        let version = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a690,
            crate::havok::hkdataobject_a::hk_data_class_get_version(
                e,
                crate::word_as(source_class)
            )
        );
        e.mem.set_u32(description + 4, version);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a6a0,
            crate::havok::hkdataobject_a::hk_data_class_get_parent(
                e,
                crate::word_as(source_class),
                crate::word_as(parent_handle)
            )
        );
        if !engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a670,
            crate::havok::hkdataobject_a::hk_data_class_is_null(e, crate::word_as(parent_handle))
        ) {
            let parent_name = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_a680,
                crate::havok::hkdataobject_a::hk_data_class_get_name(
                    e,
                    crate::word_as(parent_handle)
                )
            );
            e.mem.set_u32(description + 8, parent_name);
            let own_name = e.mem.u32(description);
            let found = e.vcall(world, 0x24, &args![own_name]).u32();
            if found != 0 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00db_a660,
                    crate::havok::hkdataobject_a::hk_data_class_destructor(
                        e,
                        crate::word_as(parent_handle)
                    )
                );
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00db_a490,
                    crate::havok::components::hkversionpatchmanager_release(
                        e,
                        crate::word_as(description)
                    )
                );
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00db_a660,
                    crate::havok::hkdataobject_a::hk_data_class_destructor(
                        e,
                        crate::word_as(source_class)
                    )
                );
                return found;
            }
        } else {
            e.mem.set_u32(description + 8, 0);
        }
        let new_class = e.vcall(world, 0xc, &args![description]).u32();
        let declared = e
            .call(DATA_CLASS_GET_NUM_DECLARED_MEMBERS, &args![source_class])
            .i32();
        e.mem.set_u32(infos, 0);
        e.mem.set_u32(infos + 4, 0);
        e.mem.set_u32(infos + 8, 0x8000_0000);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let temp_allocator = e.mem.u32(router + 0xc);
        let (data, size, capacity_word) = if declared == 0 {
            (0, 0, 0x8000_0000)
        } else {
            e.mem.set_i32(base + 4, declared.wrapping_mul(20));
            let data = e.vcall(temp_allocator, 0xc, &args![base + 4]).u32();
            let size = e.mem.i32(base + 4) / 20;
            (
                data,
                size,
                if size != 0 { size as u32 } else { 0x8000_0000 },
            )
        };
        e.mem.set_u32(infos, data);
        e.mem.set_i32(infos + 4, size);
        e.mem.set_u32(infos + 8, capacity_word);
        if size > 0 {
            let mut element = data;
            let mut left = size;
            loop {
                if element != 0 {
                    for word in 0..5 {
                        e.mem.set_u32(element + 4 * word, 0);
                    }
                }
                element = element.wrapping_add(0x14);
                left -= 1;
                if left == 0 {
                    break;
                }
            }
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_af10,
            crate::havok::hkdataobject_d::class_get_all_declared_member_info(
                e,
                crate::word_as(source_class),
                crate::word_as(infos)
            )
        );
        let info_count = e.mem.i32(infos + 4);
        array_reserve(e, members, info_count, 0x10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a650,
            crate::havok::hkdataobject_a::hk_data_class_constructor(
                e,
                crate::word_as(new_class_handle),
                crate::word_as(new_class)
            )
        );
        if e.mem.i32(infos + 4) > 0 {
            let mut index = 0i32;
            let mut offset = 0u32;
            loop {
                let info = e.mem.u32(infos).wrapping_add(offset);
                let mut member_class_name = 0;
                if e.mem.u32(info + 0xc) != 0 {
                    let handle_impl = e.mem.u32(info + 0xc);
                    member_class_name = e.vcall(handle_impl, 8, &args![]).u32();
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00dc_85a0,
                        crate::havok::data_objects::hk_data_world_dict_copy_class_from_world(
                            e,
                            this,
                            member_class_name,
                            source_world
                        )
                    );
                }
                let member_name = e.mem.u32(info);
                let member_type = e.mem.u32(info + 8);
                let extra = e.mem.u32(info + 0x10);
                typed_call!(
                    crate::havok::FAMILY,
                    0x00dc_7d20,
                    crate::havok::data_objects::hk_data_world_dict_add_class_member(
                        e,
                        this,
                        new_class_handle,
                        member_name,
                        member_type,
                        member_class_name,
                        extra
                    )
                );
                index += 1;
                offset = offset.wrapping_add(0x14);
                if index >= e.mem.i32(infos + 4) {
                    break;
                }
            }
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a660,
            crate::havok::hkdataobject_a::hk_data_class_destructor(
                e,
                crate::word_as(new_class_handle)
            )
        );
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let temp_allocator = e.mem.u32(router + 0xc);
        let capacity_word = e.mem.u32(infos + 8);
        e.mem.set_u32(infos + 4, 0);
        if capacity_word & 0x8000_0000 == 0 {
            let bytes = (capacity_word & 0x3fff_ffff).wrapping_mul(20);
            let data = e.mem.u32(infos);
            e.vcall(temp_allocator, 0x10, &args![data, bytes]);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a660,
            crate::havok::hkdataobject_a::hk_data_class_destructor(
                e,
                crate::word_as(parent_handle)
            )
        );
        e.mem.set_u32(infos, 0);
        e.mem.set_u32(infos + 8, 0x8000_0000);
        let allocator = router_allocator(e);
        let capacity_word = e.mem.u32(members + 8);
        e.mem.set_u32(members + 4, 0);
        if capacity_word & 0x8000_0000 == 0 {
            let bytes = (capacity_word & 0x3fff_ffff) << 4;
            let data = e.mem.u32(members);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        e.mem.set_u32(members, 0);
        e.mem.set_u32(members + 8, 0x8000_0000);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a660,
            crate::havok::hkdataobject_a::hk_data_class_destructor(e, crate::word_as(source_class))
        );
        new_class
    })
}

// Typed from 00dc88c0
pub fn union_clear_array(e: &mut Engine, array_type: u32, array: u32, count: i32) {
    if array_type & 0x30 != 0 {
        let first = e.mem.u32(array);
        release_object_if_set(e, first);
        return;
    }
    match array_type.wrapping_sub(4) {
        0 | 2 | 3 => {
            let mut index = 0;
            while index < count {
                let slot = array.wrapping_add((index as u32).wrapping_mul(8));
                let pointer = e.mem.u32(slot);
                if pointer != 0 {
                    let allocator = router_allocator(e);
                    let size = array_type.wrapping_sub(3) << 4;
                    e.vcall(allocator, 8, &args![pointer, size]);
                    e.mem.set_u32(slot, 0);
                }
                index += 1;
            }
        }
        4 | 5 => {
            let mut index = 0;
            while index < count {
                let slot = array.wrapping_add((index as u32).wrapping_mul(8));
                let object = e.mem.u32(slot);
                if object != 0 {
                    release_object(e, object);
                    e.mem.set_u32(slot, 0);
                }
                index += 1;
            }
        }
        6 => {
            let mut index = 0;
            while index < count {
                let slot = array.wrapping_add((index as u32).wrapping_mul(8));
                let text = e.mem.u32(slot);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cb_13c0,
                    crate::havok::operations::hk_string_str_free(e, crate::word_as(text))
                );
                e.mem.set_u32(slot, 0);
                index += 1;
            }
        }
        _ => {}
    }
}

// Typed from 00dc8a80
pub fn array_of_tuples_implementation_set_array(
    e: &mut Engine,
    this: Ptr<ArrayOfTuplesImplementation>,
    index: i32,
    source: u32,
) {
    let tuple_size = e.get(this, ArrayOfTuplesImplementation::tuple_size);
    e.mem
        .set_i32(this.addr() + 0x1c, tuple_size.wrapping_mul(index));
    let kind = e.vcall(source, 4, &args![]).u32().wrapping_sub(1);
    if kind > 9 {
        return;
    }
    let view = this.addr() + 0xc;
    let mut element = 0i32;
    while element < e.get(this, ArrayOfTuplesImplementation::tuple_size) {
        match kind {
            0 => {
                let value = e.vcall(source, 0x40, &args![element]).u32();
                e.vcall(view, 0x44, &args![element, value]);
            }
            1 => {
                let value = e.vcall(source, 0x48, &args![element]).u64();
                e.vcall(view, 0x4c, &args![element, value]);
            }
            2 => {
                let value = e.vcall(source, 0x30, &args![element]).f64();
                e.vcall(
                    view,
                    0x34,
                    &args![element, crate::native::to_float(value).to_bits()],
                );
            }
            3..=6 => {
                let value = e.vcall(source, 0x20, &args![element]).u32();
                e.vcall(view, 0x24, &args![element, value]);
            }
            7 | 8 => {
                let value = e.vcall(source, 0x50, &args![element]).u32();
                e.vcall(view, 0x54, &args![element, value]);
            }
            _ => {
                let value = e.vcall(source, 0x28, &args![element]).u32();
                e.vcall(view, 0x2c, &args![element, value]);
            }
        }
        element += 1;
    }
}

// Typed from 00dc8d70
pub fn object_tracker_intern_class_name_handle(
    e: &mut Engine,
    this: u32,
    out: u32,
    name: u32,
) -> u32 {
    e.mem.set_u32(out, 0);
    e.call(ADD_REFERENCE, &args![DEFAULT_CLASS_HANDLE]);
    let held = e.mem.u32(out);
    if held != 0 {
        e.call(REMOVE_REFERENCE, &args![held]);
    }
    e.mem.set_u32(out, DEFAULT_CLASS_HANDLE);
    if name == 0 {
        return out;
    }
    let handles = this + tracker::CLASS_HANDLES;
    let mut record = e
        .call(STRING_MAP_GET_WITH_DEFAULT, &args![handles, name, 0u32])
        .u32();
    if record == 0 {
        let allocator = router_allocator(e);
        record = e.vcall(allocator, 4, &args![0xcu32]).u32();
        e.mem.set_u16(record + 4, 0xc);
        let interned = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), name);
            let result = e
                .call(
                    UID_FROM_CLASS_VERSION_CACHE,
                    &args![this, slot.addr(), name],
                )
                .u32();
            e.mem.u32(result)
        });
        e.mem.set_u16(record + 6, 1);
        e.mem.set_u32(record, 0x010d_6da0);
        e.mem.set_u32(record + 8, interned);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_74d0, crate::havok::strings_and_transforms::hkstringmap_native_data::hk_cached_hash_map_insert(e,crate::word_as(handles),crate::word_as(interned),crate::word_as(record)));
    }
    e.call(ADD_REFERENCE, &args![record]);
    let held = e.mem.u32(out);
    if held != 0 {
        e.call(REMOVE_REFERENCE, &args![held]);
    }
    e.mem.set_u32(out, record);
    out
}

// Typed from 00dc8ea0
pub fn struct_array_implementation_remove_member(e: &mut Engine, this: u32, name: u32) {
    let count = e.mem.i32(this + 0x10);
    if count <= 0 {
        return;
    }
    let records = e.mem.u32(this + 0xc);
    let mut index = 0i32;
    let mut record = records;
    while e.mem.u32(record) != name {
        index += 1;
        record = record.wrapping_add(8);
        if index >= count {
            return;
        }
    }
    let array = e.mem.u32(record + 4);
    release_object(e, array);
    let remaining = e.mem.i32(this + 0x10).wrapping_sub(1);
    e.mem.set_i32(this + 0x10, remaining);
    let bytes = remaining.wrapping_sub(index).wrapping_mul(8);
    let data = e.mem.u32(this + 0xc);
    let mut destination = data.wrapping_add((index as u32).wrapping_mul(8));
    if bytes > 0 {
        let mut words = ((bytes as u32).wrapping_sub(1) >> 2).wrapping_add(1);
        while words != 0 {
            let word = e.mem.u32(destination.wrapping_add(8));
            e.mem.set_u32(destination, word);
            destination = destination.wrapping_add(4);
            words -= 1;
        }
    }
}

// Typed from 00dc9030
pub fn hk_serialize_multi_map_remove_key(e: &mut Engine, this: u32, key: u32) {
    let map = this + multi_map::MAP;
    let found = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_18f0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_find_key(e,crate::word_as(map),crate::word_as(key)); registers map, key).u32();
    let table = e.mem.u32(map);
    let first = e.mem.i32(table.wrapping_add(found.wrapping_mul(8)) + 4);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_19b0,
        crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_remove(
            e,
            crate::word_as(map),
            crate::word_as(found)
        )
    );
    if first == -1 {
        return;
    }
    let entries = e.mem.u32(this);
    let mut last = first;
    while e
        .mem
        .i32(entries.wrapping_add((last as u32).wrapping_mul(8)) + 4)
        != -1
    {
        last = e
            .mem
            .i32(entries.wrapping_add((last as u32).wrapping_mul(8)) + 4);
    }
    let free_head = e.mem.u32(this + multi_map::FREE_HEAD);
    e.mem.set_u32(
        entries.wrapping_add((last as u32).wrapping_mul(8)) + 4,
        free_head,
    );
    e.mem.set_i32(this + multi_map::FREE_HEAD, first);
}

// Typed from 00dc90f0
pub fn hk_data_object_dict_remove_member(e: &mut Engine, this: Ptr<HkDataObjectDict>, name: u32) {
    let count = e.get(this, HkDataObjectDict::member_count);
    if count <= 0 {
        return;
    }
    let records = e.get(this, HkDataObjectDict::members).addr();
    let mut index = 0i32;
    let mut record = records;
    while e.mem.u32(record) != name {
        index += 1;
        record = record.wrapping_add(0x10);
        if index >= count {
            return;
        }
    }
    let class = e.get(this, HkDataObjectDict::class);
    let offset = (index as u32).wrapping_mul(0x10);
    let record_name = e.mem.u32(offset.wrapping_add(records));
    let info = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_8e50,
        crate::havok::hkdataobjectdict_l::hk_data_class_dict_get_member_info_by_name(
            e,
            crate::word_as(class),
            crate::word_as(record_name)
        )
    );
    if info != 0 {
        let member_type = e.mem.u32(info + 0x10);
        typed_call!(
            crate::havok::FAMILY,
            0x00dc_88c0,
            crate::havok::data_objects::union_clear_array(
                e,
                member_type,
                offset.wrapping_add(records) + 8,
                1
            )
        );
    }
    let remaining = e.get(this, HkDataObjectDict::member_count).wrapping_sub(1);
    e.set(this, HkDataObjectDict::member_count, remaining);
    if remaining != index {
        let data = e.get(this, HkDataObjectDict::members).addr();
        let destination = data.wrapping_add(offset);
        let source = (remaining as u32).wrapping_mul(0x10).wrapping_add(data);
        for half in 0..2 {
            let low = e.mem.u32(source + 8 * half);
            let high = e.mem.u32(source + 8 * half + 4);
            e.mem.set_u32(destination + 8 * half, low);
            e.mem.set_u32(destination + 8 * half + 4, high);
        }
    }
}

// Typed from 00dc9180
pub fn object_tracker_get_tracked_struct_arrays(
    e: &mut Engine,
    this: u32,
    class: u32,
    include_derived: u32,
    out: u32,
) {
    let array_map = this + tracker::ARRAY_MAP;
    let mut index = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_8e30,
        crate::havok::hkdataobjectdict_h::fn_00dc8e30(
            e,
            crate::word_as(array_map),
            crate::word_as(class)
        )
    );
    while index != -1 {
        let entries = e.mem.u32(array_map);
        let entry = entries.wrapping_add((index as u32).wrapping_mul(8));
        let array = e.mem.u32(entry);
        array_push_word(e, out, array);
        let entries = e.mem.u32(array_map);
        index = e
            .mem
            .i32(entries.wrapping_add((index as u32).wrapping_mul(8)) + 4);
    }
    if include_derived != 0 {
        let derived_map = this + tracker::DERIVED_MAP;
        let mut index = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_8e30,
            crate::havok::hkdataobjectdict_h::fn_00dc8e30(
                e,
                crate::word_as(derived_map),
                crate::word_as(class)
            )
        );
        while index != -1 {
            let entries = e.mem.u32(derived_map);
            let derived = e
                .mem
                .u32(entries.wrapping_add((index as u32).wrapping_mul(8)));
            typed_call!(
                crate::havok::FAMILY,
                0x00dc_9180,
                crate::havok::data_objects::object_tracker_get_tracked_struct_arrays(
                    e,
                    this,
                    derived,
                    include_derived,
                    out
                )
            );
            let entries = e.mem.u32(derived_map);
            index = e
                .mem
                .i32(entries.wrapping_add((index as u32).wrapping_mul(8)) + 4);
        }
    }
}

// Typed from 00dc92d0
pub fn object_tracker_find_tracked_objects_by_base(
    e: &mut Engine,
    this: u32,
    class_name: u32,
    include_derived: u32,
    include_arrays: u32,
    out: u32,
) {
    if class_name == 0 {
        return;
    }
    let class = e
        .call(
            STRING_MAP_GET_WITH_DEFAULT,
            &args![this + tracker::CLASS_MAP, class_name, 0u32],
        )
        .u32();
    if class == 0 {
        return;
    }
    let object_map = this + tracker::OBJECT_MAP;
    let mut index = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_8e30,
        crate::havok::hkdataobjectdict_h::fn_00dc8e30(
            e,
            crate::word_as(object_map),
            crate::word_as(class)
        )
    );
    while index != -1 {
        let entries = e.mem.u32(object_map);
        let object = e
            .mem
            .u32(entries.wrapping_add((index as u32).wrapping_mul(8)));
        array_push_word(e, out, object);
        let entries = e.mem.u32(object_map);
        index = e
            .mem
            .i32(entries.wrapping_add((index as u32).wrapping_mul(8)) + 4);
    }
    if include_arrays != 0 {
        let array_map = this + tracker::ARRAY_MAP;
        let mut index = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_8e30,
            crate::havok::hkdataobjectdict_h::fn_00dc8e30(
                e,
                crate::word_as(array_map),
                crate::word_as(class)
            )
        );
        while index != -1 {
            let entries = e.mem.u32(array_map);
            let array = e
                .mem
                .u32(entries.wrapping_add((index as u32).wrapping_mul(8)));
            let mut element = 0i32;
            let mut size = e.vcall(array, 0x14, &args![]).i32();
            while element < size {
                let object = e.vcall(array, 0x50, &args![element]).u32();
                array_push_word(e, out, object);
                element += 1;
                size = e.vcall(array, 0x14, &args![]).i32();
            }
            let entries = e.mem.u32(array_map);
            index = e
                .mem
                .i32(entries.wrapping_add((index as u32).wrapping_mul(8)) + 4);
        }
    }
    if include_derived != 0 {
        let derived_map = this + tracker::DERIVED_MAP;
        let mut index = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_8e30,
            crate::havok::hkdataobjectdict_h::fn_00dc8e30(
                e,
                crate::word_as(derived_map),
                crate::word_as(class)
            )
        );
        while index != -1 {
            let entries = e.mem.u32(derived_map);
            let derived = e
                .mem
                .u32(entries.wrapping_add((index as u32).wrapping_mul(8)));
            let derived_name = e.vcall(derived, 8, &args![]).u32();
            typed_call!(
                crate::havok::FAMILY,
                0x00dc_92d0,
                crate::havok::data_objects::object_tracker_find_tracked_objects_by_base(
                    e,
                    this,
                    derived_name,
                    include_derived,
                    include_arrays,
                    out
                )
            );
            let entries = e.mem.u32(derived_map);
            index = e
                .mem
                .i32(entries.wrapping_add((index as u32).wrapping_mul(8)) + 4);
        }
    }
}

// Typed from 00dc9470
pub fn hk_data_class_dict_remove_member(
    e: &mut Engine,
    this: Ptr<HkDataClassDict>,
    name: u32,
) -> bool {
    let members = e.get(this, HkDataClassDict::members).addr();
    let mut index = e.get(this, HkDataClassDict::member_count).wrapping_sub(1);
    let mut found = -1;
    if index >= 0 {
        let mut record = members.wrapping_add((index as u32).wrapping_mul(0x18));
        loop {
            if e.mem.u32(record) == name {
                found = index;
                break;
            }
            index -= 1;
            record = record.wrapping_sub(0x18);
            if index < 0 {
                break;
            }
        }
    }
    let members = e.get(this, HkDataClassDict::members).addr();
    let offset = (found as u32).wrapping_mul(0x18);
    let record = members.wrapping_add(offset);
    let handle = e.mem.u32(record + 4);
    if handle != 0 {
        e.call(REMOVE_REFERENCE, &args![handle]);
    }
    e.mem.set_u32(record + 4, 0);
    let remaining = e.get(this, HkDataClassDict::member_count).wrapping_sub(1);
    e.set(this, HkDataClassDict::member_count, remaining);
    let bytes = remaining.wrapping_sub(found).wrapping_mul(0x18);
    let data = e.get(this, HkDataClassDict::members).addr();
    let mut destination = data.wrapping_add(offset);
    if bytes > 0 {
        let mut chunks = ((bytes as u32).wrapping_sub(1) >> 3).wrapping_add(1);
        while chunks != 0 {
            let low = e.mem.u32(destination.wrapping_add(0x18));
            let high = e.mem.u32(destination.wrapping_add(0x1c));
            e.mem.set_u32(destination, low);
            e.mem.set_u32(destination + 4, high);
            destination = destination.wrapping_add(8);
            chunks -= 1;
        }
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_8e50,
        crate::havok::hkdataobjectdict_l::hk_data_class_dict_get_member_info_by_name(
            e,
            crate::word_as(this),
            crate::word_as(name)
        )
    ) != 0
}

// Typed from 00dc9710
pub fn hk_data_object_dict_write_access(
    e: &mut Engine,
    this: Ptr<HkDataObjectDict>,
    out: u32,
    name: u32,
    _unused_3: u32,
) -> u32 {
    let class = e.get(this, HkDataObjectDict::class);
    let info = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_8e50,
        crate::havok::hkdataobjectdict_l::hk_data_class_dict_get_member_info_by_name(
            e,
            crate::word_as(class),
            crate::word_as(name)
        )
    );
    if info == 0 {
        e.mem.set_u32(out, 0);
        e.mem.set_i32(out + 4, -1);
        return out;
    }
    let count = e.get(this, HkDataObjectDict::member_count);
    let mut index = 0i32;
    if count > 0 {
        let records = e.get(this, HkDataObjectDict::members).addr();
        let mut record = records;
        while index < count {
            if e.mem.u32(record) == name {
                let member_type = e.mem.u32(info + 0x10);
                let value = ((index as u32) << 4).wrapping_add(records) + 8;
                typed_call!(
                    crate::havok::FAMILY,
                    0x00dc_88c0,
                    crate::havok::data_objects::union_clear_array(e, member_type, value, 1)
                );
                e.mem.set_i32(out + 4, index);
                e.mem.set_u32(out, info);
                return out;
            }
            index += 1;
            record = record.wrapping_add(0x10);
        }
    }
    let array = this.addr() + 0x10;
    array_grow_if_full(e, array, 0x10);
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    let slot = (size << 4).wrapping_add(data);
    if slot != 0 {
        e.mem.set_u32(slot, 0);
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    let slot = (size << 4).wrapping_add(data);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    e.mem.set_u32(slot, name);
    e.mem.set_u32(slot + 8, 0);
    e.mem.set_u32(slot + 0xc, 0);
    e.mem.set_i32(out + 4, count);
    e.mem.set_u32(out, info);
    out
}

// Typed from 00dc9880
pub fn hk_data_object_dict_assign_ov3(
    e: &mut Engine,
    this: Ptr<HkDataObjectDict>,
    name: u32,
    text: u32,
) {
    e.with_stack(8, |e, access| {
        typed_call!(
            crate::havok::FAMILY,
            0x00dc_9710,
            crate::havok::data_objects::hk_data_object_dict_write_access(
                e,
                this,
                access.addr(),
                name,
                10
            )
        );
        let copy = if text == 0 {
            0
        } else {
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_1410,
                crate::havok::entity_simulation::hk_string_str_dup(e, crate::word_as(text))
            ))
            .u32()
        };
        let slot = object_dict_value_slot(e, this, access.addr());
        e.mem.set_u32(slot, copy);
    });
}

// Typed from 00dc9950
pub fn hk_data_object_dict_assign_ov6(
    e: &mut Engine,
    this: Ptr<HkDataObjectDict>,
    name: u32,
    values: u32,
    count: i32,
) {
    let member_type = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_73e0,
        crate::havok::hkdataobjectdict_b::fn_00dc73e0(e, count as u32)
    );
    e.with_stack(8, |e, access| {
        typed_call!(
            crate::havok::FAMILY,
            0x00dc_9710,
            crate::havok::data_objects::hk_data_object_dict_write_access(
                e,
                this,
                access.addr(),
                name,
                member_type
            )
        );
        let allocator = router_allocator(e);
        let bytes = (count as u32).wrapping_mul(4);
        let copy = e.vcall(allocator, 4, &args![bytes]).u32();
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00cb_1260,
            crate::dispatch::forward::hk_string_mem_cpy(
                e,
                crate::word_as(copy),
                crate::word_as(values),
                crate::word_as(bytes)
            )
        );
        let slot = object_dict_value_slot(e, this, access.addr());
        e.mem.set_u32(slot, copy);
    });
}

// Typed from 00dc99c0
pub fn hk_data_object_dict_assign_ov7(
    e: &mut Engine,
    this: Ptr<HkDataObjectDict>,
    name: u32,
    value: u64,
) {
    e.with_stack(8, |e, access| {
        typed_call!(
            crate::havok::FAMILY,
            0x00dc_9710,
            crate::havok::data_objects::hk_data_object_dict_write_access(
                e,
                this,
                access.addr(),
                name,
                0
            )
        );
        let info = e.mem.u32(access.addr());
        let member_type = e.mem.i32(info + 0x10);
        let slot = object_dict_value_slot(e, this, access.addr());
        if member_type > 0 {
            if member_type <= 2 {
                e.mem.set_u64(slot, value);
            } else if member_type == 3 {
                e.mem.set_u32(slot, (value as i64 as f32).to_bits());
            }
        }
    });
}

// Typed from 00dc9c20
pub fn struct_array_implementation_add_member_impl(
    e: &mut Engine,
    this: u32,
    description: u32,
) -> i32 {
    if e.mem.u32(description + 0x10) == 0 {
        return -1;
    }
    let array = this + 0xc;
    array_grow_if_full(e, array, 8);
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    let slot = data.wrapping_add(size.wrapping_mul(8));
    if slot != 0 {
        e.mem.set_u32(slot, 0);
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    let record = data.wrapping_add(size.wrapping_mul(8));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    let name = e.mem.u32(description);
    e.mem.set_u32(record, name);
    let class = e.mem.u32(this + 0x18);
    let class_name = e.mem.u32(e.mem.u32(description + 4) + 8);
    let owner = e.vcall(class, 4, &args![]).u32();
    let tracker_address = e.mem.u32(owner + 8);
    let class_impl = if class_name == 0 {
        0
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_7800,
            crate::havok::data_containers::hk_cached_hash_map_get_with_default(
                e,
                crate::word_as(tracker_address),
                crate::word_as(class_name),
                crate::word_as(0u32)
            )
        ))
        .u32()
    };
    let member_type = e.mem.u32(description + 0x10);
    let extra = e.mem.u32(description + 0x14);
    let new_array = {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_7de0,
            crate::havok::dictionary_core::hkdataobjectdict_dictionary::hk_data_array_dict_create(
                e,
                member_type,
                class_impl,
                extra
            )
        )
    };
    e.mem.set_u32(record + 4, new_array);
    add_object_reference(e, new_array);
    e.mem.i32(this + 0x10).wrapping_sub(1)
}

// Typed from 00dca820
pub fn object_tracker_track_class(e: &mut Engine, this: u32, class: u32) {
    let parent = e.vcall(class, 0x10, &args![]).u32();
    let name = e.vcall(class, 8, &args![]).u32();
    let iterator = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7580, crate::havok::strings_and_transforms::hkstringmap_native_data::find_existing_string(e,crate::word_as(this),crate::word_as(name)); registers this, name).u32();
    if !string_map_is_valid(e, this, iterator) {
        let name = e.vcall(class, 8, &args![]).u32();
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_74d0, crate::havok::strings_and_transforms::hkstringmap_native_data::hk_cached_hash_map_insert(e,crate::word_as(this),crate::word_as(name),crate::word_as(class)));
        if parent != 0 {
            e.with_stack(4, |e, held| {
                e.mem.set_u32(held.addr(), class);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00dc_9ec0,
                    crate::havok::components::hk_serialize_multi_map_char_ptr_insert(
                        e,
                        crate::word_as(this + tracker::DERIVED_MAP),
                        crate::word_as(parent),
                        crate::word_as(held.addr())
                    )
                );
            });
        }
    }
}

// Typed from 00dcac20
pub fn hk_data_class_dict_get_declared_member_info(
    e: &mut Engine,
    this: Ptr<HkDataClassDict>,
    index: i32,
    out: u32,
) {
    let members = e.get(this, HkDataClassDict::members).addr();
    let record = members.wrapping_add((index as u32).wrapping_mul(0x18));
    let name = e.mem.u32(record);
    e.mem.set_u32(out, name);
    e.mem.set_u32(out + 4, this.addr());
    let handle = e.mem.u32(record + 4);
    let class_name = e.mem.u32(handle + 8);
    let world = e.get(this, HkDataClassDict::world);
    let tracker_address = world_tracker(e, world);
    if class_name != 0 {
        let class = e
            .call(
                STRING_MAP_GET_WITH_DEFAULT,
                &args![tracker_address, class_name, 0u32],
            )
            .u32();
        e.mem.set_u32(out + 0xc, class);
    } else {
        e.mem.set_u32(out + 0xc, 0);
    }
    let member_type = e.mem.u32(record + 0x10);
    e.mem.set_u32(out + 8, member_type);
    let extra = e.mem.u32(record + 0x14);
    e.mem.set_u32(out + 0x10, extra);
}

// Typed from 00dcac80
pub fn hk_data_class_dict_is_super_class(
    e: &mut Engine,
    this: Ptr<HkDataClassDict>,
    out: u32,
    other: u32,
) -> u32 {
    let mut candidate = other;
    while candidate != 0 {
        let name = e.vcall(candidate, 8, &args![]).u32();
        let world = e.get(this, HkDataClassDict::world);
        let tracker_address = world_tracker(e, world);
        let interned = intern_name(e, tracker_address, name);
        let own_handle = e.mem.u32(this.addr() + 0x10);
        if interned == e.mem.u32(own_handle + 8) {
            e.mem.set_u8(out, 1);
            return out;
        }
        candidate = e.vcall(candidate, 0x10, &args![]).u32();
    }
    e.mem.set_u8(out, 0);
    out
}

// Typed from 00dcada0
pub fn hk_data_class_dict_get_member_index_by_name(
    e: &mut Engine,
    this: Ptr<HkDataClassDict>,
    name: u32,
) -> i32 {
    let world = e.get(this, HkDataClassDict::world);
    let tracker_address = world_tracker(e, world);
    let interned = intern_name(e, tracker_address, name);
    let mut class = this;
    loop {
        let count = e.get(class, HkDataClassDict::member_count);
        let mut index = 0i32;
        if count > 0 {
            let mut record = e.get(class, HkDataClassDict::members).addr();
            while index < count {
                if e.mem.u32(record) == interned {
                    let declared = e.vcall(class.addr(), 0x18, &args![]).i32();
                    let total = e.vcall(class.addr(), 0x24, &args![]).i32();
                    return index.wrapping_sub(declared).wrapping_add(total);
                }
                index += 1;
                record = record.wrapping_add(0x18);
            }
        }
        class = e.get(class, HkDataClassDict::parent);
        if class.is_null() {
            return -1;
        }
    }
}

// Typed from 00dcae30
pub fn hk_data_class_dict_get_member_info(
    e: &mut Engine,
    this: Ptr<HkDataClassDict>,
    index: i32,
    out: u32,
) {
    let total = e.vcall(this.addr(), 0x24, &args![]).i32();
    let mut owner = this;
    let mut remaining = index
        .wrapping_sub(total)
        .wrapping_add(e.get(owner, HkDataClassDict::member_count));
    while remaining < 0 {
        owner = e.get(owner, HkDataClassDict::parent);
        if owner.is_null() {
            return;
        }
        remaining = remaining.wrapping_add(e.get(owner, HkDataClassDict::member_count));
    }
    let members = e.get(owner, HkDataClassDict::members).addr();
    let record = members.wrapping_add((remaining as u32).wrapping_mul(0x18));
    let name = e.mem.u32(record);
    e.mem.set_u32(out, name);
    e.mem.set_u32(out + 4, this.addr());
    let member_type = e.mem.u32(record + 0x10);
    e.mem.set_u32(out + 8, member_type);
    let handle = e.mem.u32(record + 4);
    let class_name = e.mem.u32(handle + 8);
    let world = e.get(this, HkDataClassDict::world);
    let tracker_address = world_tracker(e, world);
    if class_name != 0 {
        let class = e
            .call(
                STRING_MAP_GET_WITH_DEFAULT,
                &args![tracker_address, class_name, 0u32],
            )
            .u32();
        e.mem.set_u32(out + 0xc, class);
    } else {
        e.mem.set_u32(out + 0xc, 0);
    }
    let extra = e.mem.u32(record + 0x14);
    e.mem.set_u32(out + 0x10, extra);
}

// Typed from 00dcaeb0
pub fn struct_array_implementation_construct(e: &mut Engine, this: u32, class: u32) -> u32 {
    e.mem.set_u16(this + 6, 0);
    e.mem.set_u32(this + 8, 0);
    e.mem.set_u32(this, 0x010d_73fc);
    e.mem.set_u32(this + 0xc, 0);
    e.mem.set_u32(this + 0x10, 0);
    e.mem.set_u32(this + 0x14, 0x8000_0000);
    if class != 0 {
        add_object_reference(e, class);
    }
    e.mem.set_u32(this + 0x18, class);
    e.mem.set_u32(this + 0x1c, 0);
    let class_now = e.mem.u32(this + 0x18);
    let total = e.vcall(class_now, 0x24, &args![]).i32();
    let mut index = 0i32;
    if total > 0 {
        loop {
            let class_now = e.mem.u32(this + 0x18);
            let record = class_member_record(e, class_now, index);
            typed_call!(
                crate::havok::FAMILY,
                0x00dc_9c20,
                crate::havok::data_objects::struct_array_implementation_add_member_impl(
                    e, this, record
                )
            );
            index += 1;
            let class_now = e.mem.u32(this + 0x18);
            let total = e.vcall(class_now, 0x24, &args![]).i32();
            if index >= total {
                break;
            }
        }
    }
    let class_now = e.mem.u32(this + 0x18);
    let owner = e.vcall(class_now, 4, &args![]).u32();
    let tracker_address = e.mem.u32(owner + 8);
    let key = e.vcall(this, 0x18, &args![]).u32();
    e.with_stack(4, |e, held| {
        e.mem.set_u32(held.addr(), this);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_9ec0,
            crate::havok::components::hk_serialize_multi_map_char_ptr_insert(
                e,
                crate::word_as(tracker_address + tracker::ARRAY_MAP),
                crate::word_as(key),
                crate::word_as(held.addr())
            )
        );
    });
    this
}

// Typed from 00dcb120
pub fn struct_array_object_has_member(e: &mut Engine, this: u32, name: u32) -> bool {
    e.with_stack(4, |e, interned_slot| {
        e.vcall(this, 0x60, &args![interned_slot.addr(), name]);
        let interned = e.mem.u32(interned_slot.addr());
        let array = e.mem.u32(this + 0xc);
        let count = e.mem.i32(array + 0x10);
        let mut index = 0;
        if count > 0 {
            let mut record = e.mem.u32(array + 0xc);
            while index < count {
                if interned == e.mem.u32(record) {
                    return true;
                }
                index += 1;
                record = record.wrapping_add(8);
            }
        }
        false
    })
}

// Typed from 00dcb4b0
pub fn hk_serialize_multi_map_remove_by_index(
    e: &mut Engine,
    this: u32,
    key: u32,
    index: i32,
) -> i32 {
    let entries = e.mem.u32(this);
    let slot = entries.wrapping_add((index as u32).wrapping_mul(8));
    let next = e.mem.i32(slot + 4);
    if next != -1 {
        let successor = entries.wrapping_add((next as u32).wrapping_mul(8));
        let value = e.mem.u32(successor);
        e.mem.set_u32(slot, value);
        let link = e.mem.u32(successor + 4);
        e.mem.set_u32(slot + 4, link);
        let free_head = e.mem.u32(this + multi_map::FREE_HEAD);
        let entries = e.mem.u32(this);
        e.mem.set_u32(
            entries.wrapping_add((next as u32).wrapping_mul(8)) + 4,
            free_head,
        );
        e.mem.set_i32(this + multi_map::FREE_HEAD, next);
        return index;
    }
    let map = this + multi_map::MAP;
    let found = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_18f0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_find_key(e,crate::word_as(map),crate::word_as(key)); registers map, key).u32();
    let table = e.mem.u32(map);
    let head_slot = table.wrapping_add(found.wrapping_mul(8)) + 4;
    let head = e.mem.i32(head_slot);
    let freed = if head == index {
        e.mem.set_i32(head_slot, -1);
        index
    } else {
        let entries = e.mem.u32(this);
        let head_link = entries.wrapping_add((head as u32).wrapping_mul(8)) + 4;
        let following = e.mem.i32(head_link);
        if following == index {
            e.mem.set_i32(head_link, -1);
            index
        } else {
            e.mem.set_i32(head_slot, following);
            let entries = e.mem.u32(this);
            let head_value = e
                .mem
                .u32(entries.wrapping_add((head as u32).wrapping_mul(8)));
            e.mem.set_u32(
                entries.wrapping_add((index as u32).wrapping_mul(8)),
                head_value,
            );
            head
        }
    };
    let free_head = e.mem.u32(this + multi_map::FREE_HEAD);
    let entries = e.mem.u32(this);
    e.mem.set_u32(
        entries.wrapping_add((freed as u32).wrapping_mul(8)) + 4,
        free_head,
    );
    e.mem.set_i32(this + multi_map::FREE_HEAD, freed);
    next
}

// Typed from 00dcb550
pub fn struct_array_implementation_add_member(e: &mut Engine, this: u32, name: u32) -> i32 {
    let class = e.mem.u32(this + 0x18);
    let member_index = e.vcall(class, 0x2c, &args![name]).i32();
    let class = e.mem.u32(this + 0x18);
    let record = class_member_record(e, class, member_index);
    let added = typed_call!(
        crate::havok::FAMILY,
        0x00dc_9c20,
        crate::havok::data_objects::struct_array_implementation_add_member_impl(e, this, record)
    );
    if added != -1 {
        let records = e.mem.u32(this + 0xc);
        let new_array = e
            .mem
            .u32(records.wrapping_add((added as u32).wrapping_mul(8)) + 4);
        let size = e.vcall(this, 0x14, &args![]).u32();
        e.vcall(new_array, 0x10, &args![size]);
    }
    added
}

// Typed from 00dcb5d0
pub fn struct_array_implementation_find_or_add(e: &mut Engine, this: u32, name: u32) -> i32 {
    let class = e.mem.u32(this + 0x18);
    let world = e.mem.u32(class + 0xc);
    let tracker_address = e.mem.u32(world + 8);
    let interned = intern_name(e, tracker_address, name);
    let count = e.mem.i32(this + 0x10);
    let mut index = 0;
    if count > 0 {
        let mut record = e.mem.u32(this + 0xc);
        while index < count {
            if e.mem.u32(record) == interned {
                return index;
            }
            index += 1;
            record = record.wrapping_add(8);
        }
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00dc_b550,
        crate::havok::data_objects::struct_array_implementation_add_member(e, this, interned)
    )
}

// Typed from 00dcb890
pub fn destroy_struct_array(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x010d_73fc);
    let mut index = 0i32;
    while index < e.mem.i32(this + 0x10) {
        let records = e.mem.u32(this + 0xc);
        let array = e
            .mem
            .u32(records.wrapping_add((index as u32).wrapping_mul(8)) + 4);
        release_object(e, array);
        index += 1;
    }
    let class = e.mem.u32(this + 0x18);
    let owner = e.vcall(class, 4, &args![]).u32();
    let tracker_address = e.mem.u32(owner + 8);
    let key = e.vcall(this, 0x18, &args![]).u32();
    let array_map = tracker_address + tracker::ARRAY_MAP;
    let mut entry = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_8e30,
        crate::havok::hkdataobjectdict_h::fn_00dc8e30(
            e,
            crate::word_as(array_map),
            crate::word_as(key)
        )
    );
    while entry != -1 {
        let entries = e.mem.u32(array_map);
        if e.mem
            .u32(entries.wrapping_add((entry as u32).wrapping_mul(8)))
            == this
        {
            typed_call!(
                crate::havok::FAMILY,
                0x00dc_b4b0,
                crate::havok::data_objects::hk_serialize_multi_map_remove_by_index(
                    e, array_map, key, entry
                )
            );
            break;
        }
        entry = e
            .mem
            .i32(entries.wrapping_add((entry as u32).wrapping_mul(8)) + 4);
    }
    let class = e.mem.u32(this + 0x18);
    release_object_if_set(e, class);
    e.mem.set_u32(this + 0x18, 0);
    array_free(e, this + 0xc, 8);
    e.mem.set_u32(this, 0x010d_62f4);
}

// Typed from 00dcb990
pub fn release_class_handles(e: &mut Engine, this: u32) {
    let member_count = e.mem.i32(this + 0x2c);
    let members = e.mem.u32(this + 0x28);
    if member_count > 0 {
        release_member_handles(e, members, member_count);
    }
    e.mem.set_u32(this + 0x2c, 0);
    let mut index = 0i32;
    while index < e.mem.i32(this + 0x20) {
        let block = e.mem.u32(
            e.mem
                .u32(this + 0x1c)
                .wrapping_add((index as u32).wrapping_mul(4)),
        );
        if block != 0 {
            let allocator = router_allocator(e);
            let capacity = e.mem.u32(block + 0xc);
            e.mem.set_u32(block + 8, 0);
            if capacity & 0x8000_0000 == 0 {
                let bytes = (capacity & 0x3fff_ffff).wrapping_mul(8);
                let data = e.mem.u32(block + 4);
                e.vcall(allocator, 0x10, &args![data, bytes]);
            }
            e.mem.set_u32(block + 4, 0);
            e.mem.set_u32(block + 0xc, 0x8000_0000);
            let allocator = router_allocator(e);
            e.vcall(allocator, 8, &args![block, 0x10u32]);
        }
        index += 1;
    }
    e.mem.set_u32(this + 0x20, 0);
    e.call(ADD_REFERENCE, &args![DEFAULT_CLASS_HANDLE]);
    let old_handle = e.mem.u32(this + 0x10);
    if old_handle != 0 {
        e.call(REMOVE_REFERENCE, &args![old_handle]);
    }
    e.mem.set_u32(this + 0x10, DEFAULT_CLASS_HANDLE);
}

// Typed from 00dcba40
pub fn hk_data_object_dict_read_access(
    e: &mut Engine,
    this: Ptr<HkDataObjectDict>,
    out: u32,
    name: u32,
    _unused_3: u32,
) -> u32 {
    let class = e.get(this, HkDataObjectDict::class);
    let info = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_8e50,
        crate::havok::hkdataobjectdict_l::hk_data_class_dict_get_member_info_by_name(
            e,
            crate::word_as(class),
            crate::word_as(name)
        )
    );
    if info == 0 {
        e.mem.set_u32(out, 0);
        e.mem.set_i32(out + 4, -1);
        return out;
    }
    let count = e.get(this, HkDataObjectDict::member_count);
    let mut found = -1i32;
    let mut index = 0i32;
    if count > 0 {
        let mut record = e.get(this, HkDataObjectDict::members).addr();
        while index < count {
            if e.mem.u32(record) == name {
                found = index;
            }
            index += 1;
            record = record.wrapping_add(0x10);
        }
        if found != -1 {
            e.mem.set_u32(out, info);
            e.mem.set_i32(out + 4, found);
            return out;
        }
    }
    let array = this.addr() + 0x10;
    array_grow_if_full(e, array, 0x10);
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    let slot = (size << 4).wrapping_add(data);
    if slot != 0 {
        e.mem.set_u32(slot, 0);
    }
    let size = e.mem.u32(array + 4);
    let record = (size << 4).wrapping_add(e.mem.u32(array));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    e.mem.set_u32(record, name);
    let member_type = e.mem.u32(info + 0x10);
    if member_type & 0x10 != 0 {
        let array_object = read_access_make_array(e, this, info, member_type & 0xffff_ffef, 0);
        e.mem.set_u32(record + 8, array_object);
        add_object_reference(e, array_object);
    } else if member_type & 0x20 != 0 {
        let array_object = read_access_make_array(e, this, info, member_type & 0xffff_ffdf, 0);
        e.mem.set_u32(record + 8, array_object);
        let extra = e.mem.u32(info + 0x14);
        e.vcall(array_object, 0x10, &args![extra]);
        add_object_reference(e, array_object);
    } else if member_type == 8 {
        e.mem.set_u32(record + 8, 0);
    } else {
        e.mem.set_u32(record + 8, 0);
        e.mem.set_u32(record + 0xc, 0);
    }
    e.mem.set_u32(out, info);
    e.mem.set_i32(out + 4, count);
    out
}

// Typed from 00dcbd40
pub fn hk_data_object_dict_assign_ov8(
    e: &mut Engine,
    this: Ptr<HkDataObjectDict>,
    name: u32,
    source: u32,
) {
    let source_object: Ptr<HkDataObjectDict> = Ptr::new(e.mem.u32(source));
    let source_name = e.mem.u32(source + 4);
    e.with_stack(8, |e, access| {
        typed_call!(
            crate::havok::FAMILY,
            0x00dc_ba40,
            crate::havok::data_objects::hk_data_object_dict_read_access(
                e,
                source_object,
                access.addr(),
                source_name,
                0
            )
        );
        let source_index = e.mem.u32(access.addr() + 4);
        let source_records = e.get(source_object, HkDataObjectDict::members).addr();
        let source_offset = source_index << 4;
        let value_low = e.mem.u32(source_records.wrapping_add(source_offset) + 8);
        let info = e.mem.u32(access.addr());
        if e.mem.u8(info + 0x10) & 0x18 != 0 && value_low != 0 {
            add_object_reference(e, value_low);
        }
        let member_type = e.mem.u32(info + 0x10);
        typed_call!(
            crate::havok::FAMILY,
            0x00dc_9710,
            crate::havok::data_objects::hk_data_object_dict_write_access(
                e,
                this,
                access.addr(),
                name,
                member_type
            )
        );
        let source_records = e.get(source_object, HkDataObjectDict::members).addr();
        let value_low = e.mem.u32(source_records.wrapping_add(source_offset) + 8);
        let destination_index = e.mem.u32(access.addr() + 4);
        let destination_records = e.get(this, HkDataObjectDict::members).addr();
        let destination = (destination_index << 4).wrapping_add(destination_records);
        e.mem.set_u32(destination + 8, value_low);
        let value_high = e.mem.u32(source_records.wrapping_add(source_offset) + 0xc);
        e.mem.set_u32(destination + 0xc, value_high);
    });
}

// Typed from 00dcbdd0
pub fn object_tracker_untrack_class(e: &mut Engine, this: u32, class: u32) {
    let name = e.vcall(class, 8, &args![]).u32();
    let registered = if name != 0 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_7800,
            crate::havok::data_containers::hk_cached_hash_map_get_with_default(
                e,
                crate::word_as(this),
                crate::word_as(name),
                crate::word_as(0u32)
            )
        ))
        .u32()
    } else {
        0
    };
    {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_a890, crate::havok::dictionary_operations::hkdataobjectdict_dictionary::remove_empty_class_tree(e, crate::word_as(this), crate::word_as(class)));
    };
    let registered_parent = e.vcall(registered, 0x10, &args![]).u32();
    if registered_parent != 0 {
        e.with_stack(4, |e, held| {
            e.mem.set_u32(held.addr(), class);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00dc_8fe0,
                crate::havok::hkdataobjectdict_l::fn_00dc8fe0(
                    e,
                    crate::word_as(this + tracker::DERIVED_MAP),
                    crate::word_as(registered_parent),
                    held.addr()
                )
            );
        });
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00dc_b990,
        crate::havok::data_objects::release_class_handles(e, class)
    );
    let derived_map = this + tracker::DERIVED_MAP;
    e.with_stack(0x10, |e, block| {
        let children = block.addr();
        array_init_empty(e, children);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let base = e.mem.u32(router);
        e.mem.set_u32(router, base.wrapping_add(0x100));
        e.mem.set_u32(children, base);
        e.mem.set_u32(children + 0xc, base);
        e.mem.set_u32(children + 8, 0x8000_0040);
        let mut index = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_8e30,
            crate::havok::hkdataobjectdict_h::fn_00dc8e30(
                e,
                crate::word_as(derived_map),
                crate::word_as(class)
            )
        );
        let has_chain = index != -1;
        if has_chain {
            while index != -1 {
                let entries = e.mem.u32(derived_map);
                let child = e
                    .mem
                    .u32(entries.wrapping_add((index as u32).wrapping_mul(8)));
                array_push_word(e, children, child);
                let entries = e.mem.u32(derived_map);
                index = e
                    .mem
                    .i32(entries.wrapping_add((index as u32).wrapping_mul(8)) + 4);
            }
        }
        let mut i = 0;
        while i < e.mem.i32(children + 4) {
            let child = e
                .mem
                .u32(e.mem.u32(children).wrapping_add((i as u32).wrapping_mul(4)));
            typed_call!(
                crate::havok::FAMILY,
                0x00dc_bdd0,
                crate::havok::data_objects::object_tracker_untrack_class(e, this, child)
            );
            let child = e
                .mem
                .u32(e.mem.u32(children).wrapping_add((i as u32).wrapping_mul(4)));
            release_object(e, child);
            i += 1;
        }
        if has_chain {
            typed_call!(
                crate::havok::FAMILY,
                0x00dc_9030,
                crate::havok::data_objects::hk_serialize_multi_map_remove_key(
                    e,
                    derived_map,
                    class
                )
            );
        }
        if base == e.mem.u32(children) {
            e.mem.set_u32(children + 4, 0);
        }
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        e.mem.set_u32(router, base);
        let allocator = router_allocator(e);
        let capacity = e.mem.u32(children + 8);
        e.mem.set_u32(children + 4, 0);
        if capacity & 0x8000_0000 == 0 {
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
            let data = e.mem.u32(children);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
    });
    let handles = this + tracker::CLASS_HANDLES;
    let record = e
        .call(STRING_MAP_GET_WITH_DEFAULT, &args![handles, name, 0u32])
        .u32();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7820,
        crate::havok::data_containers::hk_cached_hash_map_remove(
            e,
            crate::word_as(handles),
            crate::word_as(name)
        )
    );
    e.call(REMOVE_REFERENCE, &args![record]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7820,
        crate::havok::data_containers::hk_cached_hash_map_remove(
            e,
            crate::word_as(this),
            crate::word_as(name)
        )
    );
}

// Typed from 00dcbfc0
pub fn destroy_class_storage(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x010d_73c8);
    typed_call!(
        crate::havok::FAMILY,
        0x00dc_b990,
        crate::havok::data_objects::release_class_handles(e, this)
    );
    for (array, element_size) in [(0x34u32, 0x18u32), (0x28, 0x18)] {
        let count = e.mem.i32(this + array + 4);
        let records = e.mem.u32(this + array);
        if count > 0 {
            release_member_handles(e, records, count);
        }
        e.mem.set_u32(this + array + 4, 0);
        let allocator = router_allocator(e);
        let capacity = e.mem.u32(this + array + 8);
        if capacity & 0x8000_0000 == 0 {
            let data = e.mem.u32(this + array);
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_size);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        e.mem.set_u32(this + array, 0);
        e.mem.set_u32(this + array + 8, 0x8000_0000);
    }
    array_free(e, this + 0x1c, 4);
    let parent = e.mem.u32(this + 0x18);
    release_object_if_set(e, parent);
    e.mem.set_u32(this + 0x18, 0);
    let handle = e.mem.u32(this + 0x10);
    if handle != 0 {
        e.call(REMOVE_REFERENCE, &args![handle]);
    }
    e.mem.set_u32(this + 0x10, 0);
    e.mem.set_u32(this, 0x010d_62f4);
}

// Typed from 00e066f0
pub fn hkp_mopp_assembler_node_info_update_offset_and_spread(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
) {
    let (this, other) = (this.addr(), other.addr());
    let width = e
        .mem
        .u32(other + 0x28)
        .wrapping_sub(e.mem.u32(other + 0x24));
    e.mem.set_u32(this + 0x38, width);
    let count = e.mem.u32(other + 0x2c);
    e.mem.set_u32(this + 0x3c, count);
    if 0 < e.mem.i32(other + 0x2c) {
        let mut index = 0i32;
        let mut written = this + 0x44;
        let mut read = other + 0x30;
        loop {
            let first = e.mem.u32(read);
            e.mem.set_u32(written - 4, first);
            let spread = e.mem.u32(read + 4).wrapping_sub(e.mem.u32(read));
            e.mem.set_u32(written, spread);
            index += 1;
            read += 4;
            written += 4;
            if index >= e.mem.i32(other + 0x2c) {
                break;
            }
        }
    }
}

// Typed from 00e06730
pub fn snap_extents(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let shift = e.mem.u32(this + 0x24);
    let value = snap_up(e.mem.i32(this + 0x10), shift);
    e.mem.set_i32(this + 0x54, value);
    let value = snap_down(e.mem.i32(this + 0xc), shift);
    e.mem.set_i32(this + 0x48, value);
    let shift = e.mem.u32(this + 0x24);
    let value = snap_down(e.mem.i32(this + 0x14), shift);
    e.mem.set_i32(this + 0x4c, value);
    let value = snap_up(e.mem.i32(this + 0x18), shift);
    e.mem.set_i32(this + 0x58, value);
    let shift = e.mem.u32(this + 0x24);
    let value = snap_down(e.mem.i32(this + 0x1c), shift);
    e.mem.set_i32(this + 0x50, value);
    let value = snap_up(e.mem.i32(this + 0x20), shift);
    e.mem.set_i32(this + 0x5c, value);
}

// Typed from 00e06780
pub fn append_byte(e: &mut Engine, this: Ptr, byte: u8) {
    generator_push(e, this.addr(), byte);
}

// Typed from 00e067b0
pub fn hkp_mopp_code_generator_add_command8(e: &mut Engine, this: Ptr, command: u8, value: u8) {
    generator_push(e, this.addr(), value);
    generator_push(e, this.addr(), command);
}

// Typed from 00e06800
pub fn hkp_mopp_code_generator_add_command16(e: &mut Engine, this: Ptr, command: u8, value: i32) {
    let generator = this.addr();
    generator_push(e, generator, value.to_le_bytes()[0]);
    generator_push(e, generator, value.to_le_bytes()[1]);
    generator_push(e, generator, command);
}

// Typed from 00e06880
pub fn hkp_mopp_code_generator_add_command24(e: &mut Engine, this: Ptr, command: u8, value: i32) {
    let generator = this.addr();
    generator_push(e, generator, value.to_le_bytes()[0]);
    generator_push(e, generator, value.to_le_bytes()[1]);
    generator_push(e, generator, value.to_le_bytes()[2]);
    generator_push(e, generator, command);
}

// Typed from 00e06920
pub fn hkp_mopp_code_generator_add_param24(e: &mut Engine, this: Ptr, value: i32) {
    let generator = this.addr();
    generator_push(e, generator, value.to_le_bytes()[0]);
    generator_push(e, generator, value.to_le_bytes()[1]);
    generator_push(e, generator, value.to_le_bytes()[2]);
}

// Typed from 00e069a0
pub fn emit_command(e: &mut Engine, this: Ptr, command: u8, value: u32) {
    let generator = this.addr();
    generator_push(e, generator, value.to_le_bytes()[0]);
    generator_push(e, generator, value.to_le_bytes()[1]);
    generator_push(e, generator, value.to_le_bytes()[2]);
    generator_push(e, generator, value.to_le_bytes()[3]);
    generator_push(e, generator, command);
}

// Typed from 00e06a60
pub fn hkp_mopp_code_generator_pad(e: &mut Engine, this: Ptr, count: i32) {
    for _ in 0..count.max(0) {
        generator_push(e, this.addr(), 0xcd);
    }
}

// Typed from 00e06c40
pub fn hkp_mopp_default_assembler_add_data_offset(
    e: &mut Engine,
    this: Ptr,
    first: i32,
    second: i32,
) -> u32 {
    let generator = e.mem.u32(this.addr() + 0x10);
    generator_push(e, generator, second.to_le_bytes()[0]);
    let generator = e.mem.u32(this.addr() + 0x10);
    generator_push(e, generator, second.to_le_bytes()[1]);
    let generator = Ptr::new(e.mem.u32(this.addr() + 0x10));
    typed_call!(
        crate::havok::FAMILY,
        0x00e0_6800,
        crate::havok::data_objects::hkp_mopp_code_generator_add_command16(
            e, generator, 0x0d, first
        )
    );
    5
}

// Typed from 00e06cb0
pub fn hkp_mopp_default_assembler_add_rescale(e: &mut Engine, this: Ptr, info: Ptr) {
    for offset in [0x10, 0xc, 8, 4] {
        let generator = e.mem.u32(this.addr() + 0x10);
        let byte = e.mem.u8(info.addr() + offset);
        generator_push(e, generator, byte);
    }
}

// Typed from 00e06e00
pub fn hkp_mopp_default_assembler_add_terminals(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    second: Ptr,
    third: Ptr,
) -> i32 {
    let (node, second, third) = (node.addr(), second.addr(), third.addr());
    let generator = e.mem.u32(this.addr() + 0x10);
    let start = e.mem.u32(generator + 0xc);
    let terminals = e.mem.u32(node + 0x60);
    let distance = e.mem.u32(terminals).wrapping_sub(e.mem.u32(third + 0x34));
    if distance < 0x20 {
        generator_push(e, generator, distance.to_le_bytes()[0].wrapping_add(0x30));
    } else if distance < 0x100 {
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_67b0,
            crate::havok::data_objects::hkp_mopp_code_generator_add_command8(
                e,
                Ptr::new(generator),
                0x50,
                distance.to_le_bytes()[0]
            )
        );
    } else if distance < 0x10000 {
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_6800,
            crate::havok::data_objects::hkp_mopp_code_generator_add_command16(
                e,
                Ptr::new(generator),
                0x51,
                distance as i32
            )
        );
    } else if distance < 0x100_0000 {
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_6880,
            crate::havok::data_objects::hkp_mopp_code_generator_add_command24(
                e,
                Ptr::new(generator),
                0x52,
                distance as i32
            )
        );
    } else {
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_69a0,
            crate::havok::data_objects::emit_command(e, Ptr::new(generator), 0x53, distance)
        );
    }
    let mut index = 0i32;
    if 0 < e.mem.i32(node + 0x2c) {
        loop {
            let value = e.mem.u32(node + 0x30 + 4 * index as u32);
            if value != 0 && e.mem.u32(second + 0x44 + 4 * index as u32) != 0 {
                typed_call!(
                    crate::havok::FAMILY,
                    0x00e0_6bc0,
                    crate::havok::vehicle_meshes::hkpmoppdefaultassembler_invoke_offset(
                        e,
                        this,
                        index as u32,
                        value as i32
                    )
                );
            }
            index += 1;
            if index >= e.mem.i32(node + 0x2c) {
                break;
            }
        }
    }
    let generator = e.mem.u32(this.addr() + 0x10);
    e.mem.u32(generator + 0xc).wrapping_sub(start) as i32
}

// Typed from 00e07070
pub fn requantize_words(e: &mut Engine, first: Ptr, second: Ptr, out: Ptr) {
    let (first, second, out) = (first.addr(), second.addr(), out.addr());
    let mut count = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e0_7040,
        crate::havok::methods::hkpmoppdefaultassembler_get_offset(
            e,
            crate::word_as(Ptr::<()>::new(first)),
            crate::word_as(Ptr::<()>::new(second))
        )
    );
    e.mem.set_u8(out, 0);
    if count <= 0 {
        for offset in [0x24, 0x28, 0x2c, 0x30] {
            let word = e.mem.u32(first + offset);
            e.mem.set_u32(second + offset, word);
        }
        return;
    }
    if count >= 4 {
        count = 4;
    }
    loop {
        let shift = e.mem.i32(first + 0x24).wrapping_sub(count);
        e.mem.set_i32(second + 0x24, shift);
        let mut lane = 0u32;
        while lane < 3 {
            let shift = e.mem.u32(first + 0x24);
            let base = e.mem.i32(first + 0x28 + 4 * lane);
            let quotient = e
                .mem
                .i32(second + 0xc + 8 * lane)
                .wrapping_sub(base)
                .wrapping_shr(shift);
            let snapped = quotient.wrapping_shl(shift).wrapping_add(base);
            e.mem.set_i32(second + 0x28 + 4 * lane, snapped);
            e.mem.set_i32(out + 8 + 4 * lane, quotient);
            let span = e
                .mem
                .i32(second + 0x10 + 8 * lane)
                .wrapping_sub(e.mem.i32(second + 0x28 + 4 * lane));
            let shift = e.mem.u32(second + 0x24);
            if span.wrapping_shr(shift) >= 0xff {
                break;
            }
            lane += 1;
        }
        if lane >= 3 {
            break;
        }
        count = count.wrapping_sub(1);
    }
    e.mem.set_i32(out + 4, count);
    e.mem.set_u8(out, 1);
}

// Typed from 00e07160
pub fn hkp_mopp_default_assembler_pre_calc_scale(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    parent: Ptr,
    info: Ptr,
) -> i32 {
    let (this, node, parent, info) = (this.addr(), node.addr(), parent.addr(), info.addr());
    let shift = e.mem.i32(info + 8);
    if e.mem.u8(node + 4) != 0 {
        let mut best = x87_quiet(e.mem.f32(this + 0x58));
        let limit = (1u32.rotate_left(shift as u32 & 31)) as i32;
        let mut extent = this + 0x60;
        let mut low = node + 0xc;
        for lane in 0..3u32 {
            if e.mem.u8(node + 0x39) == 0 {
                e.mem.set_u8(node + 0x3b + lane, 1);
            }
            let value = x87_quiet(e.mem.f32(extent));
            let span =
                crate::native::to_float(f64::from(e.mem.f32(low + 4)) - f64::from(e.mem.f32(low)));
            if f64::from(value) > f64::from(span) && f64::from(best) > f64::from(value) {
                let scale = x87_quiet(e.mem.f32(this + 0x3c));
                let product = crate::native::to_float(x87_mul(f64::from(value), f64::from(scale)));
                let converted = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_fef0, crate::havok::matrix_and_memory_ops::hkmathtypes_computation::hk_math_hk_float_to_int(e,crate::word_as(product.to_bits())); registers product.to_bits()).i32();
                if converted.wrapping_shl(7) >= limit {
                    best = value;
                } else if e.mem.u8(node + 0x39) == 0 {
                    e.mem.set_u8(node + 0x3b + lane, 2);
                }
            }
            extent += 4;
            low += 8;
        }
        let scale = x87_quiet(e.mem.f32(this + 0x3c));
        let factor = e.mem.f64(SCALE_FACTOR);
        let scaled =
            crate::native::to_float(x87_mul(x87_mul(f64::from(scale), factor), f64::from(best)));
        let mut remaining = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_fef0, crate::havok::matrix_and_memory_ops::hkmathtypes_computation::hk_math_hk_float_to_int(e,crate::word_as(scaled.to_bits())); registers scaled.to_bits()).u32();
        let mut bits = 0i32;
        while remaining != 0 {
            remaining >>= 1;
            bits += 1;
        }
        return if bits + 6 > shift { bits + 6 } else { shift };
    }
    if e.mem.u8(node + 0x39) == 0
        && e.mem.i32(info) < e.mem.i32(this + 0x1c)
        && engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_7040,
            crate::havok::methods::hkpmoppdefaultassembler_get_offset(
                e,
                crate::word_as(Ptr::<()>::new(parent)),
                crate::word_as(Ptr::<()>::new(info))
            )
        ) > 2
    {
        e.mem.set_u8(node + 0x3a, 1);
    }
    if e.mem.u8(node + 0x3a) == 1 {
        e.with_stack(0x14, |e, out| {
            typed_call!(
                crate::havok::FAMILY,
                0x00e0_7070,
                crate::havok::data_objects::requantize_words(
                    e,
                    Ptr::new(parent),
                    Ptr::new(info),
                    out
                )
            );
        });
    }
    let children = [e.mem.u32(node + 0x70), e.mem.u32(node + 0x74)];
    let mut results = [-1i32, -1];
    let mut smallest = 0x7fff_ffffi32;
    for side in [1usize, 0] {
        let child = children[side];
        if child == 0 {
            continue;
        }
        e.with_stack(0x48, |e, copy| {
            typed_call!(
                crate::havok::FAMILY,
                0x00e0_95d0,
                crate::havok::data_objects::hkp_mopp_assembler_node_info_construct(
                    e,
                    copy,
                    Ptr::new(info),
                    Ptr::new(child),
                    Ptr::new(this + 0x30)
                )
            );
            results[side] = typed_call!(
                crate::havok::FAMILY,
                0x00e0_7160,
                crate::havok::data_objects::hkp_mopp_default_assembler_pre_calc_scale(
                    e,
                    Ptr::new(this),
                    Ptr::new(child),
                    Ptr::new(info),
                    copy
                )
            );
            let copied = e.mem.i32(copy.addr() + 8);
            if smallest >= copied {
                smallest = copied;
            }
        });
    }
    let mut current = smallest.wrapping_add(2);
    let ceiling = shift.wrapping_add(2);
    if ceiling < current {
        current = ceiling;
    }
    for side in 0..2 {
        let child = children[side];
        if child == 0 {
            continue;
        }
        let result = results[side];
        if e.mem.u8(node + 0x39) != 0 {
            if e.mem.u8(child + 0x39) == 0 && result < current {
                e.mem.set_u8(child + 0x3a, 1);
            }
        } else if result < shift {
            e.mem.set_u8(child + 0x3a, 1);
        }
        if e.mem.u8(child + 0x3a) == 0 && current >= result {
            current = result;
        }
    }
    current
}

// Typed from 00e07400
pub fn hkp_mopp_default_assembler_calc_term_cut(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
) {
    let (this, first, second) = (this.addr(), first.addr(), second.addr());
    for lane in 0..3u32 {
        let shift = e.mem.u32(second + 0x24);
        let width = crate::native::to_float(
            f64::from(e.mem.f32(first + 0x10 + 8 * lane))
                - f64::from(e.mem.f32(first + 0xc + 8 * lane)),
        );
        let power = f64::from(1i32.wrapping_shl(shift));
        let mut quotient = crate::native::to_float(power / f64::from(e.mem.f32(this + 0x3c)));
        let limit = x87_quiet(e.mem.f32(this + 0x58));
        if limit.partial_cmp(&quotient) != Some(std::cmp::Ordering::Less) {
            quotient = limit;
        }
        let extent = x87_quiet(e.mem.f32(this + 0x60 + 4 * lane));
        if f64::from(extent) > f64::from(width)
            && quotient.partial_cmp(&extent) != Some(std::cmp::Ordering::Less)
        {
            quotient = extent;
        }
        let scale = x87_quiet(e.mem.f32(this + 0x3c));
        let product = crate::native::to_float(x87_mul(f64::from(scale), f64::from(quotient)));
        let n = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_fef0, crate::havok::matrix_and_memory_ops::hkmathtypes_computation::hk_math_hk_float_to_int(e,crate::word_as(product.to_bits())); registers product.to_bits()).u32();
        let low = e.mem.u32(second + 0xc + 8 * lane).wrapping_sub(n);
        e.mem.set_u32(first + 0x44 + 4 * lane, low);
        let high = e
            .mem
            .u32(second + 0x10 + 8 * lane)
            .wrapping_add(n)
            .wrapping_add(1);
        e.mem.set_u32(first + 0x50 + 4 * lane, high);
    }
}

// Typed from 00e07550
pub fn hkp_mopp_default_assembler_add_cut(e: &mut Engine, this: Ptr, node: Ptr, info: Ptr) {
    let (this, node, info) = (this.addr(), node.addr(), info.addr());
    for lane in 0..3u32 {
        if e.mem.u8(node + 0x3b + lane) == 1 {
            let base = e.mem.i32(info + 0x28 + 4 * lane);
            let shift = e.mem.u32(info + 0x24);
            let generator = e.mem.u32(this + 0x10);
            let high = e
                .mem
                .i32(info + 0x10 + 8 * lane)
                .wrapping_sub(base)
                .wrapping_shr(shift);
            let low = e
                .mem
                .i32(info + 0xc + 8 * lane)
                .wrapping_sub(base)
                .wrapping_shr(shift);
            generator_push(e, generator, high.to_le_bytes()[0].wrapping_add(1));
            let generator = e.mem.u32(this + 0x10);
            generator_push(e, generator, low.to_le_bytes()[0]);
            let generator = e.mem.u32(this + 0x10);
            generator_push(e, generator, lane.to_le_bytes()[0].wrapping_add(0x26));
        }
        if e.mem.u8(node + 0x3b + lane) == 2 {
            let high = e.mem.i32(info + 0x10 + 8 * lane).wrapping_add(1);
            let generator = Ptr::new(e.mem.u32(this + 0x10));
            typed_call!(
                crate::havok::FAMILY,
                0x00e0_6920,
                crate::havok::data_objects::hkp_mopp_code_generator_add_param24(e, generator, high)
            );
            let low = e.mem.i32(info + 0xc + 8 * lane);
            let generator = Ptr::new(e.mem.u32(this + 0x10));
            typed_call!(
                crate::havok::FAMILY,
                0x00e0_6920,
                crate::havok::data_objects::hkp_mopp_code_generator_add_param24(e, generator, low)
            );
            let generator = e.mem.u32(this + 0x10);
            generator_push(e, generator, lane.to_le_bytes()[0].wrapping_add(0x29));
        }
    }
}

// Typed from 00e07b90
pub fn hkp_mopp_default_assembler_get_scale_info(e: &mut Engine, _this: Ptr, node: Ptr, out: Ptr) {
    let (node, out) = (node.addr(), out.addr());
    let fill = e.mem.u32(SPLIT_LANE_FILL);
    let lanes = [
        e.mem.u32(node + 0xc),
        e.mem.u32(node + 0x14),
        e.mem.u32(node + 0x1c),
        fill,
    ];
    store_lanes(e, out, lanes);
    let width = |e: &Engine, high: u32, low: u32| {
        crate::native::to_float(
            f64::from(e.mem.f32(node + high)) - f64::from(e.mem.f32(node + low)),
        )
    };
    let mut largest = 0.0f32;
    let first = width(e, 0x10, 0xc);
    if f64::from(first).partial_cmp(&e.mem.f64(SCALE_INFO_FLOOR)) != Some(std::cmp::Ordering::Less)
    {
        largest = first;
    }
    let second = width(e, 0x18, 0x14);
    if second.partial_cmp(&largest) != Some(std::cmp::Ordering::Less) {
        largest = second;
    }
    let third = width(e, 0x20, 0x1c);
    if third.partial_cmp(&largest) != Some(std::cmp::Ordering::Less) {
        largest = third;
    }
    let quotient = x87_div(
        e.mem.f64(SCALE_INFO_NUMERATOR),
        f64::from(x87_quiet(largest)),
    );
    let result = crate::native::to_float(x87_mul(quotient, e.mem.f64(SCALE_INFO_FACTOR)));
    e.mem.set_u32(out + 0xc, result.to_bits());
}

// Typed from 00e07ca0
pub fn hkp_mopp_default_assembler_assemble_non_terminal_command(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    second: Ptr,
    info: Ptr,
    rescale: Ptr,
) -> i32 {
    {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_6b20,
            crate::havok::geometry_vectors::hkpmoppdefaultassembler_initialize_offset(
                e,
                crate::word_as(node)
            )
        );
    };
    let generator = e.mem.u32(this.addr() + 0x10);
    let start = e.mem.u32(generator + 0xc);
    let vector: Ptr = Ptr::new(e.mem.u32(node.addr() + 0x60));
    let code = {
        typed_call!(crate::havok::FAMILY,0x00e0_6f20,crate::havok::mopp_assembler::hkpmoppdefaultassembler_callback::hkp_mopp_default_assembler_get_split_code(e,this, vector))
    };
    let (high, low) = e.with_stack(8, |e, indices| {
        {
            typed_call!(crate::havok::FAMILY,0x00e0_7880,crate::havok::mopp_assembler::hkpmoppdefaultassembler_monitoring::hkp_mopp_default_assembler_find_planes(e,
                this,
                node,
                info,
                indices,
                Ptr::<()>::new(indices.addr() + 4)
            ));
        };
        (e.mem.i32(indices.addr()), e.mem.i32(indices.addr() + 4))
    });
    let later = e.mem.u32(node.addr() + 0x74);
    let later_end = e.mem.i32(later + 0x5c);
    let earlier = e.mem.u32(node.addr() + 0x70);
    let earlier_end = e.mem.i32(earlier + 0x5c);
    {
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_7680,
            crate::havok::mopp_assembler::hkpmoppdefaultassembler_callback::split_command(
                e,
                this,
                low,
                high,
                code as i32,
                earlier_end,
                later_end
            )
        );
    };
    let difference = e
        .mem
        .u32(info.addr() + 0x34)
        .wrapping_sub(e.mem.u32(second.addr() + 0x34));
    if difference != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_6d70,
            crate::havok::vehicle_meshes::hkp_mopp_default_assembler_check_and_add_properties(
                e, this, difference
            )
        );
    }
    {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_6db0,
            crate::havok::allocator_tables::hkpmoppdefaultassembler_invoke_offset(
                e,
                crate::word_as(this),
                crate::word_as(node),
                crate::word_as(second),
                crate::word_as(info)
            )
        );
    };
    typed_call!(
        crate::havok::FAMILY,
        0x00e0_7550,
        crate::havok::data_objects::hkp_mopp_default_assembler_add_cut(e, this, node, info)
    );
    if e.mem.u8(rescale.addr()) != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_6cb0,
            crate::havok::data_objects::hkp_mopp_default_assembler_add_rescale(e, this, rescale)
        );
    }
    let generator = e.mem.u32(this.addr() + 0x10);
    let used = e.mem.u32(generator + 0xc);
    e.mem.set_u32(node.addr() + 0x5c, used);
    e.mem.set_u8(node.addr() + 0x38, 1);
    let generator = e.mem.u32(this.addr() + 0x10);
    e.mem.u32(generator + 0xc).wrapping_sub(start) as i32
}

// Typed from 00e07da0
pub fn hkp_mopp_default_assembler_pre_calc_cut_positions(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    parent: Ptr,
    info: Ptr,
) {
    let (this_addr, node_addr, info_addr) = (this.addr(), node.addr(), info.addr());
    if e.mem.u8(node_addr + 0x38) != 0 {
        return;
    }
    if e.mem.u8(node_addr + 4) != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_6730,
            crate::havok::data_objects::snap_extents(e, info)
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_7400,
            crate::havok::data_objects::hkp_mopp_default_assembler_calc_term_cut(
                e, this, node, info
            )
        );
        return;
    }
    if e.mem.u8(node_addr + 0x3a) == 1 {
        e.with_stack(0x14, |e, out| {
            typed_call!(
                crate::havok::FAMILY,
                0x00e0_7070,
                crate::havok::data_objects::requantize_words(e, parent, info, out)
            )
        });
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00e0_6730,
        crate::havok::data_objects::snap_extents(e, info)
    );
    let vector: Ptr = Ptr::new(e.mem.u32(node_addr + 0x60));
    let code = {
        typed_call!(crate::havok::FAMILY,0x00e0_6f20,crate::havok::mopp_assembler::hkpmoppdefaultassembler_callback::hkp_mopp_default_assembler_get_split_code(e,this, vector))
    } as i32;
    e.with_stack(8, |e, indices| {
        {
            typed_call!(crate::havok::FAMILY,0x00e0_7880,crate::havok::mopp_assembler::hkpmoppdefaultassembler_monitoring::hkp_mopp_default_assembler_find_planes(e,
                this,
                node,
                info,
                indices,
                Ptr::<()>::new(indices.addr() + 4)
            ));
        };
    });
    let later = e.mem.u32(node_addr + 0x74);
    let earlier = e.mem.u32(node_addr + 0x70);
    for lane in 0..3u32 {
        let scale = x87_quiet(e.mem.f32(this_addr + 0x3c));
        let product = crate::native::to_float(x87_mul(
            f64::from(x87_quiet(e.mem.f32(this_addr + 0x54))),
            f64::from(scale),
        ));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_fef0,
            crate::havok::matrix_and_memory_ops::hkmathtypes_computation::hk_math_hk_float_to_int(
                e,
                crate::word_as(product.to_bits())
            )
        );
        e.mem.set_u32(node_addr + 0x44 + 4 * lane, 0);
        e.mem.set_u32(node_addr + 0x50 + 4 * lane, 0x7fff_ffff);
    }
    for child in [later, earlier] {
        if child == 0 {
            continue;
        }
        e.with_stack(0x48, |e, copy| {
            typed_call!(
                crate::havok::FAMILY,
                0x00e0_95d0,
                crate::havok::data_objects::hkp_mopp_assembler_node_info_construct(
                    e,
                    copy,
                    info,
                    Ptr::new(child),
                    Ptr::new(this_addr + 0x30)
                )
            );
            typed_call!(
                crate::havok::FAMILY,
                0x00e0_7da0,
                crate::havok::data_objects::hkp_mopp_default_assembler_pre_calc_cut_positions(
                    e,
                    this,
                    Ptr::new(child),
                    info,
                    copy
                )
            );
        });
        if child == later {
            if code <= 2 {
                e.mem
                    .set_u32(child.wrapping_add((code as u32).wrapping_mul(4)) + 0x44, 0);
            }
        } else if code <= 2 {
            e.mem.set_u32(
                child.wrapping_add((code as u32).wrapping_mul(4)) + 0x50,
                0x7fff_ffff,
            );
        }
        for lane in 0..3u32 {
            let flag = e.mem.i8(child + 0x3b + lane);
            let child_low = e.mem.i32(child + 0x44 + 4 * lane);
            let child_high = e.mem.i32(child + 0x50 + 4 * lane);
            if flag == 1 {
                if !(child_low > e.mem.i32(info_addr + 0x48 + 4 * lane))
                    && !(child_high < e.mem.i32(info_addr + 0x54 + 4 * lane))
                {
                    let current = e.mem.i8(node_addr + 0x3b + lane);
                    e.mem.set_i8(node_addr + 0x3b + lane, current.max(1));
                    e.mem.set_u8(child + 0x3b + lane, 0);
                }
            } else if flag == 2
                && !(child_low > e.mem.i32(info_addr + 0xc + 8 * lane))
                && !(child_high < e.mem.i32(info_addr + 0x10 + 8 * lane))
            {
                e.mem.set_u8(node_addr + 0x3b + lane, 2);
                e.mem.set_u8(child + 0x3b + lane, 0);
            }
            if e.mem.u8(child + 0x3b + lane) == 0 {
                let node_low = e.mem.i32(node_addr + 0x44 + 4 * lane);
                e.mem
                    .set_i32(node_addr + 0x44 + 4 * lane, node_low.max(child_low));
                let node_high = e.mem.i32(node_addr + 0x50 + 4 * lane);
                e.mem
                    .set_i32(node_addr + 0x50 + 4 * lane, node_high.min(child_high));
            }
        }
    }
}

// Typed from 00e08040
pub fn hkp_mopp_default_assembler_assemblesub_node(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    second: Ptr,
    info: Ptr,
) -> i32 {
    let (this_addr, node_addr, info_addr) = (this.addr(), node.addr(), info.addr());
    if e.mem.u8(node_addr + 0x38) != 0 {
        return 3;
    }
    let level = e.mem.i32(info_addr);
    if !(level > e.mem.i32(this_addr + 0x18))
        && level % e.mem.i32(this_addr + 0x70) == 0
        && e.mem.u8(info_addr + 4) == 0
    {
        e.mem.set_u8(info_addr + 4, 1);
        let saved = e.mem.u32(this_addr + 0x18);
        let mut result = -1;
        if e.mem.u8(node_addr + 0x38) == 0 {
            loop {
                let generator = e.mem.u32(this_addr + 0x10);
                let used = e.mem.u32(generator + 0xc);
                result = e.with_stack(0x48, |e, copy| {
                    for word in 0..0x12u32 {
                        let value = e.mem.u32(info_addr + 4 * word);
                        e.mem.set_u32(copy.addr() + 4 * word, value);
                    }
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00e0_8040,
                        crate::havok::data_objects::hkp_mopp_default_assembler_assemblesub_node(
                            e, this, node, second, copy
                        )
                    )
                });
                if e.mem.i32(this_addr + 0x28) > e.mem.i32(this_addr + 0x24) {
                    break;
                }
                let generator = e.mem.u32(this_addr + 0x10);
                if used == e.mem.u32(generator + 0xc) {
                    let limit = e.mem.i32(this_addr + 0x18);
                    if limit < 0 {
                        break;
                    }
                    let lowered = limit.wrapping_sub(e.mem.i32(this_addr + 0x70));
                    e.mem.set_i32(this_addr + 0x18, lowered);
                }
                if e.mem.u8(node_addr + 0x38) != 0 {
                    break;
                }
            }
        }
        e.mem.set_u32(this_addr + 0x18, saved);
        e.mem.set_u8(info_addr + 4, 0);
        return result;
    }
    if e.mem.u8(node_addr + 4) != 0 {
        {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e0_6b20,
                crate::havok::geometry_vectors::hkpmoppdefaultassembler_initialize_offset(
                    e,
                    crate::word_as(node)
                )
            );
        };
        let allowed = e.with_stack(4, |e, flag| {
            let flag: Ptr = e
                .call(0x00e0_6af0, &engine_core::args![this, flag, node, info])
                .ptr();
            e.mem.u8(flag.addr()) != 0
        });
        if !allowed {
            return -1;
        }
        return engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_7c50,
            crate::havok::operations::hkp_mopp_default_assembler_assemble_cut_and_terminal_command(
                e,
                crate::word_as(this),
                crate::word_as(node),
                crate::word_as(second),
                crate::word_as(info)
            )
        );
    }
    e.with_stack(0x14, |e, commands| {
        e.mem.set_u8(commands.addr(), 0);
        e.mem.set_i32(commands.addr() + 4, -1);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_7510,
            crate::havok::operations::hkp_mopp_default_assembler_init_top_down(
                e,
                crate::word_as(this),
                crate::word_as(node),
                crate::word_as(second),
                crate::word_as(info),
                crate::word_as(commands)
            )
        );
        let later = e.mem.u32(node_addr + 0x74);
        let mut later_result = -1;
        if later != 0 {
            later_result = e.with_stack(0x48, |e, copy| {
                typed_call!(
                    crate::havok::FAMILY,
                    0x00e0_95d0,
                    crate::havok::data_objects::hkp_mopp_assembler_node_info_construct(
                        e,
                        copy,
                        info,
                        Ptr::new(later),
                        Ptr::new(this_addr + 0x30)
                    )
                );
                typed_call!(
                    crate::havok::FAMILY,
                    0x00e0_8040,
                    crate::havok::data_objects::hkp_mopp_default_assembler_assemblesub_node(
                        e,
                        this,
                        Ptr::new(later),
                        info,
                        copy
                    )
                )
            });
            if later_result >= 0 {
                {
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00e0_6aa0,
                        crate::havok::allocator_tables::hkp_mopp_default_assembler_release_node(
                            e,
                            crate::word_as(this),
                            crate::word_as(Ptr::<()>::new(later))
                        )
                    );
                };
            }
        }
        let earlier = e.mem.u32(node_addr + 0x70);
        if earlier == 0 {
            return -1;
        }
        let earlier_result = e.with_stack(0x48, |e, copy| {
            typed_call!(
                crate::havok::FAMILY,
                0x00e0_95d0,
                crate::havok::data_objects::hkp_mopp_assembler_node_info_construct(
                    e,
                    copy,
                    info,
                    Ptr::new(earlier),
                    Ptr::new(this_addr + 0x30)
                )
            );
            typed_call!(
                crate::havok::FAMILY,
                0x00e0_8040,
                crate::havok::data_objects::hkp_mopp_default_assembler_assemblesub_node(
                    e,
                    this,
                    Ptr::new(earlier),
                    info,
                    copy
                )
            )
        });
        if earlier_result < 0 {
            return -1;
        }
        {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e0_6aa0,
                crate::havok::allocator_tables::hkp_mopp_default_assembler_release_node(
                    e,
                    crate::word_as(this),
                    crate::word_as(Ptr::<()>::new(earlier))
                )
            );
        };
        if later_result < 0 {
            return -1;
        }
        let allowed = e.with_stack(4, |e, flag| {
            let flag: Ptr = e
                .call(0x00e0_6af0, &engine_core::args![this, flag, node, info])
                .ptr();
            e.mem.u8(flag.addr()) != 0
        });
        if !allowed {
            return -1;
        }
        let commands_count = e.mem.u32(this_addr + 0x28).wrapping_add(1);
        e.mem.set_u32(this_addr + 0x28, commands_count);
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_7ca0,
            crate::havok::data_objects::hkp_mopp_default_assembler_assemble_non_terminal_command(
                e, this, node, second, info, commands
            )
        )
        .wrapping_add(earlier_result)
        .wrapping_add(later_result)
    })
}

// Typed from 00e08240
pub fn hkp_mopp_default_assembler_calc_terminal_ids_for_chunks(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    second: u32,
    third: u32,
) -> u32 {
    let (this_addr, node_addr) = (this.addr(), node.addr());
    e.mem.set_u8(node_addr + 0x38, 0);
    let (chunk, mut counter) = if e.mem.i32(node_addr + 0x40) >= 0 {
        (e.mem.u32(node_addr + 0x40), 0)
    } else {
        (second, third)
    };
    let table = e.mem.u32(this_addr + 0x14);
    if e.mem.u32(table + 0x1c) != 0 {
        e.mem.set_u32(node_addr + 0x24, counter);
    }
    if e.mem.u8(node_addr + 4) != 0 {
        let table = e.mem.u32(this_addr + 0x14);
        if e.mem.u32(table + 0x1c) != 0 {
            let terminals = e.mem.u32(node_addr + 0x60);
            let first = e.mem.u32(terminals);
            e.mem.set_u32(terminals + 0x10, first);
            let table = e.mem.u32(this_addr + 0x14);
            let slot = array_push_slot(e, table + 4);
            e.mem.set_u32(slot + 4, (chunk << 8) | counter);
            let terminals = e.mem.u32(node_addr + 0x60);
            let first = e.mem.u32(terminals);
            e.mem.set_u32(slot, first);
            let terminals = e.mem.u32(node_addr + 0x60);
            e.mem.set_u32(terminals, counter);
            counter = counter.wrapping_add(1);
        }
    } else {
        let later = Ptr::new(e.mem.u32(node_addr + 0x74));
        let after_later = typed_call!(
            crate::havok::FAMILY,
            0x00e0_8240,
            crate::havok::data_objects::hkp_mopp_default_assembler_calc_terminal_ids_for_chunks(
                e, this, later, chunk, counter
            )
        );
        let earlier = Ptr::new(e.mem.u32(node_addr + 0x70));
        counter = typed_call!(
            crate::havok::FAMILY,
            0x00e0_8240,
            crate::havok::data_objects::hkp_mopp_default_assembler_calc_terminal_ids_for_chunks(
                e,
                this,
                earlier,
                chunk,
                after_later
            )
        );
    }
    let table = e.mem.u32(this_addr + 0x14);
    if e.mem.u32(table + 0x1c) != 0 {
        e.mem.set_u32(node_addr + 0x24, 0);
        e.mem.set_u32(node_addr + 0x28, counter);
    }
    if e.mem.i32(node_addr + 0x40) < 0 {
        counter
    } else {
        third
    }
}

// Typed from 00e08320
pub fn copy_jump_command_info(e: &mut Engine, destination: Ptr, source: Ptr, offset: i32) {
    let (destination, source) = (destination.addr(), source.addr());
    let mut index = 0u32;
    if 0 < e.mem.i32(source + 4) {
        loop {
            let slot = array_push_slot(e, destination);
            let data = e.mem.u32(source);
            let second = e.mem.u32(data.wrapping_add(index.wrapping_mul(8)) + 4);
            e.mem.set_u32(slot + 4, second);
            let data = e.mem.u32(source);
            let first = e
                .mem
                .u32(data.wrapping_add(index.wrapping_mul(8)))
                .wrapping_add(offset as u32);
            index += 1;
            e.mem.set_u32(slot, first);
            if index as i32 >= e.mem.i32(source + 4) {
                break;
            }
        }
    }
}

// Typed from 00e084f0
pub fn hkp_mopp_default_assembler_calc_chunk_points(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    second: Ptr,
    info: Ptr,
    terminals_out: Ptr,
) -> i32 {
    let (this_addr, node_addr, second_addr, info_addr, out) = (
        this.addr(),
        node.addr(),
        second.addr(),
        info.addr(),
        terminals_out.addr(),
    );
    if terminal_embedder(e, this_addr) != 0 {
        let carried = e.mem.u32(second_addr + 0x34);
        e.mem.set_u32(info_addr + 0x34, carried);
    }
    if e.mem.u8(node_addr + 4) != 0 {
        if terminal_embedder(e, this_addr) != 0 {
            let terminals = e.mem.u32(node_addr + 0x60);
            let first = e.mem.u32(terminals);
            e.mem.set_u32(info_addr + 0x34, first);
        }
        let start = generator_used(e, this_addr);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_7c50,
            crate::havok::operations::hkp_mopp_default_assembler_assemble_cut_and_terminal_command(
                e,
                crate::word_as(this),
                crate::word_as(node),
                crate::word_as(second),
                crate::word_as(info)
            )
        );
        let size = generator_used(e, this_addr).wrapping_sub(start) as i32;
        let terminals = e.mem.u32(node_addr + 0x60);
        array_push_word_from(e, out, terminals);
        let terminals = e.mem.u32(node_addr + 0x60);
        let first = e.mem.u32(terminals);
        let embedder = terminal_embedder(e, this_addr);
        if embedder == 0 {
            return size;
        }
        let added = e.with_stack(4, |e, word| {
            e.mem.set_u32(word.addr(), first);
            e.vcall(embedder, 4, &args![word, 1u32]).i32()
        });
        return added.wrapping_add(size);
    }
    e.with_stack(0x80, |e, frame| {
        let copy = Ptr::new(frame.addr());
        let later_list = frame.addr() + 0x48;
        let earlier_list = frame.addr() + 0x54;
        let merged = frame.addr() + 0x60;
        let commands = Ptr::new(frame.addr() + 0x6c);
        e.mem.set_u8(commands.addr(), 0);
        e.mem.set_i32(commands.addr() + 4, -1);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_7510,
            crate::havok::operations::hkp_mopp_default_assembler_init_top_down(
                e,
                crate::word_as(this),
                crate::word_as(node),
                crate::word_as(second),
                crate::word_as(info),
                crate::word_as(commands)
            )
        );
        let carried = e.mem.u32(second_addr + 0x34);
        e.mem.set_u32(info_addr + 0x34, carried);
        for list in [later_list, earlier_list, merged] {
            e.mem.set_u32(list, 0);
            e.mem.set_u32(list + 4, 0);
            e.mem.set_u32(list + 8, 0x8000_0000);
        }
        let mut totals = [0i32; 2];
        let mut used = [0i32; 3];
        for (side, (child_offset, list)) in [(0x74u32, later_list), (0x70, earlier_list)]
            .into_iter()
            .enumerate()
        {
            let child = Ptr::new(e.mem.u32(node_addr + child_offset));
            typed_call!(
                crate::havok::FAMILY,
                0x00e0_95d0,
                crate::havok::data_objects::hkp_mopp_assembler_node_info_construct(
                    e,
                    copy,
                    info,
                    child,
                    Ptr::new(this_addr + 0x30)
                )
            );
            let start = generator_used(e, this_addr);
            typed_call!(
                crate::havok::FAMILY,
                0x00e0_84f0,
                crate::havok::data_objects::hkp_mopp_default_assembler_calc_chunk_points(
                    e,
                    this,
                    child,
                    info,
                    copy,
                    Ptr::new(list)
                )
            );
            let size = generator_used(e, this_addr).wrapping_sub(start) as i32;
            used[side] = size;
            totals[side] = size;
            let embedder = terminal_embedder(e, this_addr);
            if embedder != 0 && e.mem.u32(list + 4) != 0 {
                let data = e.mem.u32(list);
                let count = e.mem.u32(list + 4);
                let added = e.vcall(embedder, 4, &args![data, count]).i32();
                totals[side] = added.wrapping_add(size);
            }
        }
        let start = generator_used(e, this_addr);
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_7ca0,
            crate::havok::data_objects::hkp_mopp_default_assembler_assemble_non_terminal_command(
                e, this, node, second, info, commands
            )
        );
        used[2] = generator_used(e, this_addr).wrapping_sub(start) as i32;
        array_insert(e, merged, 0, later_list);
        let at = e.mem.u32(merged + 4);
        array_insert(e, merged, at, earlier_list);
        let mut sum = used[1].wrapping_add(used[2]).wrapping_add(used[0]);
        let embedder = terminal_embedder(e, this_addr);
        if embedder != 0 && e.mem.u32(merged + 4) != 0 {
            let data = e.mem.u32(merged);
            let count = e.mem.u32(merged + 4);
            sum = sum.wrapping_add(e.vcall(embedder, 4, &args![data, count]).i32());
        }
        let mut later_jumped = false;
        let mut earlier_jumped = false;
        let table_limit = |e: &Engine| {
            let table = e.mem.u32(this_addr + 0x14);
            e.mem.i32(table).wrapping_sub(e.mem.i32(table + 0x20))
        };
        if sum >= table_limit(e) {
            loop {
                let table = e.mem.u32(this_addr + 0x14);
                let chunk = e.mem.u32(table + 0x14);
                let slot = array_push_slot(e, table + 0x10);
                let (chosen_total, chosen_used, child) = if totals[1] > totals[0] {
                    let chosen = (totals[1], used[1], e.mem.u32(node_addr + 0x70));
                    totals[1] = 5;
                    earlier_jumped = true;
                    sum = if later_jumped {
                        used[2].wrapping_add(10)
                    } else {
                        used[2].wrapping_add(totals[0]).wrapping_add(5)
                    };
                    chosen
                } else {
                    let chosen = (totals[0], used[0], e.mem.u32(node_addr + 0x74));
                    totals[0] = 5;
                    later_jumped = true;
                    sum = if earlier_jumped {
                        used[2].wrapping_add(10)
                    } else {
                        used[2].wrapping_add(totals[1]).wrapping_add(5)
                    };
                    chosen
                };
                let reserve = e.mem.i32(table + 0x20);
                let target = reserve.wrapping_add(chosen_total).wrapping_add(5);
                e.mem.set_i32(slot + 4, target);
                e.mem.set_u32(child + 0x40, chunk);
                let shrink = 5i32.wrapping_sub(chosen_used);
                let generator = e.mem.u32(this_addr + 0x10);
                let count = e.mem.i32(generator + 0xc).wrapping_add(shrink);
                e.mem.set_i32(generator + 0xc, count);
                if later_jumped {
                    let later = e.mem.u32(node_addr + 0x74);
                    let position = e.mem.i32(later + 0x5c).wrapping_add(shrink);
                    e.mem.set_i32(later + 0x5c, position);
                }
                let earlier = e.mem.u32(node_addr + 0x70);
                let position = e.mem.i32(earlier + 0x5c).wrapping_add(shrink);
                e.mem.set_i32(earlier + 0x5c, position);
                let position = e.mem.i32(node_addr + 0x5c).wrapping_add(shrink);
                e.mem.set_i32(node_addr + 0x5c, position);
                if sum < table_limit(e) {
                    break;
                }
            }
        }
        e.mem.set_u32(out + 4, 0);
        if !later_jumped {
            array_insert(e, out, 0, later_list);
        }
        if !earlier_jumped {
            let at = e.mem.u32(out + 4);
            array_insert(e, out, at, earlier_list);
        }
        array_release(e, merged);
        array_release(e, earlier_list);
        array_release(e, later_list);
        sum
    })
}

// Typed from 00e08a60
pub fn hkp_mopp_default_assembler_assemble_sub_node_into_chunks(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    second: Ptr,
    info: Ptr,
    chunk: i32,
    list: Ptr,
) {
    let (this_addr, node_addr, info_addr) = (this.addr(), node.addr(), info.addr());
    let target = e.mem.i32(node_addr + 0x40);
    if target > 0 && e.mem.u8(info_addr + 4) == 0 {
        let saved = e.mem.u32(this_addr + 0x10);
        let table = e.mem.u32(this_addr + 0x14);
        let records = e.mem.u32(table + 0x10);
        let record = records.wrapping_add((target as u32).wrapping_mul(8));
        let capacity = e.mem.u32(record + 4);
        e.with_stack(0x20, |e, temporary| {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_65f0, crate::havok::methods::hkp_mopp_code_generator_constructor(e, crate::word_as(temporary), crate::word_as(capacity)));
            e.mem.set_u32(this_addr + 0x10, temporary.addr());
            e.with_stack(0xc, |e, terminals| {
                e.mem.set_u32(terminals.addr(), 0);
                e.mem.set_u32(terminals.addr() + 4, 0);
                e.mem.set_u32(terminals.addr() + 8, 0x8000_0000);
                e.mem.set_u8(info_addr + 4, 1);
                typed_call!(crate::havok::FAMILY, 0x00e0_8a60, crate::havok::data_objects::hkp_mopp_default_assembler_assemble_sub_node_into_chunks(e, this, node, second, info, target, terminals));
                if terminal_embedder(e, this_addr) != 0 {
                    let used = generator_used(e, this_addr).wrapping_add(5);
                    let aligned = (used.wrapping_neg() & 3).wrapping_add(used);
                    let count = e.mem.i32(terminals.addr() + 4);
                    typed_call!(crate::havok::FAMILY, 0x00e0_6c40, crate::havok::data_objects::hkp_mopp_default_assembler_add_data_offset(e, this, aligned as i32, count));
                }
                let allocator = assembler_router_allocator(e);
                let object = e.vcall(allocator, 4, &args![0x20u32]).u32();
                e.mem.set_u16(object + 4, 0x20);
                let capacity = e.mem.u32(record + 4);
                let generator = engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_65f0, crate::havok::methods::hkp_mopp_code_generator_constructor(e, crate::word_as(object), crate::word_as(capacity))).addr();
                e.mem.set_u32(record, generator);
                let source = e.mem.u32(this_addr + 0x10);
                let assembler = e.mem.u32(this_addr + 0x14);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_8380, crate::havok::allocator_tables::copy_code_and_embed_terminals(e, crate::word_as(Ptr::<()>::new(generator)), crate::word_as(Ptr::<()>::new(assembler)), crate::word_as(Ptr::<()>::new(source)), crate::word_as(terminals)));
                let source = e.mem.u32(this_addr + 0x10);
                e.mem.set_u32(source + 0x18, 0);
                array_release(e, terminals.addr());
            });
            engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_6650, crate::havok::methods::hkp_mopp_code_generator_destructor(e, crate::word_as(temporary)));
        });
        e.mem.set_u32(this_addr + 0x10, saved);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_8470,
            crate::havok::allocator_tables::hkp_mopp_default_assembler_assemble_jump_chunk_command(
                e,
                crate::word_as(this),
                crate::word_as(node)
            )
        );
        return;
    }
    if e.mem.u8(node_addr + 4) != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_7c50,
            crate::havok::operations::hkp_mopp_default_assembler_assemble_cut_and_terminal_command(
                e,
                crate::word_as(this),
                crate::word_as(node),
                crate::word_as(second),
                crate::word_as(info)
            )
        );
        let terminals = e.mem.u32(node_addr + 0x60);
        array_push_word_from(e, list.addr(), terminals + 0x10);
        return;
    }
    e.with_stack(0x14, |e, commands| {
        e.mem.set_u8(commands.addr(), 0);
        e.mem.set_i32(commands.addr() + 4, -1);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_7510, crate::havok::operations::hkp_mopp_default_assembler_init_top_down(e, crate::word_as(this), crate::word_as(node), crate::word_as(second), crate::word_as(info), crate::word_as(commands)));
        for child_offset in [0x74u32, 0x70] {
            let child = Ptr::new(e.mem.u32(node_addr + child_offset));
            e.with_stack(0x48, |e, copy| {
                typed_call!(crate::havok::FAMILY, 0x00e0_95d0, crate::havok::data_objects::hkp_mopp_assembler_node_info_construct(e,
                    copy,
                    info,
                    child,
                    Ptr::new(this_addr + 0x30)));
                typed_call!(crate::havok::FAMILY, 0x00e0_8a60, crate::havok::data_objects::hkp_mopp_default_assembler_assemble_sub_node_into_chunks(e, this, child, info, copy, chunk, list));
            });
        }
        typed_call!(crate::havok::FAMILY, 0x00e0_7ca0, crate::havok::data_objects::hkp_mopp_default_assembler_assemble_non_terminal_command(e, this, node, second, info, commands));
    });
}

// Typed from 00e08cc0
pub fn hkp_mopp_default_assembler_assemble(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    owner: u32,
    command_limit: i32,
) {
    let this_addr = this.addr();
    let node_addr = node.addr();
    e.mem.set_u32(this_addr + 0xc, owner);
    e.mem.set_i32(this_addr + 0x24, command_limit);
    e.mem.set_u32(this_addr + 0x28, 0);
    e.vcall(this_addr, 0x18, &args![node, this_addr + 0x30]);
    if node_addr == 0 {
        return;
    }
    let bits = significant_bits(e.mem.u32(node_addr + 0x28));
    e.mem.set_i32(this_addr + 0x18, bits);
    e.mem.set_i32(this_addr + 0x1c, bits >> 1);
    let step = e.mem.i32(this_addr + 0x70);
    let range = (bits / step)
        .wrapping_add(2)
        .wrapping_mul(step)
        .wrapping_sub(1);
    e.mem.set_i32(this_addr + 0x18, range);
    let origin = Ptr::new(this_addr + 0x30);
    e.with_stack(0x184, |e, frame| {
        let at = |offset: u32| Ptr::new(frame.addr() + offset);
        let (info_a, info_b, info_c, info_d) = (at(0x20), at(0x68), at(0x130), at(0xe8));
        build_root_info(e, info_a, node, origin);
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_95d0,
            crate::havok::data_objects::hkp_mopp_assembler_node_info_construct(
                e, info_b, info_a, node, origin
            )
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_7160,
            crate::havok::data_objects::hkp_mopp_default_assembler_pre_calc_scale(
                e, this, node, info_a, info_b
            )
        );
        build_root_info(e, info_b, node, origin);
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_95d0,
            crate::havok::data_objects::hkp_mopp_assembler_node_info_construct(
                e, info_c, info_b, node, origin
            )
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_7da0,
            crate::havok::data_objects::hkp_mopp_default_assembler_pre_calc_cut_positions(
                e, this, node, info_b, info_c
            )
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_95d0,
            crate::havok::data_objects::hkp_mopp_assembler_node_info_construct(
                e, info_d, info_a, node, origin
            )
        );
        if e.mem.u32(this_addr + 0x14) == 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00e0_8040,
                crate::havok::data_objects::hkp_mopp_default_assembler_assemblesub_node(
                    e, this, node, info_a, info_d
                )
            );
            return;
        }
        e.mem.set_u32(node_addr + 0x40, 0);
        let table = e.mem.u32(this_addr + 0x14);
        array_push_slot(e, table + 0x10);
        let saved = e.mem.u32(this_addr + 0x10);
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_95d0,
            crate::havok::data_objects::hkp_mopp_assembler_node_info_construct(
                e, info_b, info_a, node, origin
            )
        );
        let list = at(0x10);
        let temporary = at(0xc8);
        e.mem.set_u32(list.addr(), 0);
        e.mem.set_u32(list.addr() + 4, 0);
        e.mem.set_u32(list.addr() + 8, 0x8000_0000);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_65f0,
            crate::havok::methods::hkp_mopp_code_generator_constructor(
                e,
                crate::word_as(temporary),
                0x10_0000u32
            )
        );
        e.mem.set_u32(this_addr + 0x10, temporary.addr());
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_84f0,
            crate::havok::data_objects::hkp_mopp_default_assembler_calc_chunk_points(
                e, this, node, info_a, info_b, list
            )
        );
        let chunk = e.mem.u32(node_addr + 0x40);
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_8240,
            crate::havok::data_objects::hkp_mopp_default_assembler_calc_terminal_ids_for_chunks(
                e, this, node, chunk, 0
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_6650,
            crate::havok::methods::hkp_mopp_code_generator_destructor(e, crate::word_as(temporary))
        );
        array_release(e, list.addr());
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_65f0,
            crate::havok::methods::hkp_mopp_code_generator_constructor(
                e,
                crate::word_as(temporary),
                0x10_0000u32
            )
        );
        e.mem.set_u32(this_addr + 0x10, temporary.addr());
        let chunk = e.mem.i32(node_addr + 0x40);
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_8a60,
            crate::havok::data_objects::hkp_mopp_default_assembler_assemble_sub_node_into_chunks(
                e, this, node, info_a, info_d, chunk, list
            )
        );
        if terminal_embedder(e, this_addr) != 0 {
            let used = generator_used(e, this_addr).wrapping_add(5);
            let aligned = (used.wrapping_neg() & 3).wrapping_add(used);
            let count = e.mem.i32(list.addr() + 4);
            typed_call!(
                crate::havok::FAMILY,
                0x00e0_6c40,
                crate::havok::data_objects::hkp_mopp_default_assembler_add_data_offset(
                    e,
                    this,
                    aligned as i32,
                    count
                )
            );
        }
        let assembler = e.mem.u32(this_addr + 0x14);
        e.mem.set_u32(this_addr + 0x10, saved);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_8380,
            crate::havok::allocator_tables::copy_code_and_embed_terminals(
                e,
                crate::word_as(Ptr::<()>::new(saved)),
                crate::word_as(Ptr::<()>::new(assembler)),
                crate::word_as(temporary),
                crate::word_as(list)
            )
        );
        let table = e.mem.u32(this_addr + 0x14);
        let records = e.mem.u32(table + 0x10);
        let record = records.wrapping_add(e.mem.u32(node_addr + 0x40).wrapping_mul(8));
        let generator = e.mem.u32(this_addr + 0x10);
        e.mem.set_u32(record, generator);
        e.call(ASSEMBLER_ADD_REFERENCE, &args![generator]);
        let generator = e.mem.u32(this_addr + 0x10);
        let used = e.mem.u32(generator + 0xc);
        e.mem.set_u32(record + 4, used);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_6650,
            crate::havok::methods::hkp_mopp_code_generator_destructor(e, crate::word_as(temporary))
        );
        array_release(e, list.addr());
    });
}

// Typed from 00e090c0
pub fn initialize_plane_set(
    e: &mut Engine,
    this: Ptr,
    settings: Ptr,
    generator: u32,
    third: u32,
) -> Ptr {
    let this_addr = this.addr();
    e.mem.set_u16(this_addr + 6, 1);
    e.mem.set_u32(this_addr, ASSEMBLER_VTABLE);
    e.mem.set_u32(this_addr + 0x40, 0);
    e.mem.set_u32(this_addr + 0x44, 0);
    e.mem.set_u32(this_addr + 0x48, 0x8000_0000);
    let allocator = assembler_router_allocator(e);
    let (block, granted) = e.with_stack(4, |e, size| {
        e.mem.set_u32(size.addr(), 0x1a0);
        let block = e.vcall(allocator, 0xc, &args![size]).u32();
        (block, e.mem.i32(size.addr()))
    });
    let count = granted.wrapping_add((granted >> 31) & 0x1f) >> 5;
    let flags = if count == 0 {
        0x8000_0000
    } else {
        count as u32
    };
    e.mem.set_u32(this_addr + 0x40, block);
    e.mem.set_i32(this_addr + 0x44, count);
    e.mem.set_u32(this_addr + 0x48, flags);
    let float_a = e.mem.u32(PLANE_FIFTH);
    let half = e.mem.u32(PLANE_HALF);
    let float_b = e.mem.u32(PLANE_TWENTIETH);
    let zero = e.mem.u32(SPLIT_LANE_FILL);
    let one = e.mem.u32(PLANE_ONE);
    let negative_one = e.mem.u32(PLANE_NEGATIVE_ONE);
    let quarter = e.mem.u32(PLANE_QUARTER);
    let three_tenths = e.mem.u32(PLANE_THREE_TENTHS);
    let small = e.mem.u32(PLANE_VALUE_32);
    let large = e.mem.u32(PLANE_VALUE_34);
    let three = e.mem.u32(PLANE_THREE);
    e.mem.set_u32(this_addr + 0x50, x87_quiet_bits(half));
    e.mem.set_u32(this_addr + 0x54, x87_quiet_bits(float_a));
    e.mem.set_u32(this_addr + 0x58, 1.0f32.to_bits());
    e.mem.set_u32(this_addr + 0x70, 5);
    store_lanes(e, this_addr + 0x60, [float_a, float_a, float_b, zero]);
    e.mem.set_u8(this_addr + 0x74, 1);
    let lane = |direction: i8| match direction {
        0 => zero,
        1 => one,
        _ => negative_one,
    };
    for (offset, [x, y, z]) in PLANE_DIRECTIONS {
        store_lanes(e, block + offset, [lane(x), lane(y), lane(z), zero]);
    }
    let extras = [
        (0x010u32, 0u32),
        (0x030, 0),
        (0x050, 0),
        (0x070, x87_quiet_bits(float_a)),
        (0x090, x87_quiet_bits(float_a)),
        (0x0b0, x87_quiet_bits(float_a)),
        (0x0d0, x87_quiet_bits(quarter)),
        (0x0f0, x87_quiet_bits(quarter)),
        (0x110, x87_quiet_bits(quarter)),
        (0x130, x87_quiet_bits(three_tenths)),
        (0x150, x87_quiet_bits(small)),
        (0x170, x87_quiet_bits(small)),
        (0x190, x87_quiet_bits(large)),
    ];
    for (offset, bits) in extras {
        e.mem.set_u32(block + offset, bits);
    }
    for index in 0..13u32 {
        let at = block + 0x20 * index;
        let direction = load_lanes(e, at);
        let squares = lanes_op(direction, direction, mul);
        let length = lane_sum(squares);
        let estimate = rsqrt_estimate(f32::from_bits(length)).to_bits();
        let scaled = sse(sse(length, estimate, mul), estimate, mul);
        let correction = sse(three, scaled, sub);
        let factor = sse(sse(half, estimate, mul), correction, mul);
        let factor = if f32::from_bits(length) == 0.0 {
            0
        } else {
            factor
        };
        store_lanes(e, at, lanes_op([factor; 4], direction, mul));
        e.mem.set_u32(at + 0x14, index);
    }
    {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_7d60,
            crate::havok::geometry_vectors::hkpmoppdefaultassembler_initialize_count(
                e,
                crate::word_as(this),
                crate::word_as(settings)
            )
        );
    };
    e.mem.set_u32(this_addr + 8, third);
    e.mem.set_u32(this_addr + 0x10, generator);
    e.mem.set_u32(this_addr + 0xc, 0);
    this
}

// Typed from 00e09540
pub fn hkp_mopp_assembler_node_info_calc_max_extents_significant_bits(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let mut widest = e.mem.i32(this + 0x10).wrapping_sub(e.mem.i32(this + 0xc));
    let second = e.mem.i32(this + 0x18).wrapping_sub(e.mem.i32(this + 0x14));
    if widest <= second {
        widest = second;
    }
    let third = e.mem.i32(this + 0x20).wrapping_sub(e.mem.i32(this + 0x1c));
    if widest <= third {
        widest = third;
    }
    let bits = significant_bits(widest as u32);
    let rounded = 1u32
        .wrapping_shl(bits.wrapping_sub(4) as u32)
        .wrapping_add(widest as u32);
    e.mem.set_i32(this + 8, significant_bits(rounded).min(0x18));
}

// Typed from 00e095d0
pub fn hkp_mopp_assembler_node_info_construct(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
    second: Ptr,
    third: Ptr,
) -> Ptr {
    for word in 0..0x12u32 {
        let value = e.mem.u32(source.addr() + 4 * word);
        e.mem.set_u32(this.addr() + 4 * word, value);
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00e0_66f0,
        crate::havok::data_objects::hkp_mopp_assembler_node_info_update_offset_and_spread(
            e, this, second
        )
    );
    {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_94a0,
            crate::havok::allocator_tables::hkp_mopp_assembler_node_info_update_extents(
                e,
                crate::word_as(this),
                crate::word_as(second),
                crate::word_as(third)
            )
        );
    };
    let depth = e.mem.u32(source.addr()).wrapping_add(1);
    e.mem.set_u32(this.addr(), depth);
    e.mem.set_u8(this.addr() + 4, 0);
    typed_call!(
        crate::havok::FAMILY,
        0x00e0_9540,
        crate::havok::data_objects::hkp_mopp_assembler_node_info_calc_max_extents_significant_bits(
            e, this
        )
    );
    this
}

// Typed from 00e0c1c0
pub fn draw_glyph(e: &mut Engine, glyph: u32, width: u32, image: u32) {
    let rows = e.mem.u32(GLYPH_TABLE.wrapping_add(glyph.wrapping_mul(4)));
    let base = rows.wrapping_add(0x18);
    let stride = width.wrapping_mul(4);
    for shift in (0..0x20u32).step_by(4) {
        let mut pixel = image.wrapping_add(shift);
        let mut row = base;
        for _ in 0..7 {
            let word = e.mem.u32(row) << shift;
            if word & 0xf000_0000 != 0 {
                e.mem.set_u32(pixel, 0xff00_0000);
            }
            row = row.wrapping_sub(4);
            pixel = pixel.wrapping_add(stride);
        }
    }
}

// Typed from 00e0c210
pub fn draw_number(e: &mut Engine, image: u32, number: i32, width: u32) {
    let mut divisor = 1000i32;
    let mut at = image;
    loop {
        let digit = (number / divisor) % 10;
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_c1c0,
            crate::havok::data_objects::draw_glyph(e, digit as u32, width, at)
        );
        divisor /= 10;
        at = at.wrapping_add(0x1c);
        if divisor < 1 {
            break;
        }
    }
}

// Typed from 00e0c350
pub fn resolve_stream_strings(e: &mut Engine, begin: u32, end: u32, map: u32, swap: u8) {
    let swap = swap != 0;
    let mut at = begin;
    while at < end {
        let word = e.mem.u32(at);
        if !swap {
            if word < 10 {
                at = at.wrapping_add(4);
                continue;
            }
        } else {
            let swapped = byte_swapped(word);
            if swapped < 10 {
                e.mem.set_u32(at, swapped);
                at = at.wrapping_add(4);
                continue;
            }
        }
        let found = e.with_stack(4, |e, out| {
            let status = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_1980,
                crate::havok::components::hk_map_base_u32_get(
                    e,
                    crate::word_as(map),
                    crate::word_as(word),
                    crate::word_as(out)
                )
            );
            (status, e.mem.u32(out.addr()))
        });
        if found.0 != 0 {
            return;
        }
        e.mem.set_u32(at, found.1);
        let tag = e.mem.u8(found.1);
        let index = i32::from(tag as i8).wrapping_sub(0x45);
        if index as u32 > 0x2b {
            return;
        }
        let class = match tag {
            b'E' | b'S' | b'T' | b'l' => 0,
            b'F' | b'N' | b'P' | b'p' => 1,
            b'L' => 2,
            b'M' => 3,
            b'O' => 4,
            _ => 5,
        };
        match class {
            0 => {
                let base = at;
                at = at.wrapping_add(0xc);
                if swap {
                    let first = e.mem.u32(base + 4);
                    e.mem.set_u32(base + 4, byte_swapped(first));
                    let second = e.mem.u32(base + 8);
                    e.mem.set_u32(base + 8, byte_swapped(second));
                }
            }
            1 => at = at.wrapping_add(4),
            2 | 4 => {
                let base = at;
                at = at.wrapping_add(0x10);
                let key = e.mem.u32(base + 0xc);
                let found = e.with_stack(4, |e, out| {
                    let status = engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00cb_1980,
                        crate::havok::components::hk_map_base_u32_get(
                            e,
                            crate::word_as(map),
                            crate::word_as(key),
                            crate::word_as(out)
                        )
                    );
                    (status, e.mem.u32(out.addr()))
                });
                if found.0 == 0 {
                    e.mem.set_u32(base + 0xc, found.1);
                }
                if swap {
                    let first = e.mem.u32(base + 4);
                    e.mem.set_u32(base + 4, byte_swapped(first));
                    let second = e.mem.u32(base + 8);
                    e.mem.set_u32(base + 8, byte_swapped(second));
                }
            }
            3 => {
                let base = at;
                at = at.wrapping_add(8);
                if swap {
                    let value = x87_quiet_bits(e.mem.u32(base + 4));
                    let swapped = x87_quiet_bits(byte_swapped(value));
                    e.mem.set_u32(base + 4, swapped);
                }
            }
            _ => return,
        }
    }
}

// Typed from 00e0c5e0
pub fn hk_monitor_stream_analyzer_node_set_timers(
    e: &mut Engine,
    this: Ptr,
    command: Ptr,
    begin: Ptr,
    end: Ptr,
) {
    let (node, command, begin, end) = (this.addr(), command.addr(), begin.addr(), end.addr());
    for (word, rate) in [(4u32, 0x10u32), (8, 0x14)] {
        let index = e.mem.u32(command + word);
        if index <= 7 {
            let difference = e.mem.u32(end + word).wrapping_sub(e.mem.u32(begin + word));
            let elapsed = fild_unsigned(e, difference);
            let scaled = x87_mul(elapsed, x87_m32(e.mem.u32(command + rate)));
            let total = x87_add(scaled, x87_m32(e.mem.u32(node + 4 * index)));
            e.mem.set_u32(node + 4 * index, x87_store32(total));
            let count = e.mem.u16(node + COUNTS + 2 * index);
            e.mem
                .set_u16(node + COUNTS + 2 * index, count.wrapping_add(1));
        }
    }
    let (source, rate) = match e.mem.u32(command + 0xc) {
        0 => (begin + 4, 0x10),
        1 => (begin + 8, 0x14),
        _ => return,
    };
    let word = e.mem.u32(source);
    let mut value = f64::from(word as i32);
    if (word as i32) < 0 {
        value = x87_add(value, e.mem.f64(TWO_POW_32_DOUBLE));
    }
    let product = x87_mul(x87_load32(e.mem.u32(command + rate)), value);
    e.mem.set_f64(node + START_TIME, product);
}

// Typed from 00e0c700
pub fn scale_node_value(e: &mut Engine, node: Ptr, index: u32, scale: f32) {
    let node = node.addr();
    let product = x87_mul(
        x87_load32(e.mem.u32(node + 4 * index)),
        x87_m32(scale.to_bits()),
    );
    e.mem.set_u32(node + 4 * index, x87_store32(product));
    e.mem.set_u16(node + COUNTS + 2 * index, 0);
    let mut at = 0u32;
    while (at as i32) < child_count(e, node) {
        let child = child_at(e, node, at);
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_c700,
            crate::havok::data_objects::scale_node_value(
                e,
                Ptr::new(child),
                index,
                x87_quiet(scale)
            )
        );
        at += 1;
    }
}

// Typed from 00e0c860
pub fn hk_monitor_stream_analyzer_find_max_timer_name_indent(
    e: &mut Engine,
    node: Ptr,
    depth: u32,
    width: u32,
    only_open: u8,
) -> i32 {
    let node = node.addr();
    let name = e.mem.u32(node + NODE_NAME);
    let length = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_10d0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_len(e,crate::word_as(name)); registers name).u32();
    let mut best = length
        .wrapping_add(depth.wrapping_mul(width))
        .wrapping_add(8) as i32;
    if only_open != 0 && e.mem.u32(node + NODE_FLAGS) & 1 == 0 {
        return best;
    }
    let mut at = 0u32;
    while (at as i32) < child_count(e, node) {
        let child = child_at(e, node, at);
        let answer = typed_call!(
            crate::havok::FAMILY,
            0x00e0_c860,
            crate::havok::data_objects::hk_monitor_stream_analyzer_find_max_timer_name_indent(
                e,
                Ptr::new(child),
                depth.wrapping_add(1),
                width,
                only_open
            )
        );
        if answer > best {
            best = answer;
        }
        at += 1;
    }
    best
}

// Typed from 00e0c8e0
pub fn hk_write_rec(e: &mut Engine, stream: u32, node: Ptr, depth: u32, scale: f32) {
    let node = node.addr();
    if depth != 0 {
        if (depth as i32) > 1 {
            for _ in 0..depth - 1 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cc_0410,
                    crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
                        e, &args![stream, 0x0109_e324u32]
                    ); registers stream, 0x0109_e324u32
                );
            }
        }
        let (count, used) = count_summary(e, node);
        let name = e.mem.u32(node + NODE_NAME);
        e.with_stack(0x134, |e, buffer| {
            let buffer = buffer.addr();
            e.call(
                SNPRINTF,
                &args![buffer, 0xc8u32, 0x0108_03c0u32, name, count],
            );
            if (count as i32) <= 1 {
                e.call(SNPRINTF, &args![buffer, 0xc8u32, 0x0101_9f08u32, name]);
            } else if x87_load32(scale.to_bits()) == 1.0 {
                e.call(
                    SNPRINTF,
                    &args![buffer, 0xc8u32, 0x010e_a678u32, name, count],
                );
            } else {
                let shown = x87_mul(x87_load32(scale.to_bits()), f64::from(count as i32));
                e.call(
                    SNPRINTF,
                    &args![buffer, 0xc8u32, 0x010e_a6b4u32, name, shown],
                );
            }
            engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, 0x010e_a6acu32, buffer]
        ); registers stream, 0x010e_a6acu32, buffer
    );
            for _ in 0..3 {
                engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, 0x0109_e324u32]
        ); registers stream, 0x0109_e324u32
    );
            }
            if (used as i32) <= 0 {
                engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, 0x010e_a6a0u32, 0.0f64]
        ); registers stream, 0x010e_a6a0u32, 0.0f64
    );
            } else {
                let mut remaining = used as i32;
                for slot in 0..8u32 {
                    let slot_count = u32::from(e.mem.u16(node + COUNTS + 2 * slot));
                    if slot_count == 0 {
                        continue;
                    }
                    let mut value = x87_store32(x87_mul(
                        x87_load32(e.mem.u32(node + 4 * slot)),
                        x87_m32(scale.to_bits()),
                    ));
                    if (slot_count as i32) < (count as i32) {
                        let ratio = x87_div(f64::from(count as i32), f64::from(slot_count as i32));
                        value = x87_store32(x87_mul(ratio, x87_m32(value)));
                    }
                    remaining -= 1;
                    let format = if remaining == 0 {
                        0x010e_a6a0u32
                    } else {
                        0x010e_a660u32
                    };
                    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, format, x87_load32(value)]
        ); registers stream, format, x87_load32(value)
    );
                }
            }
        });
    }
    let mut at = 0u32;
    while (at as i32) < child_count(e, node) {
        let child = child_at(e, node, at);
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_c8e0,
            crate::havok::data_objects::hk_write_rec(
                e,
                stream,
                Ptr::new(child),
                depth.wrapping_add(1),
                x87_quiet(scale)
            )
        );
        at += 1;
    }
}

// Typed from 00e0cc40
pub fn find_running_node(e: &mut Engine, fallback: u32, start: u32, time: f64, index: u32) -> u32 {
    let mut candidate = start;
    let mut keep = false;
    if start != 0 {
        let value = x87_add(
            x87_load32(e.mem.u32(start + 4 * index)),
            e.mem.f64(start + START_TIME),
        );
        keep = value >= time;
    }
    if !keep {
        candidate = fallback;
    }
    while candidate != 0 {
        let deeper = typed_call!(
            crate::havok::FAMILY,
            0x00e1_0820,
            crate::havok::data_objects::find_running_child(e, candidate, quiet_f64(time), index)
        );
        if deeper == 0 {
            break;
        }
        candidate = deeper;
    }
    candidate
}

// Typed from 00e0ce00
pub fn append_thread_frame(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    begin: u32,
    end: u32,
    frame: Ptr,
) -> Ptr {
    let this = this.addr();
    let size = end.wrapping_sub(begin);
    let room = (e.mem.u32(this + 0x14) & CAPACITY_MASK).wrapping_sub(e.mem.u32(this + 0x10));
    if (room as i32) < size as i32 {
        e.mem.set_u8(out.addr(), 0);
        return out;
    }
    let allocator = heap_allocator(e);
    let frames = e
        .mem
        .u32(this)
        .wrapping_add(e.mem.u32(frame.addr() + 0x18).wrapping_mul(12));
    reserve_one_more(e, allocator, frames, 0x24);
    let slot = e
        .mem
        .u32(frames)
        .wrapping_add(e.mem.u32(frames + 4).wrapping_mul(0x24));
    if slot != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_c320,
            crate::havok::methods::hk_monitor_stream_frame_info_hk_monitor_stream_frame_info(
                e,
                crate::word_as(Ptr::<()>::new(slot))
            )
        );
    }
    let count = e.mem.u32(frames + 4);
    let slot = e.mem.u32(frames).wrapping_add(count.wrapping_mul(0x24));
    e.mem.set_u32(frames + 4, count.wrapping_add(1));
    for word in 0..9u32 {
        let value = e.mem.u32(frame.addr() + 4 * word);
        e.mem.set_u32(slot + 4 * word, value);
    }
    let used = e.mem.u32(this + 0x10);
    e.mem.set_u32(slot + 0x1c, used);
    e.mem.set_u32(slot + 0x20, used.wrapping_add(size));
    let used = e.mem.u32(this + 0x10);
    e.mem.set_u32(this + 0x10, used.wrapping_add(size));
    let buffer = e.mem.u32(this + 0xc);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cb_1260,
        crate::dispatch::forward::hk_string_mem_cpy(
            e,
            crate::word_as(buffer.wrapping_add(used)),
            crate::word_as(begin),
            crate::word_as(size)
        )
    );
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00e0cec0
pub fn output_stats_for_frame(
    e: &mut Engine,
    count: u32,
    root: u32,
    array: u32,
    time: f32,
    step: f32,
    index: u32,
) {
    let first = child_at(e, root, 0);
    let last_at = (e.mem.i32(root + CHILDREN + 4).wrapping_sub(1)) as u32;
    let last = child_at(e, root, last_at);
    let time_loaded = x87_load32(time.to_bits());
    let limit = x87_sub(e.mem.f64(first + START_TIME), time_loaded);
    let mut count = count as i32;
    let mut cursor = 0.0f64;
    if count != 0 {
        while cursor < limit {
            cursor = x87_add(cursor, x87_m32(step.to_bits()));
            let allocator = heap_allocator(e);
            push_word(e, allocator, array, 0);
            count -= 1;
            if count == 0 {
                break;
            }
        }
    }
    let end = x87_add(
        x87_load32(e.mem.u32(last + 4 * index)),
        e.mem.f64(last + START_TIME),
    );
    let time_loaded = x87_load32(time.to_bits());
    let limit_end = x87_sub(end, time_loaded);
    let first_start = e.mem.f64(first + START_TIME);
    e.mem.set_f64(root + START_TIME, first_start);
    let shifted = x87_sub(x87_add(time_loaded, limit_end), first_start);
    let stored = x87_store32(x87_add(shifted, e.mem.f64(ONE_DOUBLE)));
    e.mem.set_u32(root + 4 * index, stored);
    if count == 0 {
        return;
    }
    let mut previous = 0u32;
    while limit_end > cursor {
        let query = x87_add(cursor, x87_m32(time.to_bits()));
        let node = typed_call!(
            crate::havok::FAMILY,
            0x00e0_cc40,
            crate::havok::data_objects::find_running_node(e, root, previous, query, index)
        );
        previous = node;
        if node != 0 {
            let allocator = heap_allocator(e);
            push_word(e, allocator, array, node);
        }
        count -= 1;
        cursor = x87_add(x87_load32(step.to_bits()), cursor);
        if count == 0 {
            break;
        }
    }
}

// Typed from 00e0d180
pub fn merge_child_values(
    e: &mut Engine,
    dest: u32,
    source: u32,
    dest_index: i32,
    source_index: u32,
    scale: f32,
) {
    let dest_index = dest_index.min(6) as u32;
    if child_count(e, source) <= 0 {
        return;
    }
    let one_minus = x87_sub(1.0, x87_load32(scale.to_bits()));
    e.with_stack(4, |e, hint| {
        e.mem.set_u32(hint.addr(), 0);
        let mut at = 0u32;
        loop {
            let child = child_at(e, source, at);
            let name = e.mem.u32(child + NODE_NAME);
            let found = {
                let parameters = args![dest, name, hint];
                engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_c690, crate::havok::monitor_analysis::hkmonitorstreamanalyzer_dispatch::the_child_search_tries_the_hint_first_and_then_every_child(e, crate::word_as(parameters[0]), crate::word_as(parameters[1]), crate::word_as(parameters[2])); registers parameters[0], parameters[1], parameters[2]).bool()
            };
            let index = e.mem.u32(hint.addr());
            let target = if found {
                child_at(e, dest, index)
            } else {
                let kind = e.mem.u32(child + NODE_KIND);
                let name = e.mem.u32(child + NODE_NAME);
                allocate_node(e, dest, name, kind)
            };
            let value = x87_mul(x87_load32(e.mem.u32(child + 4 * source_index)), one_minus);
            let sum = x87_add(value, x87_m32(e.mem.u32(target + 4 * dest_index)));
            let count = e.mem.u16(child + COUNTS + 2 * source_index);
            e.mem.set_u32(target + 4 * dest_index, x87_store32(sum));
            e.mem.set_u16(target + COUNTS + 2 * dest_index, count);
            typed_call!(
                crate::havok::FAMILY,
                0x00e0_d180,
                crate::havok::data_objects::merge_child_values(
                    e,
                    target,
                    child,
                    dest_index as i32,
                    source_index,
                    x87_quiet(scale)
                )
            );
            let children = child_count(e, source);
            if (index as i32) < children - 1 {
                e.mem.set_u32(hint.addr(), index.wrapping_add(1));
            }
            at += 1;
            if (at as i32) >= children {
                break;
            }
        }
    });
}

// Typed from 00e0d2c0
pub fn hk_monitor_stream_analyzer_show_combined_thread_summary_rec(
    e: &mut Engine,
    stream: u32,
    node: u32,
    depth: i32,
    threads: i32,
    spus: i32,
    config: u32,
) {
    e.with_stack(0x2c, |e, block| {
        let block = block.addr();
        let (monitor_text, array) = (block + 0x14, block + 0x20);
        open_text(e, monitor_text, array);
        let columns = threads.wrapping_add(spus);
        let marks = e.mem.u8(config + 0x10) != 0;
        if depth != 0 {
            if marks {
                let mark = if e.mem.u32(config + 0x14) == node {
                    u32::from(e.mem.u8(config + 0x18))
                } else {
                    0x20
                };
                put_char(e, monitor_text, mark);
            }
            let indent = e.mem.i32(config + 8).wrapping_mul(depth.wrapping_sub(1));
            put_spaces(e, monitor_text, indent);
            if marks {
                let mark = if e.mem.i32(node + CHILDREN + 4) < 1 {
                    0x20
                } else if e.mem.u8(node + NODE_FLAGS) & 1 == 0 {
                    u32::from(e.mem.u8(config + 0x18))
                } else {
                    u32::from(e.mem.u8(config + 0x19))
                };
                put_char(e, monitor_text, mark);
            }
            let mut total = 0u32;
            for slot in 0..columns.max(0) as u32 {
                total = total.wrapping_add(u32::from(e.mem.u16(node + COUNTS + 2 * slot)));
            }
            let name = e.mem.u32(node + NODE_NAME);
            engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![monitor_text, 0x010e_a6ccu32, name, total]
        ); registers monitor_text, 0x010e_a6ccu32, name, total
    );
            let (mut sum_threads, mut sum_spus) = (0u32, 0u32);
            let (mut count_threads, mut count_spus) = (0u32, 0u32);
            let base_column = e.mem.i32(config + 0xc).wrapping_mul(depth.wrapping_sub(1));
            let mut index = 0i32;
            while index < columns {
                let column = base_column.wrapping_add(e.mem.i32(config + 4).wrapping_mul(index));
                column_gap(e, monitor_text, array, config, column);
                let slot = index as u32;
                let count = u32::from(e.mem.u16(node + COUNTS + 2 * slot));
                let shown = x87_load32(e.mem.u32(node + 4 * slot));
                engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![monitor_text, 0x010e_a6c0u32, shown, count]
        ); registers monitor_text, 0x010e_a6c0u32, shown, count
    );
                let value = x87_load32(e.mem.u32(node + 4 * slot));
                if index < threads {
                    sum_threads = x87_store32(x87_add(value, x87_m32(sum_threads)));
                    count_threads = count_threads.wrapping_add(count);
                } else {
                    sum_spus = x87_store32(x87_add(value, x87_m32(sum_spus)));
                    count_spus = count_spus.wrapping_add(count);
                }
                index += 1;
            }
            let mut next = columns;
            if threads > 1 {
                let column = base_column.wrapping_add(e.mem.i32(config + 4).wrapping_mul(next));
                column_gap(e, monitor_text, array, config, column);
                next = next.wrapping_add(1);
                let average = x87_div(x87_load32(sum_threads), f64::from(threads));
                engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![monitor_text, 0x010e_a6c0u32, average, count_threads]
        ); registers monitor_text, 0x010e_a6c0u32, average, count_threads
    );
            }
            if spus > 1 {
                let column = base_column.wrapping_add(e.mem.i32(config + 4).wrapping_mul(next));
                column_gap(e, monitor_text, array, config, column);
                let average = x87_div(x87_load32(sum_spus), f64::from(spus));
                engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![monitor_text, 0x010e_a6c0u32, average, count_spus]
        ); registers monitor_text, 0x010e_a6c0u32, average, count_spus
    );
            }
            let data = e.mem.u32(array);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_01c0, crate::havok::operations::hkostream_query_offset(e, crate::word_as(stream), crate::word_as(data)));
            put_char(e, stream, 0xa);
        }
        if !marks || e.mem.u8(node + NODE_FLAGS) & 1 != 0 {
            let mut index = 0u32;
            while (index as i32) < child_count(e, node) {
                let child = child_at(e, node, index);
                typed_call!(crate::havok::FAMILY, 0x00e0_d2c0, crate::havok::data_objects::hk_monitor_stream_analyzer_show_combined_thread_summary_rec(e,
                    stream,
                    child,
                    depth.wrapping_add(1),
                    threads,
                    spus,
                    config));
                index += 1;
            }
        }
        close_text(e, monitor_text, array);
    });
}

// Typed from 00e0d640
pub fn hk_monitor_stream_analyzer_show_combined_thread_summary_for_single_frame(
    e: &mut Engine,
    node: u32,
    threads: i32,
    spus: i32,
    stream: u32,
    config: u32,
) {
    let width = e.mem.u32(config + 8);
    let only_open = e.mem.u8(config + 0x10);
    let indent = typed_call!(
        crate::havok::FAMILY,
        0x00e0_c860,
        crate::havok::data_objects::hk_monitor_stream_analyzer_find_max_timer_name_indent(
            e,
            Ptr::new(node),
            0,
            width,
            only_open
        )
    );
    e.mem.set_u32(config, indent as u32);
    e.with_stack(0x18, |e, block| {
        let block = block.addr();
        let (monitor_text, array) = (block, block + 0xc);
        open_text(e, monitor_text, array);
        engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![monitor_text, 0x010e_a704u32]
        ); registers monitor_text, 0x010e_a704u32
    );
        if threads > 1 || spus > 0 {
            let width = |e: &Engine| e.mem.i32(config + 4);
            let mut index = 0i32;
            while index < threads {
                let column = width(e).wrapping_mul(index);
                column_gap(e, monitor_text, array, config, column);
                engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![monitor_text, 0x010e_a6f8u32, index as u32]
        ); registers monitor_text, 0x010e_a6f8u32, index as u32
    );
                index += 1;
            }
            let mut index = 0i32;
            while index < spus {
                let column = index.wrapping_add(threads).wrapping_mul(width(e));
                column_gap(e, monitor_text, array, config, column);
                engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![monitor_text, 0x010e_a6f0u32, index as u32]
        ); registers monitor_text, 0x010e_a6f0u32, index as u32
    );
                index += 1;
            }
            let mut next = threads.wrapping_add(spus);
            if threads > 1 {
                let column = width(e).wrapping_mul(next);
                column_gap(e, monitor_text, array, config, column);
                next = next.wrapping_add(1);
                engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![monitor_text, 0x010e_a6e4u32]
        ); registers monitor_text, 0x010e_a6e4u32
    );
            }
            if spus > 1 {
                let column = width(e).wrapping_mul(next);
                column_gap(e, monitor_text, array, config, column);
                engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![monitor_text, 0x010e_a6d8u32]
        ); registers monitor_text, 0x010e_a6d8u32
    );
            }
        }
        let data = e.mem.u32(array);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_01c0,
            crate::havok::operations::hkostream_query_offset(
                e,
                crate::word_as(stream),
                crate::word_as(data)
            )
        );
        engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, 0x0109_5188u32]
        ); registers stream, 0x0109_5188u32
    );
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_d2c0,
            crate::havok::data_objects::hk_monitor_stream_analyzer_show_combined_thread_summary_rec(
                e, stream, node, 0, threads, spus, config
            )
        );
        close_text(e, monitor_text, array);
    });
}

// Typed from 00e0d880
pub fn add_tree_values(e: &mut Engine, dest: u32, source: u32) {
    let mut at = 0u32;
    while (at as i32) < child_count(e, source) {
        let child = child_at(e, source, at);
        let name = e.mem.u32(child + NODE_NAME);
        let mut target = {
            let parameters = args![dest, name, 0];
            engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_cb80, crate::havok::monitor_analysis::hkmonitorstreamanalyzer_dispatch::the_named_child_lookup_can_fall_back_to_the_first_child(e, crate::word_as(parameters[0]), crate::word_as(parameters[1]), crate::word_as(parameters[2])); registers parameters[0], parameters[1], parameters[2]).u32()
        };
        if target == 0 {
            let kind = e.mem.u32(child + NODE_KIND);
            let name = e.mem.u32(child + NODE_NAME);
            target = allocate_node(e, dest, name, kind);
        }
        for slot in 0..8u32 {
            let mine = e.mem.u32(target + 4 * slot);
            let theirs = e.mem.u32(child + 4 * slot);
            let sum = if slot == 0 {
                x87_add(x87_load32(mine), x87_m32(theirs))
            } else {
                x87_add(x87_load32(theirs), x87_m32(mine))
            };
            e.mem.set_u32(target + 4 * slot, x87_store32(sum));
            let count = e.mem.u16(target + COUNTS + 2 * slot);
            let added = e.mem.u16(child + COUNTS + 2 * slot);
            e.mem
                .set_u16(target + COUNTS + 2 * slot, count.wrapping_add(added));
        }
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_d880,
            crate::havok::data_objects::add_tree_values(e, target, child)
        );
        at += 1;
    }
}

// Typed from 00e0da00
#[allow(clippy::too_many_arguments)]
pub fn get_node_sampled_at_tick(
    e: &mut Engine,
    selector: u32,
    frame: u32,
    sample: u32,
    frames: Ptr,
    count: u32,
    total: f32,
    start: f32,
) -> u32 {
    let step = x87_store32(x87_div(
        x87_load32(total.to_bits()),
        f64::from(count as i32),
    ));
    e.with_stack(0xc, |e, array| {
        let local = array.addr();
        e.mem.set_u32(local, 0);
        e.mem.set_u32(local + 4, 0);
        e.mem.set_u32(local + 8, NOT_OWNED);
        let allocator = heap_allocator(e);
        let capacity = e.mem.u32(local + 8) & CAPACITY_MASK;
        if (capacity as i32) < count as i32 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    crate::word_as(allocator),
                    crate::word_as(local),
                    crate::word_as(count),
                    crate::word_as(4u32)
                )
            );
        }
        let roots = e.mem.u32(frames.addr());
        let root = e.mem.u32(roots.wrapping_add(frame.wrapping_mul(4)));
        let mut answer = 0u32;
        if e.mem.i32(root + CHILDREN + 4) > 0 {
            e.mem.set_u32(local + 4, 0);
            let index = if e.mem.u32(selector + 0xc) == 0 {
                e.mem.u32(selector + 4)
            } else {
                e.mem.u32(selector + 8)
            };
            typed_call!(
                crate::havok::FAMILY,
                0x00e0_cec0,
                crate::havok::data_objects::output_stats_for_frame(
                    e,
                    count,
                    root,
                    local,
                    x87_quiet(start),
                    x87_quiet(f32::from_bits(step)),
                    index
                )
            );
            if (sample as i32) < e.mem.i32(local + 4) {
                let data = e.mem.u32(local);
                answer = e.mem.u32(data.wrapping_add(sample.wrapping_mul(4)));
            }
        }
        let allocator = heap_allocator(e);
        let capacity = e.mem.u32(local + 8);
        e.mem.set_u32(local + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(local);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & CAPACITY_MASK).wrapping_mul(4)],
            );
        }
        answer
    })
}

// Typed from 00e0daf0
#[allow(clippy::too_many_arguments)]
pub fn draw_statistics(
    e: &mut Engine,
    selector: u32,
    frame: u32,
    frames: u32,
    out: u32,
    rows: i32,
    names: u32,
    stride: u32,
    width: i32,
    total: f32,
    start: f32,
    colors: u32,
) {
    e.with_stack(0x20, |e, block| {
        let block = block.addr();
        let (map, array, found_in_map, found_in_colors) =
            (block, block + 0xc, block + 0x18, block + 0x1c);
        e.mem.set_u32(map, 0);
        e.mem.set_u32(map + 4, 0);
        e.mem.set_u32(map + 8, 0xffff_ffff);
        let allocator = heap_allocator(e);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1fe0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(e,crate::word_as(map),crate::word_as(allocator),crate::word_as(0u32)));
        let step = x87_store32(x87_div(x87_load32(total.to_bits()), f64::from(width)));
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, NOT_OWNED);
        let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
        if (capacity as i32) < width {
            let allocator = e.mem.u32(router + 0x10);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_08c0, crate::havok::world::reserve(e, crate::word_as(allocator), crate::word_as(array), crate::word_as(width as u32), crate::word_as(4u32)));
        }
        let roots = e.mem.u32(frames);
        let tree = e.mem.u32(roots.wrapping_add(frame.wrapping_mul(4)));
        if e.mem.i32(tree + CHILDREN + 4) > 0 {
            e.mem.set_u32(array + 4, 0);
            let index = if e.mem.u32(selector + 0xc) == 0 {
                e.mem.u32(selector + 4)
            } else {
                e.mem.u32(selector + 8)
            };
            typed_call!(crate::havok::FAMILY, 0x00e0_cec0, crate::havok::data_objects::output_stats_for_frame(e,
                width as u32,
                tree,
                array,
                x87_quiet(start),
                x87_quiet(f32::from_bits(step)),
                index));
            let sampled = e.mem.i32(array + 4);
            let mut column = 0i32;
            while column < sampled && column < width {
                let entry = e.mem.u32(
                    e.mem
                        .u32(array)
                        .wrapping_add((column as u32).wrapping_mul(4)),
                );
                let mut color = 0xffff_ffffu32;
                let mut node = entry;
                while node != 0 {
                    let name = e.mem.u32(node + NODE_NAME);
                    if engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1980, crate::havok::components::hk_map_base_u32_get(e, crate::word_as(map), crate::word_as(name), crate::word_as(found_in_map))) == 0 {
                        color = e.mem.u32(found_in_map);
                        break;
                    }
                    if engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1980, crate::havok::components::hk_map_base_u32_get(e, crate::word_as(colors), crate::word_as(name), crate::word_as(found_in_colors))) == 0 {
                        color = e.mem.u32(found_in_colors);
                    } else {
                        let mut pair = 0u32;
                        let mut matched = false;
                        while (pair as i32) < e.mem.i32(names + 0xc) {
                            let table = e.mem.u32(names + 8);
                            let candidate =
                                e.mem.u32(table.wrapping_add(pair.wrapping_mul(8))) & 0xffff_fffe;
                            if engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fe0, crate::havok::streams_and_strings::hkstring_sdk::hk_string_str_casecmp(e,crate::word_as(candidate),crate::word_as(name)); registers candidate, name).u32() == 0 {
                                color = e.mem.u32(table.wrapping_add(pair.wrapping_mul(8)) + 4);
                                matched = true;
                                break;
                            }
                            pair += 1;
                        }
                        let allocator = heap_allocator(e);
                        if matched {
                            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1870, crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(e,crate::word_as(map),crate::word_as(allocator),crate::word_as(name),crate::word_as(color)));
                            break;
                        }
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1870, crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(e,crate::word_as(colors),crate::word_as(allocator),crate::word_as(name),crate::word_as(color)));
                    }
                    node = e.mem.u32(node + 0x48);
                }
                if rows > 0 {
                    let mut at = out.wrapping_add((column as u32).wrapping_mul(4));
                    for _ in 0..rows {
                        e.mem.set_u32(at, color);
                        at = at.wrapping_add(stride.wrapping_mul(4));
                    }
                }
                column += 1;
            }
        }
        let allocator = heap_allocator(e);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & CAPACITY_MASK).wrapping_mul(4)],
            );
        }
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 8, NOT_OWNED);
        let allocator = heap_allocator(e);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1a90, crate::havok::operations::hk_map_base_u32_clear_and_deallocate(e, crate::word_as(map), crate::word_as(allocator)));
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
    });
}

// Typed from 00e0e0c0
pub fn hk_monitor_stream_analyzer_write_statistics_details_to_texture(
    e: &mut Engine,
    trees: Ptr,
    layout: u32,
    analyzer: Ptr,
    image_out: u32,
    height_out: u32,
    limit_out: u32,
) {
    let (trees, analyzer) = (trees.addr(), analyzer.addr());
    let threads = e.mem.i32(trees + 4);
    if threads < 1 {
        return;
    }
    e.with_stack(0x1c, |e, block| {
        let block = block.addr();
        let (limit, starts, map) = (block, block + 4, block + 0x10);
        e.mem
            .set_u32(limit, x87_store32(x87_load32(e.mem.u32(LIMIT_UNSET))));
        e.mem.set_u32(starts, 0);
        e.mem.set_u32(starts + 4, 0);
        e.mem.set_u32(starts + 8, NOT_OWNED);
        {let parameters=args![trees, layout, analyzer, limit, starts]; engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_dd30, crate::havok::monitor_analysis::hkmonitorstreamanalyzer_monitoring::hk_monitor_stream_analyzer_get_timer_limits(e, crate::word_as(parameters[0]), crate::word_as(parameters[1]), crate::word_as(parameters[2]), crate::word_as(parameters[3]), crate::word_as(parameters[4])); registers parameters[0], parameters[1], parameters[2], parameters[3], parameters[4]);};
        let available = e
            .mem
            .i32(e.mem.u32(analyzer) + 4)
            .wrapping_sub(e.mem.i32(layout));
        let wanted = e.mem.i32(layout + 4);
        let count = if wanted <= available {
            wanted
        } else {
            available
        };
        let strip = e.mem.i32(layout + 0xc).wrapping_add(e.mem.i32(layout + 8));
        let end = e.mem.i32(layout).wrapping_add(count);
        let height = strip
            .wrapping_mul(threads)
            .wrapping_add(e.mem.i32(layout + 0x10))
            .wrapping_mul(count);
        let width = e.mem.i32(layout + 0x14);
        let margin = if count <= 1 { 0 } else { 0x20 };
        let inner = width.wrapping_sub(margin);
        let bytes = width.wrapping_add(1).wrapping_mul(height).wrapping_mul(4) as u32;
        let allocator = heap_allocator(e);
        let image = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5690, crate::havok::methods::hk_memory_router_easy_alloc(e, crate::word_as(allocator), crate::word_as(bytes)));
        e.mem.set_u32(image_out, image);
        e.mem.set_u32(height_out, height as u32);
        let image = e.mem.u32(image_out);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00cb_1280, crate::dispatch::forward::hk_string_mem_set(e, crate::word_as(image), crate::word_as(0u32), crate::word_as(bytes)));
        if limit_out != 0 {
            e.mem
                .set_u32(limit_out, x87_store32(x87_load32(e.mem.u32(limit))));
        }
        e.mem.set_u32(map, 0);
        e.mem.set_u32(map + 4, 0);
        e.mem.set_u32(map + 8, 0xffff_ffff);
        let allocator = heap_allocator(e);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1fe0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(e,crate::word_as(map),crate::word_as(allocator),crate::word_as(0u32)));
        let mut frame = e.mem.i32(layout);
        let mut row = height;
        if frame < end {
            loop {
                row = row.wrapping_sub(e.mem.i32(layout + 0x10));
                if count > 1 {
                    let width = e.mem.i32(layout + 0x14);
                    let image = e.mem.u32(image_out);
                    let at = image.wrapping_add(
                        (row.wrapping_sub(strip).wrapping_mul(width) as u32).wrapping_mul(4),
                    );
                    typed_call!(crate::havok::FAMILY, 0x00e0_c210, crate::havok::data_objects::draw_number(e, at, frame, width as u32));
                }
                let mut thread = 0i32;
                let mut offset = 0u32;
                while thread < threads {
                    let slot = frame.wrapping_sub(e.mem.i32(layout)) as u32;
                    let width = e.mem.i32(layout + 0x14);
                    row = row.wrapping_sub(strip);
                    let start = x87_store32(x87_load32(
                        e.mem
                            .u32(e.mem.u32(starts).wrapping_add(slot.wrapping_mul(4))),
                    ));
                    let names = e.mem.u32(layout + 0x24);
                    let rows = e.mem.i32(layout + 8);
                    let image = e.mem.u32(image_out);
                    let out = image.wrapping_add(
                        (width.wrapping_mul(row).wrapping_add(margin) as u32).wrapping_mul(4),
                    );
                    let total = x87_store32(x87_load32(e.mem.u32(limit)));
                    let tree = e.mem.u32(
                        e.mem
                            .u32(trees)
                            .wrapping_add((thread as u32).wrapping_mul(4)),
                    );
                    let records = e.mem.u32(e.mem.u32(analyzer).wrapping_add(offset));
                    typed_call!(crate::havok::FAMILY, 0x00e0_daf0, crate::havok::data_objects::draw_statistics(e,
                        records,
                        frame as u32,
                        tree + CHILDREN,
                        out,
                        rows,
                        names,
                        width as u32,
                        inner,
                        f32::from_bits(total),
                        f32::from_bits(start),
                        map));
                    offset = offset.wrapping_add(0xc);
                    thread += 1;
                }
                frame = frame.wrapping_add(1);
                if frame >= end {
                    break;
                }
            }
        }
        let limit_value = x87_load32(e.mem.u32(limit));
        let spacing = x87_store32(x87_div(f64::from(inner.wrapping_mul(1000)), limit_value));
        let padding = ftol(e, x87_load32(e.mem.u32(layout + 0x1c)));
        let remainder = padding.wrapping_rem(1000);
        let scaled = x87_mul(f64::from(remainder), e.mem.f64(THOUSANDTH));
        let spacing_value = x87_load32(spacing);
        let shift = ftol(e, x87_mul(scaled, spacing_value));
        if x87_load32(e.mem.u32(TICK_THRESHOLD)) < spacing_value {
            let mut tick = 0i32;
            let mut at = margin.wrapping_sub(shift);
            if at < e.mem.i32(layout + 0x14) {
                loop {
                    if at >= 0 {
                        let mut line = 0i32;
                        while line < height {
                            let width = e.mem.i32(layout + 0x14);
                            let image = e.mem.u32(image_out);
                            let pixel = u32::from_ne_bytes(width.wrapping_mul(line).wrapping_add(at).to_ne_bytes());
                            e.mem
                                .set_u32(image.wrapping_add(pixel.wrapping_mul(4)), 0xff00_00ff);
                            line += 1;
                        }
                    }
                    tick += 1;
                    let after = ftol(e, x87_mul(f64::from(tick), spacing_value));
                    at = after.wrapping_sub(shift).wrapping_add(margin);
                    if at >= e.mem.i32(layout + 0x14) {
                        break;
                    }
                }
            }
        }
        let frame_ticks = ftol(
            e,
            x87_div(f64::from(inner.wrapping_mul(0x411a)), limit_value),
        );
        if frame_ticks > 0 {
            let mut at = margin.wrapping_sub(shift);
            if at < e.mem.i32(layout + 0x14) {
                loop {
                    if at >= 0 {
                        let mut line = 0i32;
                        while line < height {
                            let width = e.mem.i32(layout + 0x14);
                            let image = e.mem.u32(image_out);
                            let pixel = u32::from_ne_bytes(width.wrapping_mul(line).wrapping_add(at).to_ne_bytes());
                            let target = image.wrapping_add(pixel.wrapping_mul(4));
                            e.mem.set_u32(target, 0xff00_ff00);
                            e.mem.set_u32(target.wrapping_add(4), 0xff00_ff00);
                            line += 1;
                        }
                    }
                    at = at.wrapping_add(frame_ticks);
                    if at >= e.mem.i32(layout + 0x14) {
                        break;
                    }
                }
            }
        }
        if e.mem.u8(layout + 0x20) != 0 {

            let table = e.mem.u32(map);
            let last = e.mem.i32(map + 8);
            let used =
                |e: &Engine, at: i32| e.mem.u32(table.wrapping_add(u32::from_ne_bytes(at.to_ne_bytes()).wrapping_mul(8)));
            let mut at = 0i32;
            if last >= 0 {
                loop {
                    if used(e, at) != 0xffff_ffff {
                        break;
                    }
                    at += 1;
                    if at > last {
                        break;
                    }
                }
            }
            while at <= last {
                at += 1;
                if at > last {
                    break;
                }
                loop {
                    if used(e, at) != 0xffff_ffff {
                        break;
                    }
                    at += 1;
                    if at > last {
                        break;
                    }
                }
            }
        }
        let allocator = heap_allocator(e);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1a90, crate::havok::operations::hk_map_base_u32_clear_and_deallocate(e, crate::word_as(map), crate::word_as(allocator)));
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
        let allocator = heap_allocator(e);
        let capacity = e.mem.u32(starts + 8);
        e.mem.set_u32(starts + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(starts);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & CAPACITY_MASK).wrapping_mul(4)],
            );
        }
    });
}

// Typed from 00e0e470
pub fn hk_monitor_stream_analyzer_write_statistics_details_to_tga(
    e: &mut Engine,
    trees: Ptr,
    layout: u32,
    analyzer: Ptr,
    stream: u32,
    limit_out: u32,
) {
    e.with_stack(8, |e, locals| {
        let (image_slot, height_slot) = (locals.addr(), locals.addr() + 4);
        e.mem.set_u32(image_slot, 0);
        e.mem.set_u32(height_slot, 0);
        typed_call!(crate::havok::FAMILY, 0x00e0_e0c0, crate::havok::data_objects::hk_monitor_stream_analyzer_write_statistics_details_to_texture(e,
            trees,
            layout,
            analyzer,
            image_slot,
            height_slot,
            limit_out));
        let image = e.mem.u32(image_slot);
        if image != 0 {
            let (width, height) = (e.mem.u32(layout + 0x14), e.mem.u32(height_slot));
            typed_call!(
                crate::havok::FAMILY,
                0x00e0_c150,
                crate::havok::vehicle_meshes::save_to_tga(e, image, stream, width, height)
            );
            let allocator = heap_allocator(e);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_56c0, crate::havok::world_shapes::hk_memory_router_easy_free(e, crate::word_as(allocator), crate::word_as(image)));
        }
    });
}

// Typed from 00e0e630
pub fn hk_monitor_stream_analyzer_make_statistics_tree_for_single_frame(
    e: &mut Engine,
    begin: u32,
    end: u32,
    record: u32,
    first_word: u32,
    flag: u32,
) -> u32 {
    let search = u8::from(flag.to_le_bytes()[0] != 0);
    e.with_stack(0x1c8, |e, frame| {
        let frame = frame.addr();
        let (stack_a, buffer_a, stack_b, buffer_b) =
            (frame + 0x24, frame + 0x30, frame + 0xf0, frame + 0xfc);
        let allocator = heap_allocator(e);
        let block = e.vcall(allocator, 4, &args![NODE_SIZE]).u32();
        let root = if block == 0 {
            0
        } else {
            {
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00e0_d000,
                    crate::havok::allocator_tables::hkmonitorstreamanalyzer_node(
                        e,
                        crate::word_as(Ptr::<()>::new(block)),
                        crate::word_as(Ptr::<()>::new(0)),
                        crate::word_as(first_word),
                        crate::word_as(1)
                    )
                ))
                .ptr::<()>()
            }
            .addr()
        };
        let mut node = root;
        e.mem.set_u32(stack_b, buffer_b);
        e.mem.set_u32(stack_b + 4, 0);
        e.mem.set_u32(stack_b + 8, 0x8000_0010);
        e.mem.set_u32(stack_a, buffer_a);
        e.mem.set_u32(stack_a + 4, 0);
        e.mem.set_u32(stack_a + 8, 0x8000_0010);
        let mut at = begin;
        'commands: while at < end {
            let word = e.mem.u32(at);
            if word < 10 {
                at = at.wrapping_add(4);
                continue;
            }
            let tag = e.mem.u8(word);
            match tag {
                b'T' => {
                    node = {
                        let parameters = args![node, word + 2, 0, search];
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_d100, crate::havok::monitor_analysis::hkmonitorstreamanalyzer_native_data::create_new_node(e, crate::word_as(parameters[0]), crate::word_as(parameters[1]), crate::word_as(parameters[2]), crate::word_as(parameters[3])); registers parameters[0], parameters[1], parameters[2], parameters[3]).u32()
                    };
                    push_copy(e, stack_b, at);
                    push_copy(e, stack_a, at);
                    at = at.wrapping_add(0xc);
                }
                b'E' => {
                    if e.mem.u32(stack_b + 4) == 0 {
                        break 'commands;
                    }
                    let name = word + 2;
                    let top = top_record(e, stack_b);
                    if e.mem.u8(name) != 0 {
                        let top_name = e.mem.u32(top) + 2;
                        if engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e,crate::word_as(top_name),crate::word_as(name)); registers top_name, name).u32() != 0 {
                            break 'commands;
                        }
                    }
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00e0_c5e0,
                        crate::havok::data_objects::hk_monitor_stream_analyzer_node_set_timers(
                            e,
                            Ptr::new(node),
                            Ptr::new(record),
                            Ptr::new(top),
                            Ptr::new(at)
                        )
                    );
                    node = e.mem.u32(node + 0x48);
                    pop_timer(e, stack_a, stack_b);
                    at = at.wrapping_add(0xc);
                }
                b'L' => {
                    push_copy(e, stack_b, at);
                    push_copy(e, stack_a, at);
                    let first = {
                        let parameters = args![node, word + 2, 0, search];
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_d100, crate::havok::monitor_analysis::hkmonitorstreamanalyzer_native_data::create_new_node(e, crate::word_as(parameters[0]), crate::word_as(parameters[1]), crate::word_as(parameters[2]), crate::word_as(parameters[3])); registers parameters[0], parameters[1], parameters[2], parameters[3]).u32()
                    };
                    let (word1, word2, word3) =
                        (e.mem.u32(at + 4), e.mem.u32(at + 8), e.mem.u32(at + 0xc));
                    e.mem.set_u32(frame + 0x1bc, word);
                    push_words(e, stack_b, [word3, word1, word2]);
                    push_words(e, stack_a, [word3, word1, word2]);
                    node = {
                        let parameters = args![first, word3 + 2, 0, search];
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_d100, crate::havok::monitor_analysis::hkmonitorstreamanalyzer_native_data::create_new_node(e, crate::word_as(parameters[0]), crate::word_as(parameters[1]), crate::word_as(parameters[2]), crate::word_as(parameters[3])); registers parameters[0], parameters[1], parameters[2], parameters[3]).u32()
                    };
                    at = at.wrapping_add(0x10);
                }
                b'O' => {
                    push_copy(e, stack_b, at);
                    let name = e.mem.u32(at + 0xc);
                    node = {
                        let parameters = args![node, name, 0, search];
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_d100, crate::havok::monitor_analysis::hkmonitorstreamanalyzer_native_data::create_new_node(e, crate::word_as(parameters[0]), crate::word_as(parameters[1]), crate::word_as(parameters[2]), crate::word_as(parameters[3])); registers parameters[0], parameters[1], parameters[2], parameters[3]).u32()
                    };
                    push_copy(e, stack_a, at);
                    at = at.wrapping_add(0x10);
                }
                b'M' => {
                    let value = {
                        let parameters = args![node, word + 2, 2, search];
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_d100, crate::havok::monitor_analysis::hkmonitorstreamanalyzer_native_data::create_new_node(e, crate::word_as(parameters[0]), crate::word_as(parameters[1]), crate::word_as(parameters[2]), crate::word_as(parameters[3])); registers parameters[0], parameters[1], parameters[2], parameters[3]).u32()
                    };
                    let sum = x87_add(x87_load32(e.mem.u32(at + 4)), x87_m32(e.mem.u32(value)));
                    let count = e.mem.u16(value + COUNTS);
                    e.mem.set_u16(value + COUNTS, count.wrapping_add(1));
                    e.mem.set_u32(value, x87_store32(sum));
                    at = at.wrapping_add(8);
                }
                b'S' => {
                    if e.mem.u32(stack_b + 4) == 0 {
                        break 'commands;
                    }
                    let top = top_record(e, stack_b);
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00e0_c5e0,
                        crate::havok::data_objects::hk_monitor_stream_analyzer_node_set_timers(
                            e,
                            Ptr::new(node),
                            Ptr::new(record),
                            Ptr::new(top),
                            Ptr::new(at)
                        )
                    );
                    node = e.mem.u32(node + 0x48);
                    node = {
                        let parameters = args![node, word + 2, 0, search];
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_d100, crate::havok::monitor_analysis::hkmonitorstreamanalyzer_native_data::create_new_node(e, crate::word_as(parameters[0]), crate::word_as(parameters[1]), crate::word_as(parameters[2]), crate::word_as(parameters[3])); registers parameters[0], parameters[1], parameters[2], parameters[3]).u32()
                    };
                    for slot in 0..3u32 {
                        let copied = e.mem.u32(at + 4 * slot);
                        e.mem.set_u32(top + 4 * slot, copied);
                    }
                    at = at.wrapping_add(0xc);
                }
                b'l' => {
                    if e.mem.i32(stack_b + 4) <= 1 {
                        break 'commands;
                    }
                    let top = top_record(e, stack_b);
                    if e.mem.u8(e.mem.u32(top)) != b'S' {
                        break 'commands;
                    }
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00e0_c5e0,
                        crate::havok::data_objects::hk_monitor_stream_analyzer_node_set_timers(
                            e,
                            Ptr::new(node),
                            Ptr::new(record),
                            Ptr::new(top),
                            Ptr::new(at)
                        )
                    );
                    node = e.mem.u32(node + 0x48);
                    pop_timer(e, stack_a, stack_b);
                    let top = top_record(e, stack_b);
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00e0_c5e0,
                        crate::havok::data_objects::hk_monitor_stream_analyzer_node_set_timers(
                            e,
                            Ptr::new(node),
                            Ptr::new(record),
                            Ptr::new(top),
                            Ptr::new(at)
                        )
                    );
                    node = e.mem.u32(node + 0x48);
                    pop_timer(e, stack_a, stack_b);
                    at = at.wrapping_add(0xc);
                }
                b'P' => {
                    node = {
                        let parameters = args![node, word + 2, 1, search];
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_d100, crate::havok::monitor_analysis::hkmonitorstreamanalyzer_native_data::create_new_node(e, crate::word_as(parameters[0]), crate::word_as(parameters[1]), crate::word_as(parameters[2]), crate::word_as(parameters[3])); registers parameters[0], parameters[1], parameters[2], parameters[3]).u32()
                    };
                    at = at.wrapping_add(4);
                }
                b'p' => {
                    node = e.mem.u32(node + 0x48);
                    if node == 0 {
                        break 'commands;
                    }
                    at = at.wrapping_add(4);
                }
                b'N' => at = at.wrapping_add(4),
                b'm' => at = at.wrapping_add(0xc),

                b'F' => {}
                _ => break 'commands,
            }
        }
        let allocator = heap_allocator(e);
        let capacity = e.mem.u32(stack_a + 8);
        e.mem.set_u32(stack_a + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(stack_a);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & CAPACITY_MASK).wrapping_mul(12)],
            );
        }
        e.mem.set_u32(stack_a, 0);
        e.mem.set_u32(stack_a + 8, NOT_OWNED);
        let allocator = heap_allocator(e);
        e.mem.set_u32(stack_b + 4, 0);
        let capacity = e.mem.u32(stack_b + 8);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(stack_b);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & CAPACITY_MASK).wrapping_mul(12)],
            );
        }
        root
    })
}

// Typed from 00e0ee00
pub fn hk_monitor_stream_analyzer_make_statistics_tree_for_multiple_frames(
    e: &mut Engine,
    this: Ptr,
    frame: u32,
    flag: u32,
) -> u32 {
    let this = this.addr();
    let allocator = heap_allocator(e);
    let block = e.vcall(allocator, 4, &args![NODE_SIZE]).u32();
    let root = if block == 0 {
        0
    } else {
        {
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e0_d000,
                crate::havok::allocator_tables::hkmonitorstreamanalyzer_node(
                    e,
                    crate::word_as(Ptr::<()>::new(block)),
                    crate::word_as(Ptr::<()>::new(0)),
                    crate::word_as(0x0106_3cbc),
                    crate::word_as(1)
                )
            ))
            .ptr::<()>()
        }
        .addr()
    };
    let frames = e.mem.u32(this).wrapping_add(frame.wrapping_mul(12));
    let records = e.mem.u32(frames + 4);
    let allocator = heap_allocator(e);
    reserve_at_least(e, allocator, root + CHILDREN, records, 4);
    e.mem.set_u32(root + CHILDREN + 4, records);
    let mut index = 0u32;
    let mut offset = 0u32;
    let frames = e.mem.u32(this).wrapping_add(frame.wrapping_mul(12));
    if (e.mem.i32(frames + 4)) > 0 {
        loop {
            let frames = e.mem.u32(this).wrapping_add(frame.wrapping_mul(12));
            let record = e.mem.u32(frames).wrapping_add(offset);
            let buffer = e.mem.u32(this + 0xc);
            let begin = e.mem.u32(record + 0x1c).wrapping_add(buffer);
            let end = e.mem.u32(record + 0x20).wrapping_add(buffer);
            let slot = e
                .mem
                .u32(root + CHILDREN)
                .wrapping_add(index.wrapping_mul(4));
            let first_word = e.mem.u32(record);
            let tree = typed_call!(crate::havok::FAMILY, 0x00e0_e630, crate::havok::data_objects::hk_monitor_stream_analyzer_make_statistics_tree_for_single_frame(e, begin, end, record, first_word, flag));
            offset = offset.wrapping_add(0x24);
            e.mem.set_u32(slot, tree);
            index += 1;
            let frames_now = e.mem.u32(this).wrapping_add(frame.wrapping_mul(12));
            if (index as i32) >= e.mem.i32(frames_now + 4) {
                break;
            }
        }
    }
    root
}

// Typed from 00e0eef0
pub fn hk_monitor_stream_analyzer_write_raw_statistics(e: &mut Engine, this: Ptr, stream: u32) {
    let analyzer = this.addr();
    e.with_stack(0xc, |e, array| {
        let array = array.addr();
        typed_call!(
            crate::havok::FAMILY,
            0x00e1_08b0,
            crate::havok::data_objects::indenter_indenter(e, Ptr::new(array))
        );
        let first = e.mem.u32(analyzer);
        let frames = e.mem.u32(first + 4);
        let (threads, spus) = (e.mem.u32(analyzer + 0x18), e.mem.u32(analyzer + 0x1c));
        engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, 0x010e_a838u32, threads, spus, frames]
        ); registers stream, 0x010e_a838u32, threads, spus, frames
    );
        let mut thread = 0u32;
        let mut thread_offset = 0u32;
        'threads: while (thread as i32) < e.mem.i32(analyzer + 4) {
            let frames = e.mem.u32(analyzer).wrapping_add(thread_offset);
            let mut frame = 0u32;
            let mut record_offset = 0u32;
            if e.mem.i32(frames + 4) > 0 {
                loop {
                    let record = e.mem.u32(frames).wrapping_add(record_offset);
                    let (heading, thread_id, counter) = (
                        e.mem.u32(record),
                        e.mem.u32(record + 0x18),
                        e.mem.u32(record + 0xc),
                    );
                    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, 0x010e_a7f0u32, heading, frame, thread_id, counter]
        ); registers stream, 0x010e_a7f0u32, heading, frame, thread_id, counter
    );
                    let buffer = e.mem.u32(analyzer + 0xc);
                    let mut at = e.mem.u32(record + 0x1c).wrapping_add(buffer);
                    let end = e.mem.u32(record + 0x20).wrapping_add(buffer);
                    let allocator = object_allocator(e);
                    reserve_at_least(e, allocator, array, 1, 1);
                    e.mem.set_u32(array + 4, 1);
                    let data = e.mem.u32(array);
                    e.mem.set_u8(data, 0);
                    while at < end {
                        let name = e.mem.u32(at);
                        let tag = e.mem.u8(name) as i8 as i32;
                        match tag {
                            0x54 => {
                                let (word1, word2) = (e.mem.u32(at + 4), e.mem.u32(at + 8));
                                let indent = e.mem.u32(array);
                                engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, 0x010e_a7d4u32, indent, name + 2, word1, word2]
        ); registers stream, 0x010e_a7d4u32, indent, name + 2, word1, word2
    );
                                indent_deeper(e, array);
                                at = at.wrapping_add(0xc);
                            }
                            0x45 => {
                                indent_shallower(e, array);
                                let (word1, word2) = (e.mem.u32(at + 4), e.mem.u32(at + 8));
                                let indent = e.mem.u32(array);
                                engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, 0x010e_a7bcu32, indent, name + 2, word1, word2]
        ); registers stream, 0x010e_a7bcu32, indent, name + 2, word1, word2
    );
                                at = at.wrapping_add(0xc);
                            }
                            0x53 => {
                                indent_shallower(e, array);
                                let (word1, word2) = (e.mem.u32(at + 4), e.mem.u32(at + 8));
                                let indent = e.mem.u32(array);
                                engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, 0x010e_a784u32, indent, name + 2, word1, word2]
        ); registers stream, 0x010e_a784u32, indent, name + 2, word1, word2
    );
                                indent_deeper(e, array);
                                at = at.wrapping_add(0xc);
                            }
                            0x6c => {
                                indent_shallower(e, array);
                                let (word1, word2) = (e.mem.u32(at + 4), e.mem.u32(at + 8));
                                let indent = e.mem.u32(array);
                                engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, 0x010e_a768u32, indent, name + 2, word1, word2]
        ); registers stream, 0x010e_a768u32, indent, name + 2, word1, word2
    );
                                at = at.wrapping_add(0xc);
                            }
                            0x4c => {
                                let (word1, word2) = (e.mem.u32(at + 4), e.mem.u32(at + 8));
                                let indent = e.mem.u32(array);
                                engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, 0x010e_a7a0u32, indent, name + 2, word1, word2]
        ); registers stream, 0x010e_a7a0u32, indent, name + 2, word1, word2
    );
                                let split = e.mem.u32(at + 0xc);
                                engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, 0x010e_a784u32, indent, split + 2, word1, word2]
        ); registers stream, 0x010e_a784u32, indent, split + 2, word1, word2
    );
                                indent_deeper(e, array);
                                at = at.wrapping_add(0x10);
                            }
                            0x4d => {
                                let value = x87_load32(e.mem.u32(at + 4));
                                let indent = e.mem.u32(array);
                                engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, 0x010e_a754u32, indent, name + 1, value]
        ); registers stream, 0x010e_a754u32, indent, name + 1, value
    );
                                at = at.wrapping_add(8);
                            }
                            0x4e => at = at.wrapping_add(4),
                            0x6d => {
                                let (word1, word2) = (e.mem.u32(at + 4), e.mem.u32(at + 8));
                                let kind = if (word2 as i32) < 0 {
                                    0x010e_a74cu32
                                } else {
                                    0x010e_a744u32
                                };
                                let indent = e.mem.u32(array);
                                engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, 0x010e_a724u32, indent, kind, name + 1, word1, word2 & 0x7fff_ffff]
        ); registers stream, 0x010e_a724u32, indent, kind, name + 1, word1, word2 & 0x7fff_ffff
    );
                                at = at.wrapping_add(0xc);
                            }

                            0x46 | 0x4f | 0x50 | 0x70 => {}
                            _ => break 'threads,
                        }
                    }
                    record_offset = record_offset.wrapping_add(0x24);
                    frame += 1;
                    if (frame as i32) >= e.mem.i32(frames + 4) {
                        break;
                    }
                }
            }
            thread_offset = thread_offset.wrapping_add(0xc);
            thread += 1;
        }
        let allocator = object_allocator(e);
        e.mem.set_u32(array + 4, 0);
        let capacity = e.mem.u32(array + 8);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            e.vcall(allocator, 0x10, &args![data, capacity & CAPACITY_MASK]);
        }
    });
}

// Typed from 00e0f5e0
pub fn write_tga(e: &mut Engine, this: Ptr, a: u32, b: u32) {
    let analyzer = this.addr();
    let frames = e.mem.u32(analyzer + 4);
    e.with_stack(0x24, |e, local| {
        let array = local.addr();
        e.mem.set_u32(array, array + 0xc);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0006);
        let allocator = heap_allocator(e);
        reserve_at_least(e, allocator, array, frames, 4);
        e.mem.set_u32(array + 4, frames);
        for index in 0..frames as i32 {
            let data = typed_call!(crate::havok::FAMILY, 0x00e0_ee00, crate::havok::data_objects::hk_monitor_stream_analyzer_make_statistics_tree_for_multiple_frames(e,
                this,
                index as u32,
                0));
            let slots = e.mem.u32(array);
            e.mem
                .set_u32(slots.wrapping_add((index as u32).wrapping_mul(4)), data);
        }
        typed_call!(crate::havok::FAMILY, 0x00e0_e470, crate::havok::data_objects::hk_monitor_stream_analyzer_write_statistics_details_to_tga(e,
            Ptr::new(array),
            a,
            this,
            b,
            0));
        for index in 0..frames as i32 {
            let slots = e.mem.u32(array);
            let tree = e
                .mem
                .u32(slots.wrapping_add((index as u32).wrapping_mul(4)));
            if tree != 0 {
                {let parameters=args![Ptr::<()>::new(tree)]; engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_d0a0, crate::havok::monitor_analysis::hkmonitorstreamanalyzer_dispatch::hk_monitor_stream_analyzer_node_destructor(e, crate::word_as(parameters[0])); registers parameters[0]);};
                let allocator = heap_allocator(e);
                e.vcall(allocator, 8, &args![tree, NODE_SIZE]);
            }
        }
        let allocator = heap_allocator(e);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & CAPACITY_MASK).wrapping_mul(4)],
            );
        }
    });
}

// Typed from 00e0f880
pub fn hk_build_size_per_name(e: &mut Engine, node: Ptr, map: u32) {
    let node = node.addr();
    let name = e.mem.u32(node + NODE_NAME);
    let mut entry = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7800,
        crate::havok::data_containers::hk_cached_hash_map_get_with_default(
            e,
            crate::word_as(map),
            crate::word_as(name),
            crate::word_as(0u32)
        )
    ))
    .u32();
    if entry == 0 {
        let allocator = object_allocator(e);
        let block = e.vcall(allocator, 4, &args![0x70u32]).u32();
        entry = 0;
        if block != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e0_d000,
                crate::havok::allocator_tables::hkmonitorstreamanalyzer_node(
                    e,
                    crate::word_as(Ptr::<()>::new(block)),
                    crate::word_as(Ptr::<()>::new(0)),
                    crate::word_as(0),
                    crate::word_as(0)
                )
            );
            for (offset, value) in [
                (0x58u32, 0u32),
                (0x5c, 0),
                (0x60, NOT_OWNED),
                (0x64, 0),
                (0x68, 0),
                (0x6c, NOT_OWNED),
            ] {
                e.mem.set_u32(block + offset, value);
            }
            entry = block;
        }
        e.mem.set_u32(entry.wrapping_add(NODE_NAME), name);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_74d0, crate::havok::strings_and_transforms::hkstringmap_native_data::hk_cached_hash_map_insert(e,crate::word_as(map),crate::word_as(name),crate::word_as(entry)));
    }
    merge_values(e, entry, node, true);
    let mut index = 0u32;
    if child_count(e, node) > 0 {
        loop {
            let child = child_at(e, node, index);
            typed_call!(
                crate::havok::FAMILY,
                0x00e0_f880,
                crate::havok::data_objects::hk_build_size_per_name(e, Ptr::new(child), map)
            );
            let child_name = e.mem.u32(child + NODE_NAME);
            let target = match find_node_by_name(e, entry + 0x64, child_name) {
                Some(found) => found,
                None => append_named_node(e, entry + 0x64, child_name),
            };
            merge_values(e, target, child, false);
            index += 1;
            if (index as i32) >= child_count(e, node) {
                break;
            }
        }
    }
    let parent = e.mem.u32(node + 0x48);
    if parent != 0 {
        let parent_name = e.mem.u32(parent + NODE_NAME);
        let target = match find_node_by_name(e, entry + 0x58, parent_name) {
            Some(found) => found,
            None => append_named_node(e, entry + 0x58, parent_name),
        };
        merge_values(e, target, parent, true);
    }
}

// Typed from 00e0fc50
pub fn print_statistics_by_type(e: &mut Engine, stream: u32, node: Ptr, threshold: f32) {
    e.with_stack(0x28, |e, frame| {
        let frame = frame.addr();
        let (flag, top_slot, scratch, map, array) =
            (frame + 3, frame + 4, frame + 8, frame + 0xc, frame + 0x1c);
        e.mem.set_u8(scratch, 0);
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, NOT_OWNED);
        let leftover = e.mem.u32(scratch);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_7790,
            crate::havok::components::hk_cached_hash_map_hk_cached_hash_map(
                e,
                crate::word_as(map),
                crate::word_as(leftover)
            )
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00e0_f880,
            crate::havok::data_objects::hk_build_size_per_name(e, node, map)
        );
        let entries = e.mem.u32(map + 4);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + 0xc);
        reserve_at_least(e, allocator, array, entries, 4);
        let mut iterator = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7410, crate::havok::strings_and_transforms::hkstringmap_dispatch::hk_cached_hash_map_get_iterator(e,crate::word_as(map)); registers map).u32();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_74b0,
            crate::havok::methods::hk_cached_hash_map_is_valid(
                e,
                crate::word_as(map),
                crate::word_as(flag),
                crate::word_as(iterator)
            )
        );
        while e.mem.u8(flag) != 0 {
            let value = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d8_7440,
                crate::havok::components::hk_cached_hash_map_get_value(
                    e,
                    crate::word_as(map),
                    crate::word_as(iterator)
                )
            );
            let (data, size) = (e.mem.u32(array), e.mem.u32(array + 4));
            e.mem
                .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
            e.mem.set_u32(array + 4, size.wrapping_add(1));
            iterator = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7480, crate::havok::strings_and_transforms::hkstringmap_dispatch::hk_cached_hash_map_get_next(e,crate::word_as(map),crate::word_as(iterator)); registers map, iterator).u32();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d8_74b0,
                crate::havok::methods::hk_cached_hash_map_is_valid(
                    e,
                    crate::word_as(map),
                    crate::word_as(flag),
                    crate::word_as(iterator)
                )
            );
        }
        let size = e.mem.i32(array + 4);
        if size > 1 {
            let data = e.mem.u32(array);
            engine_core::typed_call!(crate::havok::FAMILY,0x00e1_0760,crate::havok::collision_builders::hkpbroadphaseborder_group::quick_sort_recursive_entities(e,crate::word_as(data),crate::word_as(0u32),crate::word_as((size - 1) as u32),crate::word_as(SORT_COMPARE)));
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_77d0,
            crate::havok::components::hk_cached_hash_map_dtor(e, crate::word_as(map))
        );
        let (data, size) = (e.mem.u32(array), e.mem.u32(array + 4));
        let last = e
            .mem
            .u32(data.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4));
        let top = x87_quiet_bits(e.mem.u32(last + 4));
        e.mem.set_u32(top_slot, top);
        for format in [0x0109_5188u32, 0x010e_aab0, 0x010e_aa88, 0x010e_aab0] {
            engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, format]
        ); registers stream, format
    );
        }
        let mut index = e.mem.i32(array + 4).wrapping_sub(1);
        e.mem.set_u32(scratch, index as u32);
        if index >= 0 {
            let limit = x87_mul(
                x87_load32(e.mem.u32(top_slot)),
                x87_m32(threshold.to_bits()),
            );
            e.mem.set_f64(map, limit);
            loop {
                let data = e.mem.u32(array);
                let entry = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
                if x87_load32(e.mem.u32(entry + 4)) > e.mem.f64(map) {
                    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, 0x0101_2648u32]
        ); registers stream, 0x0101_2648u32
    );
                    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, 0x010e_aa60u32]
        ); registers stream, 0x010e_aa60u32
    );
                    for (list, count) in [(0x58u32, 0x5cu32), (0x64, 0x68)] {
                        if list == 0x64 {
                            let total = x87_quiet(f32::from_bits(e.mem.u32(top_slot)));
                            {
                                engine_core::typed_call!(
                                    crate::havok::FAMILY,
                                    0x00e0_bfe0,
                                    crate::havok::allocator_tables::print_single_node_values(
                                        e,
                                        crate::word_as(stream),
                                        crate::word_as(total),
                                        crate::word_as(Ptr::<()>::new(entry))
                                    )
                                );
                            };
                        }
                        let mut position = 0u32;
                        let mut offset = 0u32;
                        if e.mem.i32(entry + count) > 0 {
                            loop {
                                engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, 0x010e_aa5cu32]
        ); registers stream, 0x010e_aa5cu32
    );
                                let nodes = e.mem.u32(entry + list).wrapping_add(offset);
                                {
                                    engine_core::typed_call!(
                                        crate::havok::FAMILY,
                                        0x00e0_bfe0,
                                        crate::havok::allocator_tables::print_single_node_values(
                                            e,
                                            crate::word_as(stream),
                                            crate::word_as(0.0f32),
                                            crate::word_as(Ptr::<()>::new(nodes))
                                        )
                                    );
                                };
                                position += 1;
                                offset = offset.wrapping_add(NODE_SIZE);
                                if (position as i32) >= e.mem.i32(entry + count) {
                                    break;
                                }
                            }
                        }
                    }
                }
                {
                    let parameters = args![Ptr::<()>::new(entry)];
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00e1_0930, crate::havok::monitor_analysis::hkmonitorstreamanalyzer_service::hk_monitor_stream_analyzer_print_by_type_info_destructor(e, crate::word_as(parameters[0])); registers parameters[0]);
                };
                let allocator = object_allocator(e);
                e.vcall(allocator, 8, &args![entry, 0x70u32]);
                index = index.wrapping_sub(1);
                e.mem.set_u32(scratch, index as u32);
                if index < 0 {
                    break;
                }
            }
        }
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + 0xc);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & CAPACITY_MASK).wrapping_mul(4)],
            );
        }
    });
}

// Typed from 00e10630
pub fn hk_monitor_stream_analyzer_write_statistics(e: &mut Engine, this: Ptr, a: u32, b: u32) {
    let analyzer = this.addr();
    e.with_stack(0xc, |e, local| {
        let array = local.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, NOT_OWNED);
        let mut index = 0u32;
        while (index as i32) < e.mem.i32(analyzer + 4) {
            let tree = typed_call!(crate::havok::FAMILY, 0x00e0_ee00, crate::havok::data_objects::hk_monitor_stream_analyzer_make_statistics_tree_for_multiple_frames(e, this, index, 0));
            let allocator = heap_allocator(e);
            push_word(e, allocator, array, tree);
            index += 1;
        }
        let (threads, spus, name) = (
            e.mem.u32(analyzer + 0x18),
            e.mem.u32(analyzer + 0x1c),
            e.mem.u32(analyzer + 0x20),
        );
        {let parameters=args![a,
            Ptr::<()>::new(array),
            threads as i32,
            spus as i32,
            b,
            name,
            1]; engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_fec0, crate::havok::monitor_analysis::hkmonitorstreamanalyzer_geometry::hk_monitor_stream_analyzer_write_statistics_details(e, crate::word_as(parameters[0]), crate::word_as(parameters[1]), crate::word_as(parameters[2]), crate::word_as(parameters[3]), crate::word_as(parameters[4]), crate::word_as(parameters[5]), crate::word_as(parameters[6])); registers parameters[0], parameters[1], parameters[2], parameters[3], parameters[4], parameters[5], parameters[6]);};
        let mut index = 0u32;
        while (index as i32) < e.mem.i32(array + 4) {
            let slots = e.mem.u32(array);
            let tree = e.mem.u32(slots.wrapping_add(index.wrapping_mul(4)));
            if tree != 0 {
                {let parameters=args![Ptr::<()>::new(tree)]; engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_d0a0, crate::havok::monitor_analysis::hkmonitorstreamanalyzer_dispatch::hk_monitor_stream_analyzer_node_destructor(e, crate::word_as(parameters[0])); registers parameters[0]);};
                let allocator = heap_allocator(e);
                e.vcall(allocator, 8, &args![tree, NODE_SIZE]);
            }
            index += 1;
        }
        let allocator = heap_allocator(e);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & CAPACITY_MASK).wrapping_mul(4)],
            );
        }
    });
}

// Typed from 00e10820
pub fn find_running_child(e: &mut Engine, node: u32, time: f64, index: u32) -> u32 {
    let time = quiet_f64(time);
    let mut high = e.mem.i32(node + CHILDREN + 4);
    let mut low = 0i32;
    if high > 2 {
        loop {
            let data = e.mem.u32(node + CHILDREN);
            let middle = high.wrapping_add(low) >> 1;
            let child = e
                .mem
                .u32(data.wrapping_add((middle as u32).wrapping_mul(4)));
            if e.mem.u32(child + NODE_KIND) == 2 {
                break;
            }
            if time < e.mem.f64(child + START_TIME) {
                high = middle;
            } else {
                low = middle;
            }
            if high.wrapping_sub(low) <= 2 {
                break;
            }
        }
    }
    if low >= high {
        return 0;
    }
    let data = e.mem.u32(node + CHILDREN);
    let mut at = low;
    loop {
        let child = e.mem.u32(data.wrapping_add((at as u32).wrapping_mul(4)));
        if e.mem.u32(child + NODE_KIND) != 2 {
            let end = x87_add(
                x87_load32(e.mem.u32(child + 4 * index)),
                e.mem.f64(child + START_TIME),
            );
            if end >= time {
                if time >= e.mem.f64(child + START_TIME) {
                    return child;
                }
                return 0;
            }
        }
        at += 1;
        if at >= high {
            break;
        }
    }
    0
}

// Typed from 00e108b0
pub fn indenter_indenter(e: &mut Engine, this: Ptr) -> Ptr {
    let array = this.addr();
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
    let allocator = object_allocator(e);
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if (capacity as i32) < 0x40 {
        let doubled = capacity.wrapping_add(capacity);
        let target = if (doubled as i32) > 0x40 {
            doubled
        } else {
            0x40
        };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(target),
                crate::word_as(1u32)
            )
        );
    }
    let allocator = object_allocator(e);
    reserve_one_more(e, allocator, array, 1);
    let at = e.mem.u32(array + 4).wrapping_add(e.mem.u32(array));
    e.mem.set_u8(at, 0);
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    this
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00dc_73f0,
            hk_data_world_dict_rename_class_member(Ptr<HkDataWorldDict>, u32, u32, u32)
        ),
        entry!(
            0x00dc_7600,
            hk_data_world_dict_remove_class_member(Ptr<HkDataWorldDict>, u32, u32)
        ),
        entry!(0x00dc_7750, release_reference_tracker(Ptr<ObjectTracker>)),
        entry!(
            0x00dc_7c40,
            hk_data_world_dict_new_object(Ptr<HkDataWorldDict>, u32) -> u32
        ),
        entry!(
            0x00dc_7d20,
            hk_data_world_dict_add_class_member(Ptr<HkDataWorldDict>, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00dc_7fd0,
            initialize_reference_tracker(Ptr<ObjectTracker>) -> Ptr<ObjectTracker>
        ),
        entry!(
            0x00dc_80c0,
            hk_data_world_dict_new_class(Ptr<HkDataWorldDict>, u32) -> u32
        ),
        entry!(
            0x00dc_8210,
            hk_data_world_dict_new_array(Ptr<HkDataWorldDict>, u32, u32) -> u32
        ),
        entry!(
            0x00dc_8270,
            hk_data_world_dict_wrap_class(Ptr<HkDataWorldDict>, u32) -> u32
        ),
        entry!(
            0x00dc_85a0,
            hk_data_world_dict_copy_class_from_world(Ptr<HkDataWorldDict>, u32, u32) -> u32
        ),
        entry!(0x00dc_88c0, union_clear_array(u32, u32, i32)),
        entry!(
            0x00dc_8a80,
            array_of_tuples_implementation_set_array(Ptr<ArrayOfTuplesImplementation>, i32, u32)
        ),
        entry!(0x00dc_8d70, object_tracker_intern_class_name_handle(u32, u32, u32) -> u32),
        entry!(
            0x00dc_8ea0,
            struct_array_implementation_remove_member(u32, u32)
        ),
        entry!(0x00dc_9030, hk_serialize_multi_map_remove_key(u32, u32)),
        entry!(
            0x00dc_90f0,
            hk_data_object_dict_remove_member(Ptr<HkDataObjectDict>, u32)
        ),
        entry!(
            0x00dc_9180,
            object_tracker_get_tracked_struct_arrays(u32, u32, u32, u32)
        ),
        entry!(
            0x00dc_92d0,
            object_tracker_find_tracked_objects_by_base(u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00dc_9470,
            hk_data_class_dict_remove_member(Ptr<HkDataClassDict>, u32) -> bool
        ),
        entry!(
            0x00dc_9710,
            hk_data_object_dict_write_access(Ptr<HkDataObjectDict>, u32, u32, u32) -> u32
        ),
        entry!(
            0x00dc_9880,
            hk_data_object_dict_assign_ov3(Ptr<HkDataObjectDict>, u32, u32)
        ),
        entry!(
            0x00dc_9950,
            hk_data_object_dict_assign_ov6(Ptr<HkDataObjectDict>, u32, u32, i32)
        ),
        entry!(
            0x00dc_99c0,
            hk_data_object_dict_assign_ov7(Ptr<HkDataObjectDict>, u32, u64)
        ),
        entry!(0x00dc_9c20, struct_array_implementation_add_member_impl(u32, u32) -> i32),
        entry!(0x00dc_a820, object_tracker_track_class(u32, u32)),
        entry!(
            0x00dc_ac20,
            hk_data_class_dict_get_declared_member_info(Ptr<HkDataClassDict>, i32, u32)
        ),
        entry!(
            0x00dc_ac80,
            hk_data_class_dict_is_super_class(Ptr<HkDataClassDict>, u32, u32) -> u32
        ),
        entry!(
            0x00dc_ada0,
            hk_data_class_dict_get_member_index_by_name(Ptr<HkDataClassDict>, u32) -> i32
        ),
        entry!(
            0x00dc_ae30,
            hk_data_class_dict_get_member_info(Ptr<HkDataClassDict>, i32, u32)
        ),
        entry!(0x00dc_aeb0, struct_array_implementation_construct(u32, u32) -> u32),
        entry!(0x00dc_b120, struct_array_object_has_member(u32, u32) -> bool),
        entry!(0x00dc_b4b0, hk_serialize_multi_map_remove_by_index(u32, u32, i32) -> i32),
        entry!(0x00dc_b550, struct_array_implementation_add_member(u32, u32) -> i32),
        entry!(0x00dc_b5d0, struct_array_implementation_find_or_add(u32, u32) -> i32),
        entry!(0x00dc_b890, destroy_struct_array(u32)),
        entry!(0x00dc_b990, release_class_handles(u32)),
        entry!(
            0x00dc_ba40,
            hk_data_object_dict_read_access(Ptr<HkDataObjectDict>, u32, u32, u32) -> u32
        ),
        entry!(
            0x00dc_bd40,
            hk_data_object_dict_assign_ov8(Ptr<HkDataObjectDict>, u32, u32)
        ),
        entry!(0x00dc_bdd0, object_tracker_untrack_class(u32, u32)),
        entry!(0x00dc_bfc0, destroy_class_storage(u32)),
        entry!(
            0x00e0_66f0,
            hkp_mopp_assembler_node_info_update_offset_and_spread(Ptr, Ptr)
        ),
        entry!(0x00e0_6730, snap_extents(Ptr)),
        entry!(0x00e0_6780, append_byte(Ptr, u8)),
        entry!(
            0x00e0_67b0,
            hkp_mopp_code_generator_add_command8(Ptr, u8, u8)
        ),
        entry!(
            0x00e0_6800,
            hkp_mopp_code_generator_add_command16(Ptr, u8, i32)
        ),
        entry!(
            0x00e0_6880,
            hkp_mopp_code_generator_add_command24(Ptr, u8, i32)
        ),
        entry!(0x00e0_6920, hkp_mopp_code_generator_add_param24(Ptr, i32)),
        entry!(0x00e0_69a0, emit_command(Ptr, u8, u32)),
        entry!(0x00e0_6a60, hkp_mopp_code_generator_pad(Ptr, i32)),
        entry!(0x00e0_6c40, hkp_mopp_default_assembler_add_data_offset(Ptr, i32, i32) -> u32),
        entry!(
            0x00e0_6cb0,
            hkp_mopp_default_assembler_add_rescale(Ptr, Ptr)
        ),
        entry!(0x00e0_6e00, hkp_mopp_default_assembler_add_terminals(Ptr, Ptr, Ptr, Ptr) -> i32),
        entry!(0x00e0_7070, requantize_words(Ptr, Ptr, Ptr)),
        entry!(0x00e0_7160, hkp_mopp_default_assembler_pre_calc_scale(Ptr, Ptr, Ptr, Ptr) -> i32),
        entry!(
            0x00e0_7400,
            hkp_mopp_default_assembler_calc_term_cut(Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00e0_7550,
            hkp_mopp_default_assembler_add_cut(Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00e0_7b90,
            hkp_mopp_default_assembler_get_scale_info(Ptr, Ptr, Ptr)
        ),
        entry!(0x00e0_7ca0, hkp_mopp_default_assembler_assemble_non_terminal_command(Ptr, Ptr, Ptr, Ptr, Ptr) -> i32),
        entry!(
            0x00e0_7da0,
            hkp_mopp_default_assembler_pre_calc_cut_positions(Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00e0_8040, hkp_mopp_default_assembler_assemblesub_node(Ptr, Ptr, Ptr, Ptr) -> i32),
        entry!(0x00e0_8240, hkp_mopp_default_assembler_calc_terminal_ids_for_chunks(Ptr, Ptr, u32, u32) -> u32),
        entry!(0x00e0_8320, copy_jump_command_info(Ptr, Ptr, i32)),
        entry!(0x00e0_84f0, hkp_mopp_default_assembler_calc_chunk_points(Ptr, Ptr, Ptr, Ptr, Ptr) -> i32),
        entry!(
            0x00e0_8a60,
            hkp_mopp_default_assembler_assemble_sub_node_into_chunks(Ptr, Ptr, Ptr, Ptr, i32, Ptr)
        ),
        entry!(
            0x00e0_8cc0,
            hkp_mopp_default_assembler_assemble(Ptr, Ptr, u32, i32)
        ),
        entry!(0x00e0_90c0, initialize_plane_set(Ptr, Ptr, u32, u32) -> Ptr),
        entry!(
            0x00e0_9540,
            hkp_mopp_assembler_node_info_calc_max_extents_significant_bits(Ptr)
        ),
        entry!(0x00e0_95d0, hkp_mopp_assembler_node_info_construct(Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00e0_c1c0, draw_glyph(u32, u32, u32)),
        entry!(0x00e0_c210, draw_number(u32, i32, u32)),
        entry!(0x00e0_c350, resolve_stream_strings(u32, u32, u32, u8)),
        entry!(
            0x00e0_c5e0,
            hk_monitor_stream_analyzer_node_set_timers(Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00e0_c700, scale_node_value(Ptr, u32, f32)),
        entry!(0x00e0_c860, hk_monitor_stream_analyzer_find_max_timer_name_indent(Ptr, u32, u32, u8) -> i32),
        entry!(0x00e0_c8e0, hk_write_rec(u32, Ptr, u32, f32)),
        entry!(0x00e0_cc40, find_running_node(u32, u32, f64, u32) -> u32),
        entry!(0x00e0_ce00, append_thread_frame(Ptr, Ptr, u32, u32, Ptr) -> Ptr),
        entry!(
            0x00e0_cec0,
            output_stats_for_frame(u32, u32, u32, f32, f32, u32)
        ),
        entry!(0x00e0_d180, merge_child_values(u32, u32, i32, u32, f32)),
        entry!(
            0x00e0_d2c0,
            hk_monitor_stream_analyzer_show_combined_thread_summary_rec(
                u32, u32, i32, i32, i32, u32
            )
        ),
        entry!(
            0x00e0_d640,
            hk_monitor_stream_analyzer_show_combined_thread_summary_for_single_frame(
                u32, i32, i32, u32, u32
            )
        ),
        entry!(0x00e0_d880, add_tree_values(u32, u32)),
        entry!(0x00e0_da00, get_node_sampled_at_tick(u32, u32, u32, Ptr, u32, f32, f32) -> u32),
        entry!(
            0x00e0_daf0,
            draw_statistics(u32, u32, u32, u32, i32, u32, u32, i32, f32, f32, u32)
        ),
        entry!(
            0x00e0_e0c0,
            hk_monitor_stream_analyzer_write_statistics_details_to_texture(
                Ptr, u32, Ptr, u32, u32, u32
            )
        ),
        entry!(
            0x00e0_e470,
            hk_monitor_stream_analyzer_write_statistics_details_to_tga(Ptr, u32, Ptr, u32, u32)
        ),
        entry!(0x00e0_e630, hk_monitor_stream_analyzer_make_statistics_tree_for_single_frame(u32, u32, u32, u32, u32) -> u32),
        entry!(0x00e0_ee00, hk_monitor_stream_analyzer_make_statistics_tree_for_multiple_frames(Ptr, u32, u32) -> u32),
        entry!(
            0x00e0_eef0,
            hk_monitor_stream_analyzer_write_raw_statistics(Ptr, u32)
        ),
        entry!(0x00e0_f5e0, write_tga(Ptr, u32, u32)),
        entry!(0x00e0_f880, hk_build_size_per_name(Ptr, u32)),
        entry!(0x00e0_fc50, print_statistics_by_type(u32, Ptr, f32)),
        entry!(
            0x00e1_0630,
            hk_monitor_stream_analyzer_write_statistics(Ptr, u32, u32)
        ),
        entry!(0x00e1_0820, find_running_child(u32, f64, u32) -> u32),
        entry!(0x00e1_08b0, indenter_indenter(Ptr) -> Ptr),
    ]
}
