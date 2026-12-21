//! Collision shapes, strip and subpart serialization, and liquid actions.
use super::{
    actions::{enter_scope, havok_action as havok_of},
    agents::copy_float,
    bhk_constraint::allocate_havok,
    character_controller::release_fixed_string,
    character_point_collector::allocator,
    character_proxy::push_viewer_string,
};
use crate::crt::{low_byte, low_half};
use crate::native::to_float;
use engine_core::prelude::*;
use engine_core::x87::x87_step;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
layout! {

    pub struct BhkPackedNiTriStripsShape: 0x14 {

        0x08 phkObject: Ptr,

        0x0c pInfo: Ptr,

        0x10 eMaterial: u32,
    }
}
layout! {

    pub struct BhkNiTriStripsShape: 0x14 {

        0x08 phkObject: Ptr,

        0x0c pInfo: Ptr,

        0x10 eMaterial: u32,
    }
}
layout! {

    pub struct BhkNiCollisionObject: 0x14 {

        0x08 m_pkSceneObject: Ptr,

        0x0c m_uFlags: u16,

        0x10 spWorldObject: Ptr,
    }
}
layout! {


    pub struct BhkLiquidAction: 0x40 {
        0x08 phkObject: u32,
        0x0C pInfo: u32,
        0x10 pTargetObject: u32,
        0x14 fNeighborDistance: f32,
        0x18 fNeighborStrength: f32,
        0x1C fInitialStickForce: f32,
        0x20 fStickStrength: f32,
        0x24 StickPoint: u32,
        0x30 StickNormal: u32,
        0x3C bFirstUpdate: u8,
    }
}
struct PartSource {
    shapes: u32,
    record: u32,
    array: u32,
    vertex_base: u32,
    triangles: u32,
}
const ACTION_RTTI: u32 = 0x0126_8420;
const ARRAY_VTABLE: u32 = 0x010c_7600;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const CINFO_FLOAT: u32 = 0x010c_72c0;
const CINFO_VECTOR_CONSTANT: u32 = 0x0101_2068;
const CLAMP_HIGH_DOUBLE: u32 = 0x0101_2070;
const CLAMP_LOW_DOUBLE: u32 = 0x0101_1598;
const CLASS_RTTI: u32 = 0x0126_82dc;
const COLLISION_CLASS_RTTI: u32 = 0x0126_7b70;
const COLLISION_EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const COLLISION_FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const COLLISION_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const COLLISION_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const COLLISION_NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const COUNT_LIQUID_ACTION: u32 = 0x0126_841c;
const COUNT_SHAPE: u32 = 0x0126_8678;
const DEBUG_DISPLAY_NAME: u32 = 0x010c_43d8;
const DEFAULT_VECTOR: u32 = 0x0126_7e30;
const DISPLAY_NAME: u32 = 0x010c_3fc0;
const DISPLAY_SCALE: u32 = 0x011b_1864;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const EMPTY_SUBPART: u32 = 0x0126_82f0;
const EXTENDED_INDEX_ARRAY_VTABLE: u32 = 0x0109_b2d4;
const EXTENDED_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const EXTENDED_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const EXTENDED_MEMORY_MANAGER: u32 = 0x011f_6238;
const EXTENDED_MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const FACTOR_FLOAT_MOVING: u32 = 0x011b_2184;
const FACTOR_FLOAT_RESTING: u32 = 0x011b_2180;
const FIND_KEY: u32 = 0x0120_43f8;
const FORCE_SCALE: u32 = 0x0126_8428;
const FORMAT_CHILD: u32 = 0x010c_6040;
const FORMAT_OLD_VERSION: u32 = 0x010c_5fe0;
const FORMAT_TEXT: u32 = 0x0040_6d00;
const FORMAT_WORLD_OBJECT: u32 = 0x010c_4430;
const GET_PROPERTY: u32 = 0x00c8_5ef0;
const GRAVITY_FLAG: u32 = 0x0126_842c;
const GRAVITY_SCALE_A: u32 = 0x011b_218c;
const GRAVITY_SCALE_B: u32 = 0x011b_217c;
const HALF_FLOAT: u32 = 0x0101_6248;
const HK_SHAPE_FLOAT: u32 = 0x011b_153c;
const INDEX_ARRAY_VTABLE: u32 = 0x0109_b2d4;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const LIQUID_POOL_FREE: u32 = 0x00aa_4060;
const LIST_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const LIST_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const LOGGER: u32 = 0x0126_8360;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const NAME_ACTIVE: u32 = 0x010c_4418;
const NAME_COUNT: u32 = 0x010c_41b0;
const NAME_FACE_DOWN: u32 = 0x010c_43e4;
const NAME_GLOBAL: u32 = 0x0126_81a8;
const NAME_KEYFRAME: u32 = 0x010c_43f0;
const NAME_MATERIAL: u32 = 0x010c_59cc;
const NAME_NOTIFY: u32 = 0x010c_4408;
const NAME_PART: u32 = 0x010c_7700;
const NAME_RESET: u32 = 0x010c_4410;
const NAME_SET_LOCAL: u32 = 0x010c_43fc;
const NAME_SUBPARTS: u32 = 0x010c_7708;
const NAME_WORLD_OBJECT: u32 = 0x010c_4420;
const NEGATIVE_HALF_FLOAT: u32 = 0x0102_295c;
const NEIGHBOR_RANGE_SCALE: u32 = 0x011b_2178;
const NEIGHBOR_VELOCITY_SCALE: u32 = 0x011b_2188;
const NI_GET_VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
const NI_TRI_STRIPS_RTTI: u32 = 0x011f_4a70;
const POINT_EQUAL: u32 = 0x0043_90c0;
const LIQUID_ACTION_POOL: u32 = 0x011f_6238;
const PROPERTY_ID: u32 = 0x0126_7b70;
const RIGID_BODY_NAME_STATIC: u32 = 0x0126_81c0;
const RTTI_CONVEX_LIST: u32 = 0x0126_86a0;
const RTTI_CONVEX_LIST_OTHER: u32 = 0x0126_8264;
const RTTI_WRAPPED_KIND: u32 = 0x0126_82e8;
const RTTI_WRAPPED_KIND_OTHER: u32 = 0x0126_82dc;
const SHAPE_RTTI: u32 = 0x0126_867c;
const SHAPE_VTABLE: u32 = 0x010c_a744;
const SPEED_FACTOR_DOUBLE: u32 = 0x0101_a6b0;
const STICK_DECAY_DOUBLE: u32 = 0x0106_b9e8;
const STICK_DIRECTION: u32 = 0x011a_9484;
const STRIPS_CLASS_RTTI: u32 = 0x0126_82e8;
const STRIPS_DISPLAY_NAME: u32 = 0x010c_3fdc;
const STRIPS_HAVOK_RELEASE: u32 = 0x00c9_05b0;
const STRIPS_MEMORY_MANAGER: u32 = 0x011f_6238;
const STRIPS_NAME_MATERIAL: u32 = 0x010c_59cc;
const STRIPS_NAME_PART: u32 = 0x010c_7700;
const STRIPS_NAME_SUBPARTS: u32 = 0x010c_7708;
const STRIPS_NI_GET_VIEWER_STRING_MATERIAL: u32 = 0x00a7_d4d0;
const STRIPS_NI_GET_VIEWER_STRING_NUMBER: u32 = 0x00a7_d510;
const STRIPS_STRINGS_GROW: u32 = 0x0096_ad30;
const SUBPART_CONSTRUCTOR: u32 = 0x00e4_6e80;
const SUBPART_DESTRUCTOR: u32 = 0x00cc_bb50;
const TARGET_MAP: u32 = 0x011b_2190;
const UNIT_SCALE: u32 = 0x0101_2068;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
const VTABLE_LIQUID_ACTION: u32 = 0x0108_f1bc;
const WARNING_DEFAULT_NAME: u32 = 0x010b_dd3c;
const WARNING_END: u32 = 0x010c_7878;
const WARNING_FILE: u32 = 0x010c_784c;
const WARNING_MIDDLE: u32 = 0x010c_7854;
const WARNING_SOURCE: u32 = 0x010c_7808;
const ZERO_FLOAT: u32 = 0x0101_1d78;
const ZERO_VECTOR: u32 = 0x011f_426c;

fn add_part_strings(e: &mut Engine, this: Ptr<BhkNiTriStripsShape>, strings: u32, index: u32) {
    let text = e
        .call(
            STRIPS_NI_GET_VIEWER_STRING_NUMBER,
            &args![STRIPS_NAME_PART, index],
        )
        .u32();
    set_viewer_string_inline(e, strings, text);
    let record = part_record(e, this.addr(), index);
    let material = part_material(e, record);
    let text = e
        .call(
            STRIPS_NI_GET_VIEWER_STRING_MATERIAL,
            &args![STRIPS_NAME_MATERIAL, material],
        )
        .u32();
    set_viewer_string_inline(e, strings, text);
    let word = e.mem.u32(record + 4);
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), word);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_49b0,
            crate::havok::collision_filter::c_filter_get_viewer_strings(
                e,
                crate::word_as(local),
                crate::word_as(strings)
            )
        );
    });
}

fn allocate_aligned(e: &mut Engine, size: u32) -> u32 {
    let raw = e
        .call(
            EXTENDED_MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER, size],
        )
        .u32();
    let shift = 0x10 - (raw & 0xf) as u8;
    let block = raw.wrapping_add(u32::from(shift));
    e.mem.set_u8(block.wrapping_sub(1), shift);
    block
}

fn append_index(e: &mut Engine, array: u32, value: u32) {
    let index = u32::from(e.mem.u16(array + 0xa));
    if index >= u32::from(e.mem.u16(array + 8)) {
        let step = u32::from(e.mem.u16(array + 0xe));
        typed_call!(
            crate::havok::FAMILY,
            0x00a5_b790,
            crate::havok::shape_resources::resize_pointer_array(e, Ptr::new(array), step + index)
        );
    }
    let data = e.mem.u32(array + 4);
    let size = u32::from(e.mem.u16(array + 0xa));
    let count = e.mem.u16(array + 0xc);
    let value = low_half(value);
    if index >= size {
        e.mem.set_u16(array + 0xa, low_half(index + 1));
        if value != 0 {
            e.mem.set_u16(array + 0xc, count.wrapping_add(1));
        }
    } else {
        let old = e.mem.u16(data + index * 2);
        if value != 0 {
            if old == 0 {
                e.mem.set_u16(array + 0xc, count.wrapping_add(1));
            }
        } else if old != 0 {
            e.mem.set_u16(array + 0xc, count.wrapping_add(0xffff));
        }
    }
    e.mem.set_u16(data + index * 2, value);
}

pub(in crate::havok) fn assert_aligned(address: u32) {
    assert_eq!(
        address & 0xf,
        0,
        "MOVAPS address {address:#010x} is not 16-byte aligned"
    );
}

fn assign_pointer(e: &mut Engine, slot: u32, source: u32) {
    let old = e.mem.u32(slot);
    if old != e.mem.u32(source) {
        if old != 0 {
            release_ni_object(e, old);
        }
        let new = e.mem.u32(source);
        e.mem.set_u32(slot, new);
        if new != 0 {
            e.call(EXTENDED_INTERLOCKED_INCREMENT, &args![new.wrapping_add(4)]);
        }
    }
}

fn build_subpart_geometry(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    node: Ptr,
    colour: Ptr,
    part: &PartSource,
) {
    let PartSource {
        shapes,
        record,
        array,
        vertex_base,
        triangles,
    } = *part;
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x58u32)
    );
    let data = if memory == 0 {
        0
    } else {
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_b690, crate::nimain::tri_shape_data::construct_default(e, crate::word_as(memory)); registers memory).u32()
    };
    let vertex_count = u32::from(e.mem.u16(record + 4));
    let bytes = vertex_count.saturating_mul(12);
    let vertices = e
        .call(
            EXTENDED_MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER, bytes],
        )
        .u32();
    let scale = e.mem.f32(DISPLAY_SCALE);
    let first_vertex = vertex_base & 0xffff;
    let end = vertex_count + first_vertex;
    let source = e.mem.u32(shapes + 0x18);
    let mut index = first_vertex;
    while index < end {
        let from = source.wrapping_add(index * 12);
        let to = vertices.wrapping_add(index.wrapping_sub(first_vertex).wrapping_mul(12));
        for lane in 0..3 {
            let value = x87_quiet(e.mem.f32(from + 4 * lane));
            e.mem.set_f32(to + 4 * lane, value * scale);
        }
        index = (index + 1) & 0xffff;
    }
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00a6_6b30,
        crate::geometry::data::set_data(
            e,
            crate::word_as(data),
            crate::word_as(vertex_count),
            crate::word_as(vertices),
            engine_core::Ptr::new(0),
            engine_core::Ptr::new(0),
            engine_core::Ptr::new(0),
            0u32,
            0u32
        )
    );
    let triangle_count = triangles & 0xffff;
    let bytes = (triangle_count * 3).saturating_mul(2);
    let indices = e
        .call(
            EXTENDED_MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER, bytes],
        )
        .u32();
    let used = u32::from(e.mem.u16(array + 0xa));
    let collected = e.mem.u32(array + 4);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(indices),
            crate::word_as(collected),
            crate::word_as(used * 2)
        )
    );
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_b700, crate::nimain::tri_shape_data::set_triangles(e, crate::word_as(data), crate::word_as(triangle_count), crate::word_as(indices)); registers data, triangle_count, indices);
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc4u32)
    );
    let display = if memory == 0 {
        0
    } else {
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_4480, crate::nimain::tri_shape::construct_with_data(e, crate::word_as(memory), crate::word_as(data)); registers memory, data).u32()
    };
    let handle = e
        .call(COLLISION_FIXED_STRING_CREATE, &args![DISPLAY_NAME])
        .u32();
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), handle);
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(display), crate::word_as(slot)); registers display, slot);
    });
    release_fixed_string(e, handle);
    let radius = e
        .call(
            0x00ca_5310,
            &engine_core::args![Ptr::<()>::new(this.addr())],
        )
        .f32();
    e.mem.set_f32(display + 0x64, radius.abs());
    for slot in 0..used {
        e.mem.set_u16(collected + slot * 2, 0);
    }
    e.mem.set_u16(array + 0xa, 0);
    e.mem.set_u16(array + 0xc, 0);
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x4cu32)
    );
    let material = if memory == 0 {
        0
    } else {
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_5650, crate::nimain::material_property::construct(e, crate::word_as(memory)); registers memory).u32()
    };
    let (red, green, blue) = (
        e.mem.u32(colour.addr()),
        e.mem.u32(colour.addr() + 4),
        e.mem.u32(colour.addr() + 8),
    );
    e.mem.set_u32(material + 0x28, red);
    e.mem.set_u32(material + 0x2c, green);
    let references = e.mem.u32(material + 0x44);
    e.mem.set_u32(material + 0x44, references.wrapping_add(1));
    e.mem.set_u32(material + 0x30, blue);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9410,
        crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
            e,
            Ptr::new(display),
            Ptr::new(material)
        )
    );
    e.vcall(node.addr(), 0xdc, &args![display, 1u32]);
}

fn build_subparts(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    node: Ptr,
    colour: Ptr,
    shapes: u32,
    array: u32,
) {
    let subpart_count = u32::from(e.mem.u16(shapes + 0x10));
    let mut vertex_base = 0u32;
    let mut previous_triangles = 0u32;
    let mut triangle = 0u32;
    for subpart in 0..subpart_count {
        let record = e.mem.u32(shapes + 0x24) + subpart * 12;
        let mut run = 0u32;
        let mut first = 0u32;
        let mut second = 0u32;
        let mut third = 0u32;
        loop {
            let triangles = e.mem.u32(shapes + 0x14);
            let entry = triangles.wrapping_add((triangle & 0xffff) * 8);
            if low_half(run) == 0 {
                first = u32::from(e.mem.u16(entry));
                second = u32::from(e.mem.u16(entry + 2));
                third = u32::from(e.mem.u16(entry + 4));
                if first >= part_vertex_limit(e, record, vertex_base) {
                    break;
                }
                for index in [first, second, third] {
                    append_index(e, array, index.wrapping_sub(vertex_base));
                }
                triangle = triangle.wrapping_add(1);
                run = 1;
            } else if low_half(second) == e.mem.u16(entry)
                && low_half(third) == e.mem.u16(entry + 2)
            {
                let next = u32::from(e.mem.u16(entry + 4));
                for index in [second, third, next] {
                    append_index(e, array, index.wrapping_sub(vertex_base));
                }
                first = second;
                second = third;
                third = next;
                run = run.wrapping_add(1);
                triangle = triangle.wrapping_add(1);
            } else {
                run = 0;
            }
            if (first & 0xffff) >= part_vertex_limit(e, record, vertex_base)
                || (triangle & 0xffff) >= e.mem.u32(shapes + 8)
            {
                break;
            }
        }
        let part = PartSource {
            shapes,
            record,
            array,
            vertex_base,
            triangles: triangle.wrapping_sub(previous_triangles),
        };
        build_subpart_geometry(e, this, node, colour, &part);
        previous_triangles = triangle & 0xffff;
        vertex_base = vertex_base.wrapping_add(u32::from(e.mem.u16(record + 4)));
    }
}

fn child_at(e: &Engine, node: u32, index: u32) -> u32 {
    let array = e.mem.u32(node + 0xa0);
    e.mem.u32(array + 4 * index)
}

fn child_count(e: &mut Engine, this: u32) -> u32 {
    let container = container_of(e, this);
    if container == 0 {
        return 0;
    }
    e.vcall(container, 4, &args![]).u32()
}

fn child_entry(e: &mut Engine, this: u32, offset: u32) -> u32 {
    if this == 0 {
        return 0;
    }
    let shape = e.mem.u32(this + 8);
    if shape == 0 {
        return 0;
    }
    let children = e.mem.u32(shape + 0x18);
    e.mem.u32(children.wrapping_add(offset))
}

fn child_wrapper(e: &mut Engine, this: u32, offset: u32) -> u32 {
    let entry = child_entry(e, this, offset);
    if entry == 0 {
        return 0;
    }
    e.mem.u32(entry + 8)
}

fn collision_child_count(e: &Engine, node: u32) -> u32 {
    u32::from(e.mem.u16(node + 0xa6))
}

pub(crate) fn collision_release_fixed_string(e: &mut Engine, handle: u32) {
    if handle != e.global::<u32>(COLLISION_EMPTY_FIXED_STRING) {
        e.call(
            COLLISION_INTERLOCKED_DECREMENT,
            &args![handle.wrapping_sub(8)],
        );
    }
}

pub(crate) fn collision_release_reference(e: &mut Engine, object: u32) {
    if object != 0
        && e.call(
            COLLISION_INTERLOCKED_DECREMENT,
            &args![object.wrapping_add(4)],
        )
        .u32()
            == 0
    {
        e.vcall(object, 4, &args![]);
    }
}

fn container_of(e: &mut Engine, this: u32) -> u32 {
    if this != 0 {
        let shape = e.mem.u32(this + 8);
        if shape != 0 {
            return shape + 0x10;
        }
    }
    0
}

pub(in crate::havok) fn derives_from(e: &mut Engine, object: u32, rtti: u32) -> bool {
    let mut node = e.vcall(object, 8, &args![]).u32();
    while node != 0 {
        if node == rtti {
            return true;
        }
        node = e.mem.u32(node + 4);
    }
    false
}

fn empty_cinfo_arrays(e: &mut Engine, base: u32, last_first: bool) {
    let order: Vec<u32> = if last_first {
        (0..12).rev().collect()
    } else {
        (0..12).collect()
    };
    for k in order {
        let element_size = if k == 4 { 1 } else { 4 };
        empty_hk_array(e, base + 0x24 + 12 * k, element_size);
    }
}

fn empty_hk_array(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff) * element_size],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}

fn fld(e: &Engine, address: u32) -> f64 {
    f64::from(e.mem.f32(address))
}

fn allocate_wrapper_data(e: &mut Engine) -> u32 {
    {
        let parameters = args![];
        e.inline_helper().call(0x00cc_b9a0, &parameters).u32()
    }
}

fn hide_debug_display(e: &mut Engine, this: Ptr<BhkNiCollisionObject>) {
    let scene = e.get(this, BhkNiCollisionObject::m_pkSceneObject).addr();
    let mut node = if scene != 0 {
        e.vcall(scene, 0xc, &args![]).u32()
    } else {
        0
    };
    let body = e.get(this, BhkNiCollisionObject::spWorldObject);
    if !body.is_null() {
        e.vcall(body.addr(), 0xd0, &args![]);
    }
    if node == 0 {
        node = e.mem.u32(scene + 0x18);
    }
    if node != 0 {
        let count = collision_child_count(e, node);
        for index in 0..count {
            let child = child_at(e, node, index);
            let mut found = 0;
            if child != 0 {
                let handle = e
                    .call(COLLISION_FIXED_STRING_CREATE, &args![DEBUG_DISPLAY_NAME])
                    .u32();
                found = e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), handle);
                    engine_core::typed_call!(
                        crate::scene::FAMILY,
                        0x00a5_9e20,
                        crate::scene::node::object_by_name(
                            e,
                            crate::word_as(child),
                            crate::word_as(slot)
                        )
                    )
                    .addr()
                });
                collision_release_fixed_string(e, handle);
            }
            if found != 0 {
                let detached = e.with_stack(4, |e, out| {
                    e.vcall(node, 0xe4, &args![found, out]);
                    e.mem.u32(out.addr())
                });
                collision_release_reference(e, detached);
            }
        }
    }
    let flags = e.get(this, BhkNiCollisionObject::m_uFlags);
    e.set(this, BhkNiCollisionObject::m_uFlags, flags & 0xffef);
}

fn index_array_push(e: &mut Engine, array: u32, value: u16) {
    let index = u32::from(e.mem.u16(array + 0xa));
    if index >= u32::from(e.mem.u16(array + 8)) {
        let growth = u32::from(e.mem.u16(array + 0xe));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00a5_b790,
            crate::havok::shape_resources::resize_pointer_array(
                e,
                crate::word_as(array),
                crate::word_as(growth.wrapping_add(index))
            )
        );
    }
    let count = e.mem.u16(array + 0xc);
    if index >= u32::from(e.mem.u16(array + 0xa)) {
        e.mem.set_u16(array + 0xa, low_half(index + 1));
        if value != 0 {
            e.mem.set_u16(array + 0xc, count.wrapping_add(1));
        }
    } else {
        let data = e.mem.u32(array + 4);
        let old = e.mem.u16(data + 2 * index);
        if value != 0 {
            if old == 0 {
                e.mem.set_u16(array + 0xc, count.wrapping_add(1));
            }
        } else if old != 0 {
            e.mem.set_u16(array + 0xc, count.wrapping_add(0xffff));
        }
    }
    let data = e.mem.u32(array + 4);
    e.mem.set_u16(data + 2 * index, value);
}

fn liquid_swap_cinfo_words(e: &mut Engine, info: u32) {
    for offset in [8, 0xc, 0x10, 0x14] {
        let word = e.mem.u32(info + offset);
        e.mem.set_u32(info + offset, word.swap_bytes());
    }
}

fn load_old_mesh_shape(e: &mut Engine, this: Ptr<BhkNiTriStripsShape>, stream: u32, cinfo: u32) {
    let name = if e.mem.u8(stream + 8) == 0 {
        WARNING_DEFAULT_NAME
    } else {
        stream + 8
    };
    let stream_ptr = Ptr::<()>::new(stream);
    e.with_stack(0x200, |e, buffer| {
        e.with_stack(0xc, |e, ostream| {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_0500,
                crate::havok::components::hk_ostream_constructor(
                    e,
                    crate::word_as(ostream),
                    crate::word_as(buffer),
                    0x200u32,
                    1u32
                )
            );
            let mut chain = ostream.addr();
            for text in [
                WARNING_FILE,
                stream + 0xe0,
                WARNING_MIDDLE,
                name,
                WARNING_END,
            ] {
                chain = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cc_01c0,
                    crate::havok::operations::hkostream_query_offset(
                        e,
                        crate::word_as(chain),
                        crate::word_as(text)
                    )
                )
                .addr();
            }
            let logger = e.mem.u32(LOGGER);
            e.vcall(
                logger,
                0xc,
                &args![1u32, 0x234f_2250u32, buffer, WARNING_SOURCE, 0xaau32],
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_00e0,
                crate::havok::methods::hk_ostream_destruct(e, crate::word_as(ostream))
            );
        });
    });
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d610, crate::nimain::object::load_binary(e, crate::word_as(this), crate::word_as(stream_ptr)); registers this, stream_ptr);
    e.with_stack(0xc0, |e, block| {
        let base = block.addr();
        typed_call!(
            super::FAMILY,
            0x00ca_7310,
            super::entity_simulation::bhknitristripsshape_initialize_offset(e, block)
        );
        let io = e.mem.u32(stream + 0x24c);
        let function = e.mem.u32(io + 8);
        let read = e
            .call(function, &args![io, base, 0xc0u32, 0u32, 0u32])
            .u32();
        let total = e.mem.u32(io + 4);
        e.mem.set_u32(io + 4, total.wrapping_add(read));
        empty_cinfo_arrays(e, base, false);
        let swap = e.mem.u8(stream + 0x1e5) != 1;
        let mut material = e.mem.u32(base);
        if swap {
            material = material.swap_bytes();
            let second = e.mem.u32(base + 4).swap_bytes();
            e.mem.set_u32(base, material);
            e.mem.set_u32(base + 4, second);
        }
        let radius = x87_quiet_bits(e.mem.u32(base + 4));
        e.mem.set_u32(cinfo + 4, radius);
        if swap {
            for offset in [0x10u32, 0x14, 0x18, 0x1c] {
                let word = e.mem.u32(base + offset).swap_bytes();
                e.mem.set_u32(base + offset, word);
            }
        }
        if (material as i32) >= 0x24 {
            material = 0;
            e.mem.set_u32(base, 0);
        }
        e.set(this, BhkNiTriStripsShape::eMaterial, material);
        e.mem.set_u32(cinfo, 0);
        let constant = x87_quiet_bits(e.mem.u32(CINFO_FLOAT));
        e.mem.set_u32(cinfo + 4, constant);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_4670,
            crate::nimain::stream::read_multiple_link_ids(e, stream_ptr.cast())
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00ca_73c0,
            crate::havok::shape_resources::destroy_mesh_block(e, block)
        );
    });
}

fn map_get(e: &mut Engine, key: u32) -> u32 {
    e.with_stack(4, |e, out| {
        e.mem.set_u32(out.addr(), 0);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a5_3c30,
            crate::animation::sequence_map::pointer_map_get_at(e, Ptr::new(TARGET_MAP), key, out)
        );
        e.mem.u32(out.addr())
    })
}

fn mulps_lane(first: u32, second: u32) -> u32 {
    if f32::from_bits(first).is_nan() {
        x87_quiet_bits(first)
    } else if f32::from_bits(second).is_nan() {
        x87_quiet_bits(second)
    } else {
        (f32::from_bits(first) * f32::from_bits(second)).to_bits()
    }
}

fn named_object_float_is_positive(e: &mut Engine, node: Ptr, name: u32, offset: u32) -> bool {
    if node.is_null() {
        return false;
    }
    let mut target = node.addr();
    if name != 0 {
        let handle = e.call(COLLISION_FIXED_STRING_CREATE, &args![name]).u32();
        let found = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), handle);
            e.vcall(node.addr(), 0x9c, &args![slot]).u32()
        });
        collision_release_fixed_string(e, handle);
        if found != 0 {
            target = found;
        }
    }
    0.0 < e.mem.f32(target + offset)
}

fn part_count(e: &Engine, this: u32) -> u32 {
    if this != 0 {
        let havok = e.mem.u32(this + 8);
        if havok != 0 {
            return e.mem.u32(havok + 0xa0);
        }
    }
    0
}

pub(in crate::havok) fn part_material(e: &Engine, record: u32) -> u32 {
    let data = e.mem.u32(record);
    if data == 0 {
        0
    } else {
        u32::from(e.mem.u16(data + 0xc) >> 6) & 0x1f
    }
}

pub(in crate::havok) fn part_record(e: &Engine, this: u32, index: u32) -> u32 {
    if this != 0 {
        let havok = e.mem.u32(this + 8);
        if havok != 0 {
            return e.mem.u32(havok + 0x98).wrapping_add(index.wrapping_mul(8));
        }
    }
    EMPTY_SUBPART
}

fn part_vertex_limit(e: &Engine, record: u32, vertex_base: u32) -> u32 {
    (vertex_base & 0xffff).wrapping_add(e.mem.u32(record + 4))
}

fn push_word(e: &mut Engine, array: u32, value: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let size = e.mem.u32(array + 4);
    if size == e.mem.u32(array + 8) & CAPACITY_MASK {
        let heap = e.mem.u32(router + 0x10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(heap),
                crate::word_as(array),
                crate::word_as(4u32)
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem.set_u32(data + size * 4, value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

fn release_array(e: &mut Engine, heap: u32, array: u32) {
    let capacity = e.mem.u32(array + 8);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(heap, 0x10, &args![data, (capacity & CAPACITY_MASK) * 4]);
    }
}

fn release_ni_object(e: &mut Engine, object: u32) {
    let count = e
        .call(
            EXTENDED_INTERLOCKED_DECREMENT,
            &args![object.wrapping_add(4)],
        )
        .i32();
    if count == 0 {
        e.vcall(object, 4, &args![]);
    }
}

fn release_reference(e: &mut Engine, object: u32) {
    if object != 0
        && e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
            .u32()
            == 0
    {
        e.vcall(object, 4, &args![]);
    }
}

fn reserve_array(e: &mut Engine, array: u32, wanted: i32) {
    let heap = allocator(e);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = if wanted < doubled { doubled } else { wanted };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(heap),
                crate::word_as(array),
                crate::word_as(new_capacity as u32),
                crate::word_as(4u32)
            )
        );
    }
}

fn saturating_times(a: u32, b: u32) -> u32 {
    a.saturating_mul(b)
}

fn save_binary_in_frame(e: &mut Engine, this: Ptr, stream: u32, frame: u32) {
    let me = this.addr();
    let info = e.vcall(me, 0xb4, &args![frame + 0x17]).u32();
    let shapes = info + 4;
    let words = info + 0x10;
    let shapes_data = e.mem.u32(info + 4);
    e.mem.set_u32(info + 4, 0);
    let shapes_size = e.mem.u32(info + 8);
    e.mem.set_u32(info + 8, 0);
    let shapes_capacity = e.mem.u32(info + 0xc);
    e.mem.set_u32(info + 0xc, EMPTY_CAPACITY);
    let local = frame + 0x2c;
    let words_data = e.mem.u32(info + 0x10);
    e.mem.set_u32(info + 0x10, 0);
    let words_size = e.mem.u32(info + 0x14);
    e.mem.set_u32(info + 0x14, 0);
    let words_capacity = e.mem.u32(info + 0x18);
    e.mem.set_u32(info + 0x18, EMPTY_CAPACITY);
    e.mem.set_u32(local, words_data);
    e.mem.set_u32(local + 4, words_size);
    e.mem.set_u32(local + 8, words_capacity);
    if e.mem.u8(stream + 0x1e4) != 1 {
        let size = e.vcall(me, 0xa8, &args![]).u32();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_0930,
            crate::havok::methods::bhk_stream_swap_hk_array(
                e,
                crate::word_as(info),
                crate::word_as(size),
                crate::word_as(words)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_0930,
            crate::havok::methods::bhk_stream_swap_hk_array(
                e,
                crate::word_as(info),
                crate::word_as(size),
                crate::word_as(shapes)
            )
        );
    }
    let io = e.mem.u32(stream + 0x250);
    let count = frame + 0x1c;
    e.mem.set_u32(count, shapes_size);
    e.mem.set_u32(frame + 0x18, io);
    let size_slot = frame + 0x24;
    e.mem.set_u32(size_slot, 4);
    let writer = e.mem.u32(io + 0xc);
    let done = e
        .call(writer, &args![io, count, 4u32, size_slot, 1u32])
        .u32();
    let position = e.mem.u32(io + 4);
    e.mem.set_u32(io + 4, position.wrapping_add(done));
    for index in 0..shapes_size {
        let entry = e.mem.u32(shapes_data + index * 4);
        let shape = if entry != 0 { e.mem.u32(entry + 8) } else { 0 };
        e.vcall(stream, 0x30, &args![shape]);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4d50,
        crate::havok::shape_queries_and_streams::bhkshape_query::bhk_shape_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_0e90, crate::havok::shape_queries_and_streams::bhkstream_shape_actions::bhk_stream_save_binary_ov3(e,crate::word_as(stream),crate::word_as(local)));
    if e.mem.u8(stream + 0x1e4) != 1 {
        let size = e.vcall(me, 0xa8, &args![]).u32();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_0930,
            crate::havok::methods::bhk_stream_swap_hk_array(
                e,
                crate::word_as(info),
                crate::word_as(size),
                crate::word_as(words)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_0930,
            crate::havok::methods::bhk_stream_swap_hk_array(
                e,
                crate::word_as(info),
                crate::word_as(size),
                crate::word_as(shapes)
            )
        );
    }
    let heap = allocator(e);
    e.mem.set_u32(local + 4, 0);
    release_array(e, heap, local);
    e.mem.set_u32(local, 0);
    e.mem.set_u32(local + 8, EMPTY_CAPACITY);
    let heap = allocator(e);
    if (shapes_capacity as i32) >= 0 {
        e.vcall(
            heap,
            0x10,
            &args![shapes_data, (shapes_capacity & CAPACITY_MASK) * 4],
        );
    }
}

fn set_viewer_string_inline(e: &mut Engine, strings: u32, text: u32) {
    let index = u32::from(e.mem.u16(strings + 0xa));
    if index >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(strings),
                crate::word_as(step + index)
            )
        );
    }
    let data = e.mem.u32(strings + 4);
    let size = u32::from(e.mem.u16(strings + 0xa));
    let present = e.mem.u16(strings + 0xc);
    if index >= size {
        e.mem.set_u16(strings + 0xa, low_half(index + 1));
        if text != 0 {
            e.mem.set_u16(strings + 0xc, present.wrapping_add(1));
        }
    } else {
        let old = e.mem.u32(data + index * 4);
        if text != 0 {
            if old == 0 {
                e.mem.set_u16(strings + 0xc, present.wrapping_add(1));
            }
        } else if old != 0 {
            e.mem.set_u16(strings + 0xc, present.wrapping_add(0xffff));
        }
    }
    e.mem.set_u32(data + index * 4, text);
}

fn show_debug_display(e: &mut Engine, this: Ptr<BhkNiCollisionObject>) {
    let body = e.get(this, BhkNiCollisionObject::spWorldObject).addr();
    if body == 0 {
        return;
    }
    let havok_object = e.mem.u32(body + 8);
    let filter_word = if havok_object != 0 {
        e.mem.u32(havok_object + 0x2c)
    } else {
        0
    };
    if filter_word & 0x7f == 0x11 {
        return;
    }
    let scene = e.get(this, BhkNiCollisionObject::m_pkSceneObject).addr();
    let mut node = if scene != 0 {
        e.vcall(scene, 0xc, &args![]).u32()
    } else {
        0
    };
    if node == 0 {
        node = e.mem.u32(scene + 0x18);
    }
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xacu32)
    );
    let display = if memory != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00a5_ecb0,
            crate::scene::node::node_new(e, crate::word_as(memory), 0u32)
        )
        .addr()
    } else {
        0
    };
    e.with_stack(4, |e, name| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(name),
                crate::word_as(DEBUG_DISPLAY_NAME)
            )
        );
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(display), crate::word_as(name)); registers display, name);
        let handle = e.mem.u32(name.addr());
        collision_release_fixed_string(e, handle);
    });
    if node != 0 {
        let scale = e.mem.f32(node + 0x98);
        let inverse = if scale.is_nan() {
            x87_quiet(scale)
        } else {
            to_float(1.0f64 / f64::from(scale))
        };
        e.mem.set_f32(display + 0x64, inverse.abs());
        e.vcall(node, 0xdc, &args![display, 1u32]);
        with_zero_update_data(e, |e, data| {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(display), crate::word_as(data))
            );
        });
    }
    let geometry = e.vcall(body, 0xcc, &args![display]).u32();
    let held = e.mem.alloc(4);
    e.mem.set_u32(held, geometry);
    if geometry != 0 {
        e.call(COLLISION_INTERLOCKED_INCREMENT, &args![geometry + 4]);
        if node != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x00a5_a040,
                crate::scene::properties::update_properties(e, crate::word_as(geometry))
            );
            with_zero_update_data(e, |e, data| {
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_9c60,
                    crate::scene::walk::update(e, crate::word_as(geometry), crate::word_as(data))
                );
            });
        }
    } else if node != 0 && display != 0 {
        e.with_stack(4, |e, out| {
            e.vcall(node, 0xe4, &args![display, out]);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(out))
            );
        });
    }
    let flags = e.get(this, BhkNiCollisionObject::m_uFlags);
    e.set(this, BhkNiCollisionObject::m_uFlags, flags | 0x10);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(held))
    );
    e.mem.free(held);
}

fn store_splat(e: &mut Engine, address: u32, bits: u32) {
    assert_aligned(address);
    for word in 0..4 {
        e.mem.set_u32(address + 4 * word, bits);
    }
}

fn stream_flags(
    e: &mut Engine,
    stream_io: u32,
    function_slot: u32,
    this: Ptr<BhkNiCollisionObject>,
) {
    let function = e.mem.u32(stream_io + function_slot);
    let moved = e.with_stack(4, |e, size| {
        e.mem.set_u32(size.addr(), 2);
        e.call(
            function,
            &args![stream_io, this.addr() + 0xc, 2u32, size, 1u32],
        )
        .u32()
    });
    let total = e.mem.u32(stream_io + 4);
    e.mem.set_u32(stream_io + 4, total.wrapping_add(moved));
}

pub(in crate::havok) fn stream_transfer(
    e: &mut Engine,
    object: u32,
    function_offset: u32,
    buffer: u32,
    size: u32,
    length: Option<u32>,
    flag: u32,
) {
    let function = e.mem.u32(object + function_offset);
    let moved = match length {
        Some(initial) => e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), initial);
            e.call(function, &args![object, buffer, size, cell, flag])
                .u32()
        }),
        None => e
            .call(function, &args![object, buffer, size, 0u32, flag])
            .u32(),
    };
    let position = e.mem.u32(object + 4);
    e.mem.set_u32(object + 4, position.wrapping_add(moved));
}

pub(crate) fn strips_allocate_aligned(e: &mut Engine, size: u32) -> u32 {
    let raw = e
        .call(
            EXTENDED_MEMORY_MANAGER_ALLOCATE,
            &args![STRIPS_MEMORY_MANAGER, size],
        )
        .u32();
    let shift = 0x10 - (raw & 0xf) as u8;
    let block = raw.wrapping_add(u32::from(shift));
    e.mem.set_u8(block.wrapping_sub(1), shift);
    block
}

fn swap_cinfo_words(e: &mut Engine, cinfo: u32) {
    for offset in [4u32, 0x20, 0x24, 0x28, 0x2c] {
        let word = e.mem.u32(cinfo + offset);
        e.mem.set_u32(cinfo + offset, word.swap_bytes());
    }
}

fn update_holder(e: &mut Engine, this: Ptr<BhkLiquidAction>, holder: u32, step: f32) {
    e.with_stack(0xc0 + 0x10, |e, raw| {
        let frame = (raw.addr() + 0xf) & !0xf;
        update_holder_in_frame(e, this, holder, step, frame);
    });
}

fn update_holder_in_frame(
    e: &mut Engine,
    this: Ptr<BhkLiquidAction>,
    holder: u32,
    step: f32,
    frame: u32,
) {
    let me = this.addr();
    let mut force = [
        f32::from_bits(e.mem.u32(ZERO_VECTOR)),
        f32::from_bits(e.mem.u32(ZERO_VECTOR + 4)),
        f32::from_bits(e.mem.u32(ZERO_VECTOR + 8)),
    ];
    if e.get(this, BhkLiquidAction::pTargetObject) == 0 {
        let hk_object = e.mem.u32(holder + 8);

        let out = frame + 0x30;
        let found = e
            .call(GET_PROPERTY, &args![out, hk_object, PROPERTY_ID])
            .u32();
        let value = e.mem.u32(found);
        if value != 0 {
            let reference = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0065_3290,
                crate::dispatch::scene::cast(e, crate::word_as(value), crate::word_as(FIND_KEY))
            )
            .addr();
            if reference != 0 {
                let node = e.mem.u32(reference + 8);
                if node != 0 {
                    let target = e.mem.u32(node + 0x18);
                    if target != 0 {
                        typed_call!(
                            crate::havok::FAMILY,
                            0x00cb_cbd0,
                            crate::havok::shape_resources::bhk_liquid_action_set_target_object(
                                e, this, target
                            )
                        );
                    }
                }
            }
        }
    }
    let position = frame + 0x54;
    let velocity = frame + 0x80;
    let first_point = frame + 0x90;
    let second_point = frame + 0xa0;
    let vector = e.vcall(holder, 0xd4, &args![frame + 0x70]).u32();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8620,
        crate::cell_refs::tes_p2::fn_00458620(e, crate::word_as(position), crate::word_as(vector))
    );
    let body = e.mem.u32(holder + 8);
    let mut gravity_flag = e.mem.u8(GRAVITY_FLAG);
    let mut stick_point_found = false;
    let source = if body != 0 {
        body + 0x1b0
    } else {
        DEFAULT_VECTOR
    };
    let bytes = e.mem.bytes(source, 16);
    e.mem.write(velocity, &bytes);
    if body != 0
        && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_c380,
            crate::havok::methods::hkpentity_get_offset(e, crate::word_as(body))
        ))
        .u32()
            != 0
    {
        let stick = me + 0x24;
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_90c0,
            crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(
                e,
                crate::word_as(stick),
                crate::word_as(ZERO_VECTOR)
            )
        ) && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_90c0,
            crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(
                e,
                crate::word_as(stick),
                crate::word_as(ZERO_VECTOR)
            )
        ) {
            let mut index = 0i32;
            loop {
                let count = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_c380,
                    crate::havok::methods::hkpentity_get_offset(e, crate::word_as(body))
                );
                if index >= count {
                    break;
                }
                let item = typed_call!(
                    super::FAMILY,
                    0x00c9_c390,
                    super::simulation_operations::hkpentity_get(e, Ptr::new(body), index)
                );
                let owner = e.mem.u32(item + 0xc);
                if e.vcall(owner, 0x20, &args![]).u32() == 0xb {
                    let first = e.mem.u32(item + 0x14);
                    let second = e.mem.u32(item + 0x18);
                    let layer_word = if first == body && second != 0 {
                        Some(e.mem.u32(second + 0x2c))
                    } else if second == body && first != 0 {
                        Some(e.mem.u32(first + 0x2c))
                    } else {
                        None
                    };
                    if let Some(layer_word) = layer_word {
                        let layer = layer_word & 0x7f;
                        let points = e.mem.u32(owner + 0x28);
                        if (layer == 1 || layer == 0xd) && e.mem.u16(points + 4) != 0 {
                            let last = typed_call!(
                                crate::havok::FAMILY,
                                0x00cb_c8f0,
                                crate::havok::shape_resources::last_byte_index(
                                    e,
                                    Ptr::new(owner),
                                    0
                                )
                            ) as u32
                                & 0xffff;
                            let data = e.mem.u32(owner + 0xc);
                            let entry = u32::from(e.mem.u8(data + last)) << 5;
                            let source = points + entry + 0x30;
                            let bytes = e.mem.bytes(source, 16);
                            e.mem.write(first_point, &bytes);
                            let bytes = e.mem.bytes(source + 0x10, 16);
                            e.mem.write(second_point, &bytes);
                            if e.global::<f32>(HALF_FLOAT) > e.mem.f32(frame + 0xa8) {
                                engine_core::typed_call!(
                                    crate::cell_refs::FAMILY,
                                    0x0045_8620,
                                    crate::cell_refs::tes_p2::fn_00458620(
                                        e,
                                        crate::word_as(stick),
                                        crate::word_as(first_point)
                                    )
                                );
                                typed_call!(crate::cell_refs::FAMILY, 0x004a_3970, crate::cell_refs::reference_lifecycle::bgsdecalmanager_initialize(e, Ptr::new(me + 0x30), Ptr::new(second_point)));
                                let zero = e.mem.u32(ZERO_FLOAT);
                                for lane in 0..4 {
                                    e.mem.set_u32(velocity + 4 * lane, zero);
                                }
                            }
                        }
                    }
                }
                index += 1;
                if !engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_90c0,
                    crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(
                        e,
                        crate::word_as(stick),
                        crate::word_as(ZERO_VECTOR)
                    )
                ) {
                    break;
                }
            }
        }
    }
    let stick = [
        e.mem.f32(me + 0x24),
        e.mem.f32(me + 0x28),
        e.mem.f32(me + 0x2c),
    ];
    let zero = [
        e.mem.f32(ZERO_VECTOR),
        e.mem.f32(ZERO_VECTOR + 4),
        e.mem.f32(ZERO_VECTOR + 8),
    ];
    let factor_source = if stick[0] == zero[0] && stick[1] == zero[1] && stick[2] == zero[2] {
        FACTOR_FLOAT_RESTING
    } else {
        let to_stick = [
            to_float(f64::from(stick[0]) - fld(e, position)),
            to_float(f64::from(stick[1]) - fld(e, position + 4)),
            to_float(f64::from(stick[2]) - fld(e, position + 8)),
        ];
        gravity_flag = 1;
        stick_point_found = true;
        let (tx, ty, tz) = (
            f64::from(to_stick[0]),
            f64::from(to_stick[1]),
            f64::from(to_stick[2]),
        );
        let squared = ((x87_step(tx) * tx + x87_step(ty) * ty) + x87_step(tz) * tz).single();
        let length = to_float(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_6040,
            crate::crt::math::ci_sqrt(e, f64::from(squared))
        ));
        if length > e.global::<f32>(ZERO_FLOAT) {
            let normal = [fld(e, me + 0x30), fld(e, me + 0x34), fld(e, me + 0x38)];
            let along = ((x87_step(normal[1]) * ty + x87_step(normal[0]) * tx)
                + x87_step(normal[2]) * tz)
                .single();
            for lane in 0..3 {
                let part = to_float(normal[lane] * f64::from(along));
                force[lane] = to_float(f64::from(force[lane]) + f64::from(part));
            }
        }
        FACTOR_FLOAT_MOVING
    };
    let factor_value = x87_quiet(e.mem.f32(factor_source));
    let scaled = ((x87_step(f64::from(factor_value)) * e.global::<f64>(SPEED_FACTOR_DOUBLE))
        * f64::from(step))
    .single();
    let decay = to_float(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_ae6c,
        crate::crt::math_a::ci_exp(e, f64::from(scaled))
    ));
    let decay = x87_quiet(decay);
    let mut lanes = [0f32; 4];
    for (lane, value) in (0u32..).zip(lanes.iter_mut()) {
        *value = e.mem.f32(velocity + 4 * lane) * decay;
    }
    if gravity_flag != 0 {
        let zero_bits = e.mem.u32(ZERO_FLOAT);
        let pull = ((-x87_step(f64::from(step)) * fld(e, GRAVITY_SCALE_A))
            * fld(e, GRAVITY_SCALE_B))
        .single();
        let pull = x87_quiet(pull);
        let gravity = [
            f32::from_bits(zero_bits),
            f32::from_bits(zero_bits),
            pull,
            f32::from_bits(zero_bits),
        ];

        #[allow(clippy::assign_op_pattern)]
        for lane in 0..4 {
            lanes[lane] = gravity[lane] + lanes[lane];
        }
    }
    for (lane, value) in (0u32..).zip(lanes.iter()) {
        e.mem.set_f32(velocity + 4 * lane, *value);
    }
    let rigid_body = e.mem.u32(holder + 8);
    if rigid_body != 0 {
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words holder);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0056_16d0,
            crate::havok::keyframe::rigid_set_linear_velocity(
                e,
                crate::word_as(rigid_body),
                crate::word_as(velocity)
            )
        );
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words holder);
    }
    let target = e.get(this, BhkLiquidAction::pTargetObject);
    let list = map_get(e, target);
    if list != 0 {
        update_neighbours(e, this, list, frame, stick_point_found, &mut force);
    }
    update_stick_force(e, this, &mut force);
    let scale = fld(e, FORCE_SCALE);
    let result = [
        to_float(f64::from(force[0]) * scale),
        to_float(f64::from(force[1]) * scale),
        to_float(f64::from(force[2]) * scale),
        0.0,
    ];
    let hk_object = e.mem.u32(me + 8);
    for (lane, value) in (0u32..).zip(result.iter()) {
        e.mem.set_f32(hk_object + 0x20 + 4 * lane, *value);
    }
    if !(force[0] == zero[0] && force[1] == zero[1] && force[2] == zero[2]) {
        let rigid_body = e.mem.u32(holder + 8);
        if rigid_body != 0 {
            engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words holder);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_c1d0,
                crate::havok::bodies::activate(e, crate::word_as(rigid_body))
            );
            engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words holder);
        }
    }
}

fn update_neighbours(
    e: &mut Engine,
    this: Ptr<BhkLiquidAction>,
    list: u32,
    frame: u32,
    stick_point_found: bool,
    force: &mut [f32; 3],
) {
    let me = this.addr();
    let position = [
        e.mem.f32(frame + 0x54),
        e.mem.f32(frame + 0x58),
        e.mem.f32(frame + 0x5c),
    ];
    let mut node = list;
    loop {
        if e.mem.u32(node + 4) == 0 && e.mem.u32(node) == 0 {
            break;
        }
        let item = e.mem.u32(node);
        let hk_object = if item != 0 { e.mem.u32(item + 8) } else { 0 };
        let other = if hk_object != 0 {
            e.mem.u32(hk_object + 0x18)
        } else {
            0
        };
        let other_holder = if other != 0 {
            e.mem.u32(other + 0xc)
        } else {
            0
        };
        let vector = e.vcall(other_holder, 0xd4, &args![frame + 0x90]).u32();
        let scale = fld(e, NEIGHBOR_VELOCITY_SCALE);
        let moved = [
            to_float(fld(e, vector) * scale),
            to_float(fld(e, vector + 4) * scale),
            to_float(fld(e, vector + 8) * scale),
        ];
        let away = frame + 0x20;
        for (lane, (here, there)) in (0u32..).zip(position.iter().zip(&moved)) {
            let difference = to_float(f64::from(*here) - f64::from(*there));
            e.mem.set_f32(away + 4 * lane, difference);
        }
        let length = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7910,
            crate::cell_refs::tes::ni_point3_unitize_get_length(e, crate::word_as(away))
        );
        let distance = fld(e, me + 0x14);
        if length > 0.0 && (x87_step(distance) + distance).value() > f64::from(length) {
            let ratio = ((x87_step(distance) - f64::from(length))
                / (x87_step(distance) * fld(e, NEIGHBOR_RANGE_SCALE)))
            .single();
            let mut ratio = x87_quiet(ratio);
            if f64::from(ratio) > e.global::<f64>(CLAMP_HIGH_DOUBLE) {
                ratio = 1.0;
            }
            if f64::from(ratio) < e.global::<f64>(CLAMP_LOW_DOUBLE) {
                ratio = x87_quiet(e.global::<f32>(NEGATIVE_HALF_FLOAT));
            }
            let strength = to_float(fld(e, me + 0x18) * f64::from(ratio));
            let mut pushed = [0f32; 3];
            for (lane, value) in (0u32..).zip(pushed.iter_mut()) {
                *value = to_float(fld(e, away + 4 * lane) * f64::from(strength));
            }
            if stick_point_found {
                let normal = [fld(e, me + 0x30), fld(e, me + 0x34), fld(e, me + 0x38)];
                let along = ((x87_step(normal[1]) * f64::from(pushed[1])
                    + x87_step(f64::from(pushed[0])) * normal[0])
                    + x87_step(normal[2]) * f64::from(pushed[2]))
                .single();
                for lane in 0..3 {
                    let part = to_float(normal[lane] * f64::from(along));
                    pushed[lane] = to_float(f64::from(pushed[lane]) - f64::from(part));
                }
            }
            for lane in 0..3 {
                force[lane] = to_float(f64::from(pushed[lane]) + f64::from(force[lane]));
            }
        }
        node = e.mem.u32(node + 4);
        if node == 0 {
            break;
        }
    }
}

fn update_stick_force(e: &mut Engine, this: Ptr<BhkLiquidAction>, force: &mut [f32; 3]) {
    let me = this.addr();
    let target = e.get(this, BhkLiquidAction::pTargetObject);
    if target == 0 {
        return;
    }
    let negated = f32::from_bits(x87_quiet_bits(e.mem.u32(me + 0x1c)) ^ 0x8000_0000);
    let direction = [
        fld(e, STICK_DIRECTION),
        fld(e, STICK_DIRECTION + 4),
        fld(e, STICK_DIRECTION + 8),
    ];
    let mut scaled = [0f64; 3];
    for lane in 0..3 {
        scaled[lane] = f64::from(to_float(f64::from(negated) * direction[lane]));
    }
    let matrix = |e: &Engine, row: u32, column: u32| fld(e, target + 0x68 + row * 12 + column * 4);
    let mut rotated = [0f32; 3];
    for (row, value) in (0u32..).zip(rotated.iter_mut()) {
        let first = matrix(e, row, 0) * scaled[0] + matrix(e, row, 1) * scaled[1];
        *value = (x87_step(first) + x87_step(matrix(e, row, 2)) * scaled[2]).single();
    }
    let decayed = (x87_step(fld(e, me + 0x1c)) * e.global::<f64>(STICK_DECAY_DOUBLE)).single();
    e.mem.set_f32(me + 0x1c, decayed);
    for lane in 0..3 {
        force[lane] = to_float(f64::from(rotated[lane]) + f64::from(force[lane]));
    }
}

fn with_zero_update_data<R>(e: &mut Engine, f: impl FnOnce(&mut Engine, Ptr) -> R) -> R {
    e.with_stack(0xc, f)
}

fn write_stream_bytes(e: &mut Engine, stream: u32, data: u32, size: u32) {
    let io = e.mem.u32(stream + 0x250);
    let function = e.mem.u32(io + 0xc);
    let written = e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), size);
        e.call(function, &args![io, data, size, cell, 1u32]).u32()
    });
    let total = e.mem.u32(io + 4);
    e.mem.set_u32(io + 4, total.wrapping_add(written));
}

fn write_stream_word(e: &mut Engine, stream: u32, value: u32) {
    let io = e.mem.u32(stream + 0x250);
    let function = e.mem.u32(io + 0xc);
    let written = e.with_stack(8, |e, cells| {
        e.mem.set_u32(cells.addr(), value);
        e.mem.set_u32(cells.addr() + 4, 4);
        e.call(function, &args![io, cells, 4u32, cells.addr() + 4, 1u32])
            .u32()
    });
    let total = e.mem.u32(io + 4);
    e.mem.set_u32(io + 4, total.wrapping_add(written));
}

// Typed from 00a5b790
pub fn resize_pointer_array(e: &mut Engine, this: Ptr, new_size: u32) {
    let array = this.addr();
    if new_size == u32::from(e.mem.u16(array + 8)) {
        return;
    }
    let size = e.mem.u16(array + 0xa);
    if new_size < u32::from(size) {
        let data = e.mem.u32(array + 4);
        let mut index = low_half(new_size);
        if index < size {
            loop {
                let slot = data + u32::from(index) * 2;
                if e.mem.u16(slot) != 0 {
                    e.mem.set_u16(slot, 0);
                    let count = e.mem.u16(array + 0xc);
                    e.mem.set_u16(array + 0xc, count.wrapping_add(0xffff));
                }
                index = index.wrapping_add(1);
                if index >= e.mem.u16(array + 0xa) {
                    break;
                }
            }
        }
        e.mem.set_u16(array + 0xa, low_half(new_size));
    }
    let old = e.mem.u32(array + 4);
    e.mem.set_u16(array + 8, low_half(new_size));
    if new_size == 0 {
        e.mem.set_u32(array + 4, 0);
    } else {
        let bytes = u32::from(low_half(new_size)) * 2;
        let data = typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_1070,
            crate::dispatch::runtime_objects::allocate_bytes(e, bytes)
        )
        .addr();
        e.mem.set_u32(array + 4, data);
        let size = e.mem.u16(array + 0xa);
        for index in 0..u32::from(size) {
            let element = e.mem.u16(old + index * 2);
            e.mem.set_u16(data + index * 2, element);
        }
        for index in u32::from(size)..u32::from(e.mem.u16(array + 8)) {
            e.mem.set_u16(data + index * 2, 0);
        }
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(old))
    );
}

// Typed from 00c6b7b0
pub fn bhk_ni_collision_object_get_face_up(e: &mut Engine, node: Ptr, name: u32) -> bool {
    named_object_float_is_positive(e, node, name, 0x84)
}

// Typed from 00c6b860
pub fn named_object_scale_positive(e: &mut Engine, node: Ptr, name: u32) -> bool {
    named_object_float_is_positive(e, node, name, 0x88)
}

// Typed from 00c6b980
pub fn bhk_ni_collision_object_set_world_object(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
    body: Ptr,
) {
    let current = e.get(this, BhkNiCollisionObject::spWorldObject);
    if current == body {
        return;
    }
    if !current.is_null() {
        let havok_object = e.mem.u32(current.addr() + 8);
        if havok_object != 0 {
            engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words current);
            e.with_stack(8, |e, removed| {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_2a50, crate::havok::world_utilities::hkpworldobject_sdk::hkp_world_object_remove_property(e,crate::word_as(havok_object),crate::word_as(removed),crate::word_as(COLLISION_CLASS_RTTI)));
            });
            engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words current);
        }
    }
    let old = e.get(this, BhkNiCollisionObject::spWorldObject);
    if old != body {
        collision_release_reference(e, old.addr());
        e.set(this, BhkNiCollisionObject::spWorldObject, body);
        if !body.is_null() {
            e.call(COLLISION_INTERLOCKED_INCREMENT, &args![body.addr() + 4]);
        }
    }
    let attached = e.get(this, BhkNiCollisionObject::spWorldObject);
    if !attached.is_null() {
        let havok_object = e.mem.u32(attached.addr() + 8);
        if havok_object != 0 {
            engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words attached);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cd_2be0,
                crate::havok::world_utilities::hkpworldobject_sdk::hkp_world_object_add_property(
                    e,
                    crate::word_as(havok_object),
                    crate::word_as(COLLISION_CLASS_RTTI),
                    crate::word_as(this),
                    crate::word_as(0u32)
                )
            );
            engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words attached);
        }
    }
}

// Typed from 00c6ba30
pub fn copy_collision_members(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
    destination: Ptr<BhkNiCollisionObject>,
    process: Ptr,
) {
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00aa_1000,
        crate::animation::forwarding::ni_key_based_interpolator_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(destination),
            crate::word_as(process)
        )
    );
    let flags = e.get(this, BhkNiCollisionObject::m_uFlags);
    e.set(destination, BhkNiCollisionObject::m_uFlags, flags);
    let body = e.get(this, BhkNiCollisionObject::spWorldObject).addr();
    if body != 0 {
        e.call(COLLISION_INTERLOCKED_INCREMENT, &args![body + 4]);
        let map = e.mem.u32(process.addr());

        let clone = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), destination.addr());
            if engine_core::typed_call!(
                crate::animation::FAMILY,
                0x00a5_3c30,
                crate::animation::sequence_map::pointer_map_get_at(e, Ptr::new(map), body, slot)
            ) {
                e.mem.u32(slot.addr())
            } else {
                e.vcall(body, 0x48, &args![process]).u32()
            }
        });
        e.with_stack(4, |e, held| {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a5_f860,
                crate::dispatch::methods::interlocked_decrement_initialize(
                    e,
                    crate::word_as(held),
                    crate::word_as(clone)
                )
            );
            let held_object = e.mem.u32(held.addr());
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_b980,
                crate::havok::shape_resources::bhk_ni_collision_object_set_world_object(
                    e,
                    destination,
                    Ptr::new(held_object)
                )
            );
            collision_release_reference(e, held_object);
        });
        collision_release_reference(e, body);
    }
}

// Typed from 00c6bd00
pub fn bhk_ni_collision_object_reset_sim(e: &mut Engine, node: Ptr, recurse: u8) {
    if node.is_null() {
        return;
    }
    let collision = e.mem.u32(node.addr() + 0x1c);
    if collision != 0 {
        let as_collision = e.vcall(collision, 0x38, &args![]).u32();
        if as_collision != 0 {
            let flags = e.mem.u16(as_collision + 0xc);
            e.mem.set_u16(as_collision + 0xc, flags | 0x40);
        }
    }
    if recurse != 0 {
        let as_node = e.vcall(node.addr(), 0xc, &args![]).u32();
        if as_node != 0 {
            let mut remaining = collision_child_count(e, as_node);
            while remaining != 0 {
                let child = child_at(e, as_node, remaining - 1);
                remaining -= 1;
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_bd00,
                    crate::havok::shape_resources::bhk_ni_collision_object_reset_sim(
                        e,
                        Ptr::new(child),
                        1
                    )
                );
            }
        }
    }
}

// Typed from 00c6bd60
pub fn bhk_ni_collision_object_set_debug_display(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
    enable: bool,
) {
    let (context, previous) = enter_scope(e);
    let shown = (e.mem.u8(this.addr() + 0xc) >> 4) & 1 != 0;
    if !enable {
        if shown {
            hide_debug_display(e, this);
        }
    } else if !shown {
        show_debug_display(e, this);
    }
    e.mem.set_u32(context, previous);
}

// Typed from 00c6c110
pub fn bhk_ni_collision_object_synchronize_rec(e: &mut Engine, node: Ptr, flag: u32) {
    if node.is_null() {
        return;
    }
    let mut flag = flag;
    let collision = e.mem.u32(node.addr() + 0x1c);
    let collision_object = collision != 0 && e.vcall(collision, 0x38, &args![]).u32() != 0;
    if collision_object || low_byte(flag) != 0 {
        engine_core::typed_call!(
            crate::culling::FAMILY,
            0x00a6_8bf0,
            crate::culling::update::update_world_transform(e, crate::word_as(node))
        );
        with_zero_update_data(e, |e, data| {
            e.vcall(node.addr(), 0xb8, &args![data]);
        });
        flag = (flag & !0xff) | 1;
    }
    let as_node = e.vcall(node.addr(), 0xc, &args![]).u32();
    if as_node != 0 && collision_child_count(e, as_node) != 0 {
        let mut index = 0;
        loop {
            let child = child_at(e, as_node, index);
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_c110,
                crate::havok::shape_resources::bhk_ni_collision_object_synchronize_rec(
                    e,
                    Ptr::new(child),
                    flag
                )
            );
            let count = collision_child_count(e, as_node);
            index += 1;
            if index >= count {
                break;
            }
        }
    }
    e.vcall(node.addr(), 0xbc, &args![]);
}

// Typed from 00c6c1d0
pub fn bhk_ni_collision_object_q_keyframe(e: &mut Engine, this: Ptr<BhkNiCollisionObject>) -> bool {
    let body = e.get(this, BhkNiCollisionObject::spWorldObject);
    if body.is_null() {
        return true;
    }
    let havok_object = e.mem.u32(body.addr() + 8);
    let part = if havok_object != 0 {
        havok_object + 0x10
    } else {
        0
    };
    let owner = if e.mem.u8(part + 0x18) == 1 {
        part.wrapping_add(e.mem.i8(part + 0x10) as u32)
    } else {
        0
    };
    if owner == 0 {
        return true;
    }
    let kind = e.mem.u8(owner + 0xe8);
    kind == 4 || kind == 5
}

// Typed from 00c6c210
pub fn bhk_ni_collision_object_set_rigid_body_name(e: &mut Engine, node: Ptr) {
    if node.is_null() {
        return;
    }
    let collision = e.mem.u32(node.addr() + 0x1c);
    if collision != 0 {
        let as_collision = e.vcall(collision, 0x38, &args![]).u32();
        if as_collision != 0 && e.mem.u32(as_collision + 0x10) != 0 {
            let world_object = e.mem.u32(as_collision + 0x10);
            let accessor = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0065_3290,
                crate::dispatch::scene::cast(
                    e,
                    crate::word_as(world_object),
                    crate::word_as(RIGID_BODY_NAME_STATIC)
                )
            )
            .addr();
            if accessor != 0 {
                let name = e.mem.u32(node.addr() + 8);
                let target = e.mem.u32(accessor + 8) + 0x74;
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cb_0c10,
                    crate::havok::operations::hk_string_ptr_operator_assign(
                        e,
                        crate::word_as(target),
                        crate::word_as(name)
                    )
                );
            }
        }
    }
    let as_node = e.vcall(node.addr(), 0xc, &args![]).u32();
    if as_node != 0 {
        let count = collision_child_count(e, as_node);
        for index in 0..count {
            let child = child_at(e, as_node, index);
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_c210,
                crate::havok::shape_resources::bhk_ni_collision_object_set_rigid_body_name(
                    e,
                    Ptr::new(child)
                )
            );
        }
    }
}

// Typed from 00c6c330
pub fn bhk_ni_collision_object_load_binary(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
    stream: Ptr,
) {
    {
        let arg0 = this;
        let arg1 = stream;
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a8_0fd0, crate::nimain::collision_object::load_binary(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
    let stream_io = e.mem.u32(stream.addr() + 0x24c);
    stream_flags(e, stream_io, 8, this);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_45b0,
        crate::nimain::stream::read_link_id(e, stream.cast())
    );
}

// Typed from 00c6c380
pub fn bhk_ni_collision_object_save_binary(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
    stream: Ptr,
) {
    {
        let arg0 = this;
        let arg1 = stream;
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a8_1040, crate::nimain::collision_object::save_binary(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
    let stream_io = e.mem.u32(stream.addr() + 0x250);
    stream_flags(e, stream_io, 0xc, this);
    let body = e.get(this, BhkNiCollisionObject::spWorldObject);
    e.vcall(stream.addr(), 0x30, &args![body]);
}

// Typed from 00c6c430
pub fn bhk_ni_collision_object_add_viewer_strings(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
    strings: Ptr,
) {
    let (context, previous) = enter_scope(e);
    let array = strings.addr();
    {
        let arg0 = this;
        let arg1 = strings;
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a8_1160, crate::nimain::collision_object::add_viewer_strings(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
    let class_name = e.mem.u32(COLLISION_CLASS_RTTI);
    let text = e
        .call(COLLISION_NI_GET_VIEWER_STRING, &args![class_name])
        .u32();
    push_viewer_string(e, array, text);
    let body = e.get(this, BhkNiCollisionObject::spWorldObject);
    let text = e.with_stack(0x20, |e, buffer| {
        e.call(
            FORMAT_TEXT,
            &args![buffer, 0x20u32, FORMAT_WORLD_OBJECT, body],
        );
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d5e0, crate::nimain::viewer_strings::str_value(e, crate::word_as(NAME_WORLD_OBJECT), crate::word_as(buffer)); registers NAME_WORLD_OBJECT, buffer)
            .u32()
    });
    push_viewer_string(e, array, text);
    let flags = e.mem.u8(this.addr() + 0xc);
    for (name, bit) in [
        (NAME_ACTIVE, 0),
        (NAME_RESET, 6),
        (NAME_NOTIFY, 2),
        (NAME_SET_LOCAL, 3),
    ] {
        let text = e
            .call(
                NI_GET_VIEWER_STRING_BOOL,
                &args![name, u32::from((flags >> bit) & 1)],
            )
            .u32();
        push_viewer_string(e, array, text);
    }
    let keyframe = e.vcall(this.addr(), 0xb4, &args![]).u8();
    let text = e
        .call(
            NI_GET_VIEWER_STRING_BOOL,
            &args![NAME_KEYFRAME, u32::from(keyframe)],
        )
        .u32();
    push_viewer_string(e, array, text);
    let scene = e.get(this, BhkNiCollisionObject::m_pkSceneObject).addr();
    let face_down = scene != 0 && e.mem.f32(scene + 0x80) < 0.0;
    let text = e
        .call(
            NI_GET_VIEWER_STRING_BOOL,
            &args![NAME_FACE_DOWN, u32::from(face_down)],
        )
        .u32();
    push_viewer_string(e, array, text);
    e.mem.set_u32(context, previous);
}

// Typed from 00c8b000
pub fn bhk_list_shape_copy_members(e: &mut Engine, this: Ptr, clone: u32, process_info: u32) {
    let me = this.addr();
    let info = e.with_stack(4, |e, created| e.vcall(me, 0xb4, &args![created]).u32());
    let mut index = 0u32;
    while (index as i32) < (e.mem.u32(info + 8) as i32) {
        let entries = e.mem.u32(info + 4);
        let entry = e.mem.u32(entries + index * 4);
        if entry != 0 {
            let wrapper = e.mem.u32(entry + 8);
            if wrapper != 0 && !e.vcall(wrapper, 0xd0, &args![process_info]).bool() {
                let copy = e.vcall(wrapper, 0x48, &args![process_info]).u32();
                let shape = if copy != 0 { e.mem.u32(copy + 8) } else { 0 };
                let entries = e.mem.u32(info + 4);
                e.mem.set_u32(entries + index * 4, shape);
            }
        }
        index += 1;
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4df0,
        crate::havok::methods::bhk_shape_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process_info)
        )
    );
}

// Typed from 00c8b240
pub fn bhk_list_shape_register_streamables(e: &mut Engine, this: Ptr, stream: u32) -> u8 {
    let count = child_count(e, this.addr());
    for index in 0..count {
        let wrapper = child_wrapper(e, this.addr(), index * 0x10);
        if wrapper != 0 {
            e.vcall(wrapper, 0x54, &args![stream]);
        }
    }
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00aa_0ad0, crate::dispatch::forward::forward_31(e, crate::word_as(this), crate::word_as(stream)); registers this, stream).u8()
}

// Typed from 00c8b2b0
pub fn retain_wrappers(e: &mut Engine, this: Ptr) {
    let mut index = child_count(e, this.addr());
    while index != 0 {
        index -= 1;
        let wrapper = child_wrapper(e, this.addr(), index * 0x10);
        if wrapper != 0 {
            e.call(LIST_INTERLOCKED_INCREMENT, &args![wrapper + 4]);
        }
    }
}

// Typed from 00c8b310
pub fn release_wrappers(e: &mut Engine, this: Ptr) {
    let (word, saved) = enter_scope(e);
    let mut index = child_count(e, this.addr());
    while index != 0 {
        index -= 1;
        let wrapper = child_wrapper(e, this.addr(), index * 0x10);
        if wrapper != 0
            && e.call(LIST_INTERLOCKED_DECREMENT, &args![wrapper + 4])
                .u32()
                == 0
        {
            e.vcall(wrapper, 4, &args![]);
        }
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00c8b440
pub fn bhk_list_shape_can_share(e: &mut Engine, this: Ptr, process_info: u32) -> u8 {
    let mut result = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4ec0,
        crate::havok::world_shapes::bhk_shape_can_share(
            e,
            crate::word_as(this),
            crate::word_as(process_info)
        )
    ))
    .u8();
    if result != 0 {
        let count = child_count(e, this.addr()) as i32;
        let mut index = 0;
        while index < count {
            let wrapper = child_wrapper(e, this.addr(), index as u32 * 0x10);
            if wrapper != 0 {
                result &= e.vcall(wrapper, 0xd0, &args![process_info]).u8();
            }
            index += 1;
            if result == 0 {
                break;
            }
        }
    }
    result
}

// Typed from 00c8b4d0
pub fn bhk_list_shape_build_display_geometry(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    let count = child_count(e, this.addr()) as i32;
    for index in 0..count.max(0) {
        let wrapper = child_wrapper(e, this.addr(), index as u32 * 0x10);
        if wrapper != 0 {
            e.vcall(wrapper, 0xd4, &args![first, second]);
        }
    }
}

// Typed from 00c8b540
pub fn bhk_list_shape_q_sub_material(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let mut result = 0x24;
    let count = child_count(e, this.addr());
    for index in 0..count {
        if result != 0x24 {
            return result;
        }
        let wrapper = child_wrapper(e, this.addr(), index * 0x10);
        let material = e.vcall(wrapper, 0xcc, &args![]).u32();
        if material != 0 {
            result = e.vcall(material, 0xe0, &args![key]).u32();
        }
    }
    if result != 0x24 {
        return result;
    }
    e.mem.u32(this.addr() + 0x10) & 0x1f
}

// Typed from 00c8b5e0
pub fn bhk_list_shape_link_object(e: &mut Engine, this: Ptr, stream: u32) {
    let (word, saved) = enter_scope(e);
    let me = this.addr();
    let info = e.with_stack(4, |e, created| e.vcall(me, 0xb4, &args![created]).u32());
    let links = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3460,
        crate::nimain::stream::get_number_of_link_ids(e, Ptr::new(stream))
    );
    let array = info + 4;
    let heap = allocator(e);
    e.mem.set_u32(array + 4, 0);
    release_array(e, heap, array);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, EMPTY_CAPACITY);
    reserve_array(e, array, links as i32);
    for _ in 0..links {
        let mut object = typed_call!(
            crate::nimain::FAMILY,
            0x00a6_3430,
            crate::nimain::stream::get_object_from_link_id(e, Ptr::new(stream))
        );
        if object == 0 {
            continue;
        }
        let wrapped = derives_from(e, object, RTTI_WRAPPED_KIND);
        if wrapped
            || engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0065_3290,
                crate::dispatch::scene::cast(
                    e,
                    crate::word_as(object),
                    crate::word_as(RTTI_WRAPPED_KIND_OTHER)
                )
            )
            .addr()
                != 0
        {
            let block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0x14u32)
            );
            let wrapper = if block != 0 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cc_a4e0,
                    crate::havok::operations::bhk_mopp_bv_tree_shape_construct(
                        e,
                        crate::word_as(block),
                        crate::word_as(object)
                    )
                )
                .addr()
            } else {
                0
            };
            if wrapper != 0 {
                object = wrapper;
            }
        }
        let shape = e.mem.u32(object + 8);
        push_word(e, array, shape);
    }
    if e.mem.u32(stream + 4) < 0x11 {
        let count = e.mem.u32(info + 8);
        let mut stopped = false;
        for index in 0..count {
            let entries = e.mem.u32(array);
            let entry = e.mem.u32(entries + index * 4);
            if entry == 0 {
                continue;
            }
            let wrapper = e.mem.u32(entry + 8);
            if wrapper == 0 {
                continue;
            }
            if !derives_from(e, wrapper, RTTI_CONVEX_LIST)
                && !derives_from(e, wrapper, RTTI_CONVEX_LIST_OTHER)
            {
                stopped = true;
                break;
            }
        }
        if !stopped {
            let version = e.mem.u32(stream + 4);
            e.with_stack(1000, |e, buffer| {
                e.call(
                    FORMAT_TEXT,
                    &args![buffer, 1000u32, FORMAT_OLD_VERSION, stream + 0xe0, version],
                );
            });
        }
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_4cc0,
        crate::dispatch::forward::bhk_shape_link_object(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    e.mem.set_u32(word, saved);
}

// Typed from 00c8b8a0
pub fn bhk_list_shape_copy_cinfo(e: &mut Engine, this: Ptr, info: u32) {
    let me = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4e20,
        crate::havok::components::bhk_shape_copy_cinfo(
            e,
            crate::word_as(this),
            crate::word_as(info)
        )
    );
    let count = child_count(e, me);
    let shapes = info + 4;
    e.mem.set_u32(info + 8, 0);
    reserve_array(e, shapes, count as i32);
    e.mem.set_u32(info + 8, count);
    let words = info + 0x10;
    reserve_array(e, words, count as i32);
    e.mem.set_u32(info + 0x14, count);
    let container = container_of(e, me);
    let mut key = if container != 0 {
        e.vcall(container, 8, &args![]).u32()
    } else {
        0
    };
    for index in 0..count {
        let entry = child_entry(e, me, index * 0x10);
        let data = e.mem.u32(info + 4);
        e.mem.set_u32(data + index * 4, entry);
        let container = container_of(e, me);
        let word = if container != 0 {
            e.vcall(container, 0x10, &args![key]).u32()
        } else {
            0
        };
        let data = e.mem.u32(info + 0x10);
        e.mem.set_u32(data + index * 4, word);
        let container = container_of(e, me);
        key = if container != 0 {
            e.vcall(container, 0xc, &args![key]).u32()
        } else {
            0
        };
    }
}

// Typed from 00c8baa0
pub fn bhk_list_shape_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.with_stack(0x50, |e, frame| {
        save_binary_in_frame(e, this, stream, frame.addr())
    });
}

// Typed from 00c8bcd0
pub fn bhk_list_shape_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let (word, saved) = enter_scope(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_2fd0,
        crate::havok::constraint_context::bhk_shape_collection_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let name = e.mem.u32(NAME_GLOBAL);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(name)); registers name).u32();
    push_viewer_string(e, strings, text);
    let count = child_count(e, this.addr());
    let text = e
        .call(
            STRIPS_NI_GET_VIEWER_STRING_MATERIAL,
            &args![NAME_COUNT, count],
        )
        .u32();
    push_viewer_string(e, strings, text);
    for index in 0..count as i32 {
        e.with_stack(0x20, |e, buffer| {
            e.call(
                FORMAT_TEXT,
                &args![buffer, 0x20u32, FORMAT_CHILD, index as u32],
            );
        });
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00ca5360
pub fn bhk_packed_ni_tri_strips_shape_copy_cinfo(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    destination: Ptr,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4e20,
        crate::havok::components::bhk_shape_copy_cinfo(
            e,
            crate::word_as(this),
            crate::word_as(destination)
        )
    );
    if !this.is_null() {
        let havok = e.get(this, BhkPackedNiTriStripsShape::phkObject);
        if !havok.is_null() {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_3b20, crate::havok::triangle_and_weapon_shapes::hkpackednitristripsshape_state::hk_packed_ni_tri_strips_shape_copy_cinfo(e,crate::word_as(havok),crate::word_as(destination)));
            return;
        }
    }
    e.mem.set_f32(destination.addr() + 8, 0.0);
    let one = e.mem.u32(UNIT_SCALE);
    store_splat(e, destination.addr() + 0x10, one);
}

// Typed from 00ca5460
pub fn bhk_packed_ni_tri_strips_shape_copy_members(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    destination: Ptr,
    process: Ptr,
) {
    let cinfo = e.with_stack(4, |e, created| {
        e.vcall(this.addr(), 0xb4, &args![created]).u32()
    });
    let scale = x87_quiet(e.mem.f32(process.addr() + 0x10));
    assert_aligned(cinfo + 0x10);
    for lane in 0..4 {
        let address = cinfo + 0x10 + 4 * lane;
        let value = e.mem.f32(address);
        e.mem.set_f32(address, scale * value);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4df0,
        crate::havok::methods::bhk_shape_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(destination),
            crate::word_as(process)
        )
    );
}

// Typed from 00ca54c0
pub fn bhk_packed_ni_tri_strips_shape_register_streamables(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    stream: Ptr,
) -> u8 {
    let havok = havok_of(e, this.addr());
    let data = e.mem.u32(havok + 0x84);
    e.vcall(data, 0x54, &args![stream]);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00aa_0ad0, crate::dispatch::forward::forward_31(e, crate::word_as(this), crate::word_as(stream)); registers this, stream)
        .u8()
}

// Typed from 00ca54f0
pub fn bhk_packed_ni_tri_strips_shape_is_equal(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    other: Ptr<BhkPackedNiTriStripsShape>,
) -> bool {
    if !engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4dc0,
        crate::havok::methods::bhk_shape_is_equal(e, crate::word_as(this), crate::word_as(other))
    ) {
        return false;
    }
    let theirs = havok_of(e, other.addr());
    let ours = havok_of(e, this.addr());
    e.mem.u32(ours + 0x84) == e.mem.u32(theirs + 0x84)
}

// Typed from 00ca5540
pub fn bhk_packed_ni_tri_strips_shape_q_sub_material(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    index: u32,
) -> u32 {
    let havok = havok_of(e, this.addr());
    let part = index >> 24;
    if index != 0xffff_ffff {
        let data = e.mem.u32(havok + 0x84);
        if part < u32::from(e.mem.u16(data + 0x10)) {
            let table = e.mem.u32(data + 0x24);
            return e.mem.u32(table + part * 12 + 8);
        }
    }
    e.get(this, BhkPackedNiTriStripsShape::eMaterial) & 0x1f
}

// Typed from 00ca5580
pub fn initialize_mesh_info(e: &mut Engine, this: Ptr) -> Ptr {
    let block = this.addr();
    e.mem.set_u32(block, 0);
    e.mem.set_u32(block + 4, 0);
    e.mem.set_f32(block + 8, 0.0);
    let object = e.mem.u32(block + 4);
    if object != 0 {
        release_reference(e, object);
        e.mem.set_u32(block + 4, 0);
    }
    let one = e.mem.u32(UNIT_SCALE);
    store_splat(e, block + 0x10, one);
    this
}

// Typed from 00ca5620
pub fn destroy_mesh_info(e: &mut Engine, this: Ptr) {
    let object = e.mem.u32(this.addr() + 4);
    if object != 0 {
        release_reference(e, object);
        e.mem.set_u32(this.addr() + 4, 0);
    }
    let object = e.mem.u32(this.addr() + 4);
    release_reference(e, object);
}

// Typed from 00ca57a0
pub fn bhk_packed_ni_tri_strips_shape_create_cinfo(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    created: Ptr,
) -> Ptr {
    let (word, saved) = enter_scope(e);
    let empty = e.get(this, BhkPackedNiTriStripsShape::pInfo).is_null();
    e.mem.set_u8(created.addr(), u8::from(empty));
    if empty {
        let block = allocate_aligned(e, 0x30);
        let cinfo = typed_call!(
            crate::havok::FAMILY,
            0x00ca_5580,
            crate::havok::shape_resources::initialize_mesh_info(e, Ptr::new(block))
        );
        e.set(this, BhkPackedNiTriStripsShape::pInfo, cinfo);
        if !e.get(this, BhkPackedNiTriStripsShape::phkObject).is_null() {
            typed_call!(
                crate::havok::FAMILY,
                0x00ca_5360,
                crate::havok::shape_resources::bhk_packed_ni_tri_strips_shape_copy_cinfo(
                    e, this, cinfo
                )
            );
        }
    }
    let info = e.get(this, BhkPackedNiTriStripsShape::pInfo);
    e.mem.set_u32(word, saved);
    info
}

// Typed from 00ca59d0
pub fn bhk_packed_ni_tri_strips_shape_save_binary(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    stream: Ptr,
) {
    let created = e.with_stack(4, |e, created| {
        e.vcall(this.addr(), 0xb4, &args![created]);
        e.mem.u8(created.addr())
    });
    let havok = e.mem.u32(this.addr() + 8);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4d50,
        crate::havok::shape_queries_and_streams::bhkshape_query::bhk_shape_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let scale = x87_quiet_bits(e.mem.u32(havok + 0xa0));
    e.with_stack(4, |e, copy| {
        e.mem.set_u32(copy.addr(), scale);
        write_stream_bytes(e, stream.addr(), copy.addr(), 4);
    });
    write_stream_bytes(e, stream.addr(), havok + 0x90, 0x10);
    let data = e.mem.u32(havok + 0x84);
    e.vcall(stream.addr(), 0x30, &args![data]);
    e.vcall(this.addr(), 0xa4, &args![u32::from(created)]);
}

// Typed from 00ca5b20
pub fn bhk_packed_ni_tri_strips_shape_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    strings: Ptr,
) {
    let (word, saved) = enter_scope(e);
    let array = strings.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_2fd0,
        crate::havok::constraint_context::bhk_shape_collection_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let class_name = e.mem.u32(CLASS_RTTI);
    let text = e
        .call(COLLISION_NI_GET_VIEWER_STRING, &args![class_name])
        .u32();
    push_viewer_string(e, array, text);
    let havok = havok_of(e, this.addr());
    let data = e.mem.u32(havok + 0x84);
    let total = u32::from(e.mem.u16(data + 0x10));
    let text = e
        .call(
            STRIPS_NI_GET_VIEWER_STRING_NUMBER,
            &args![NAME_SUBPARTS, total],
        )
        .u32();
    push_viewer_string(e, array, text);
    for index in 0..total.min(5) {
        let text = e
            .call(STRIPS_NI_GET_VIEWER_STRING_NUMBER, &args![NAME_PART, index])
            .u32();
        set_viewer_string_inline(e, array, text);
        let data = e.mem.u32(havok + 0x84);
        let record = e.mem.u32(data + 0x24) + index * 12;
        let first = e.mem.u32(record);
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), first);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_49b0,
                crate::havok::collision_filter::c_filter_get_viewer_strings(
                    e,
                    crate::word_as(local),
                    crate::word_as(strings)
                )
            );
        });
        let data = e.mem.u32(havok + 0x84);
        let record = e.mem.u32(data + 0x24) + index * 12;
        let material = e.mem.u32(record + 8);
        let text = e
            .call(
                STRIPS_NI_GET_VIEWER_STRING_MATERIAL,
                &args![NAME_MATERIAL, material],
            )
            .u32();
        set_viewer_string_inline(e, array, text);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00ca5da0
pub fn bhk_packed_ni_tri_strips_shape_build_display_geometry(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    node: Ptr,
    colour: Ptr,
) {
    let (word, saved) = enter_scope(e);
    let havok = havok_of(e, this.addr());
    let shapes = e.mem.u32(havok + 0x84);
    e.with_stack(0x10, |e, array| {
        e.mem.set_u32(array.addr(), INDEX_ARRAY_VTABLE);
        e.mem.set_u16(array.addr() + 0xe, 1);
        build_subparts(e, this, node, colour, shapes, array.addr());
        let data = e.mem.u32(array.addr() + 4);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_10f0,
            crate::dispatch::object_callbacks::release(e, crate::word_as(data))
        );
    });
    e.mem.set_u32(word, saved);
}

// Typed from 00ca6810
pub fn bhk_ni_tri_strips_shape_register_streamables(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    stream: Ptr,
) -> bool {
    let count = part_count(e, this.addr()) as i32;
    for index in 0..count {
        let record = part_record(e, this.addr(), index as u32);
        let data = e.mem.u32(record);
        if data != 0 {
            e.vcall(data, 0x54, &args![stream]);
        }
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_0ad0,
        crate::dispatch::forward::forward_31(e, crate::word_as(this), crate::word_as(stream))
    )
}

// Typed from 00ca6880
pub fn bhk_ni_tri_strips_shape_is_equal(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    other: Ptr<BhkNiTriStripsShape>,
) -> bool {
    if !engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4dc0,
        crate::havok::methods::bhk_shape_is_equal(e, crate::word_as(this), crate::word_as(other))
    ) {
        return false;
    }
    let count = part_count(e, this.addr());
    if !other.is_null() && e.mem.u32(other.addr() + 8) != 0 {
        count == part_count(e, other.addr())
    } else {
        count == 0
    }
}

// Typed from 00ca6920
pub fn bhk_ni_tri_strips_shape_get_sub_material_var_type(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    index: u32,
    mask: u32,
) -> bool {
    if index == 0xffff_ffff {
        return e.get(this, BhkNiTriStripsShape::eMaterial) & mask != 0;
    }
    let record = part_record(e, this.addr(), index >> 0x14);
    let data = e.mem.u32(record);
    if data == 0 {
        return false;
    }
    match mask {
        0x20 => (e.mem.u8(data + 0xc) >> 5) & 1 != 0,
        0x40 => (e.mem.u16(data + 0xc) >> 0xb) & 1 != 0,
        _ => false,
    }
}

// Typed from 00ca6a80
pub fn bhk_ni_tri_strips_shape_init(e: &mut Engine, this: Ptr<BhkNiTriStripsShape>, argument: u32) {
    let (word, saved) = enter_scope(e);
    let block = strips_allocate_aligned(e, 0xc0);
    let strips_shape = engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_4bc0, crate::havok::triangle_and_weapon_shapes::hknitristripsshape_link::hk_ni_tri_strips_shape_hk_ni_tri_strips_shape(e,crate::word_as(block),crate::word_as(argument)); registers block, argument).u32();
    e.vcall(this.addr(), 0x8c, &args![strips_shape]);
    e.call(STRIPS_HAVOK_RELEASE, &args![strips_shape]);
    e.vcall(this.addr(), 0xbc, &args![argument]);
    e.mem.set_u32(word, saved);
}

// Typed from 00ca6b60
pub fn bhk_ni_tri_strips_shape_build_display_geometry(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    node: Ptr,
    flag: u32,
) {
    let (word, saved) = enter_scope(e);
    let count = part_count(e, this.addr()) as i32;
    for index in 0..count {
        let record = part_record(e, this.addr(), index as u32);
        let data = e.mem.u32(record);
        if data == 0 {
            continue;
        }
        let mut class = e.vcall(data, 8, &args![]).u32();
        let mut is_strips = false;
        while class != 0 {
            if class == NI_TRI_STRIPS_RTTI {
                is_strips = true;
                break;
            }
            class = e.mem.u32(class + 4);
        }
        if !is_strips {
            continue;
        }
        let memory = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0xc4u32)
        );
        let display = if memory != 0 {
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_1cc0, crate::nimain::tri_strips::construct_with_data(e, crate::word_as(memory), crate::word_as(data)); registers memory, data).u32()
        } else {
            0
        };
        let handle = e
            .call(COLLISION_FIXED_STRING_CREATE, &args![STRIPS_DISPLAY_NAME])
            .u32();
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), handle);
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(display), crate::word_as(slot)); registers display, slot);
        });
        release_fixed_string(e, handle);
        let radius = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ca_6620,
            crate::havok::methods::bhknitristripsshape_get_offset(e, crate::word_as(this))
        );
        e.mem.set_f32(display + 0x64, radius.abs());
        let material = part_material(e, record);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_11f0, crate::havok::world_queries::bhk_util_functions_prepare_debug_geom(e, crate::word_as(display), crate::word_as(node), crate::word_as(material), crate::word_as(flag)); registers display, node, material, flag);
        e.vcall(node.addr(), 0xdc, &args![display, 1u32]);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00ca6d40
pub fn bhk_ni_tri_strips_shape_create_cinfo(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    created: Ptr,
) -> Ptr {
    let (word, saved) = enter_scope(e);
    let empty = e.get(this, BhkNiTriStripsShape::pInfo).is_null();
    e.mem.set_u8(created.addr(), u8::from(empty));
    if empty {
        let cinfo = strips_allocate_aligned(e, 0x40);
        e.mem.set_u32(cinfo, 0);
        e.mem.set_f32(cinfo + 4, 0.0);
        e.mem.set_u32(cinfo + 0x10, 0);
        e.mem.set_u32(cinfo + 0x1c, 1);
        e.mem.set_u32(cinfo + 0x14, 0);
        e.mem.set_u32(cinfo + 0x18, 0);
        e.mem.set_u32(cinfo + 0xc, 0);
        e.mem.set_u32(cinfo + 8, ARRAY_VTABLE);
        for offset in [0x20u32, 0x24, 0x28, 0x2c] {
            e.mem.set_f32(cinfo + offset, 0.0);
        }
        for offset in [0x20u32, 0x24, 0x28] {
            e.mem.set_f32(cinfo + offset, 1.0);
        }
        e.set(this, BhkNiTriStripsShape::pInfo, Ptr::new(cinfo));
        if !e.get(this, BhkNiTriStripsShape::phkObject).is_null() {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_4e20,
                crate::havok::components::bhk_shape_copy_cinfo(
                    e,
                    crate::word_as(this),
                    crate::word_as(cinfo)
                )
            );
            let havok = e.get(this, BhkNiTriStripsShape::phkObject);
            if havok.is_null() {
                for offset in [0x20u32, 0x24, 0x28] {
                    e.mem.set_f32(cinfo + offset, 1.0);
                }
            } else {
                typed_call!(
                    super::FAMILY,
                    0x00ca_4d20,
                    super::entity_simulation::ni_t_large_array_update_array_remove_all(
                        e,
                        havok.addr(),
                        cinfo
                    )
                );
            }
        }
    }
    let info = e.get(this, BhkNiTriStripsShape::pInfo);
    e.mem.set_u32(word, saved);
    info
}

// Typed from 00ca6f10
pub fn bhk_ni_tri_strips_shape_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    strings: Ptr,
) {
    let (word, saved) = enter_scope(e);
    let array = strings.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_2fd0,
        crate::havok::constraint_context::bhk_shape_collection_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let class_name = e.mem.u32(STRIPS_CLASS_RTTI);
    let text = e
        .call(COLLISION_NI_GET_VIEWER_STRING, &args![class_name])
        .u32();
    push_viewer_string(e, array, text);
    let total = part_count(e, this.addr());
    let text = e
        .call(
            STRIPS_NI_GET_VIEWER_STRING_NUMBER,
            &args![STRIPS_NAME_SUBPARTS, total],
        )
        .u32();
    push_viewer_string(e, array, text);
    let mut first = total;
    let mut last = 0;
    if total > 5 {
        last = total - 5;
        first = 5;
        if last > 3 {
            last = 3;
        }
    }
    for index in 0..first {
        add_part_strings(e, this, array, index);
    }
    for back in 0..last {
        add_part_strings(e, this, array, total - back - 1);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00ca73c0
pub fn destroy_mesh_block(e: &mut Engine, this: Ptr) {
    empty_cinfo_arrays(e, this.addr(), true);
}

// Typed from 00ca77f0
pub fn bhk_ni_tri_strips_shape_save_binary(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    stream: Ptr,
) {
    let (word, saved) = enter_scope(e);
    let stream_addr = stream.addr();
    let (cinfo, created) = e.with_stack(4, |e, created| {
        let cinfo = e.vcall(this.addr(), 0xb4, &args![created]).u32();
        (cinfo, e.mem.u8(created.addr()))
    });
    let local = e.mem.alloc(0x18);
    e.mem.set_u32(local, ARRAY_VTABLE);
    e.mem.set_u32(local + 0x14, 1);
    let count = e.mem.u32(cinfo + 0x14) as i32;
    for index in 0..count {
        let entry = e.mem.u32(cinfo + 0xc).wrapping_add(index as u32 * 8);
        let size = e.mem.u32(local + 0xc);
        if size >= e.mem.u32(local + 8) {
            let step = e.mem.u32(local + 0x14);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_47f0, crate::havok::triangle_and_weapon_shapes::hknitristripsshape_service::ni_t_large_array_hk_ni_tri_strips_data_set_size(e,crate::word_as(local),crate::word_as(step + size)));
        }
        typed_call!(
            super::FAMILY,
            0x00ca_49a0,
            super::entity_simulation::ni_t_large_array_hk_ni_tri_strips_data_set_at(
                e, local, size, entry
            )
        );
    }
    let array = cinfo + 8;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_4b20, crate::havok::triangle_and_weapon_shapes::hknitristripsshape_dispatch::ni_t_large_array_hk_ni_tri_strips_data_remove_all(e,crate::word_as(array)));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_47f0, crate::havok::triangle_and_weapon_shapes::hknitristripsshape_service::ni_t_large_array_hk_ni_tri_strips_data_set_size(e,crate::word_as(array),crate::word_as(0u32)));
    let constant = x87_quiet_bits(e.mem.u32(CINFO_FLOAT));
    e.mem.set_u32(cinfo + 4, constant);
    let swap = e.mem.u8(stream_addr + 0x1e4) != 1;
    if swap {
        swap_cinfo_words(e, cinfo);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4d50,
        crate::havok::shape_queries_and_streams::bhkshape_query::bhk_shape_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    write_stream_word(e, stream_addr, count as u32);
    for index in 0..count {
        let object = e.mem.u32(e.mem.u32(local + 4) + index as u32 * 8);
        e.vcall(stream_addr, 0x30, &args![object]);
    }
    write_stream_word(e, stream_addr, count as u32);
    for index in 0..count {
        let value = e.mem.u32(e.mem.u32(local + 4) + index as u32 * 8 + 4);
        write_stream_word(e, stream_addr, value);
    }
    if e.mem.u8(stream_addr + 0x1e4) != 1 {
        swap_cinfo_words(e, cinfo);
    }
    e.vcall(this.addr(), 0xa4, &args![u32::from(created)]);
    let data = e.mem.u32(local + 4);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(data))
    );
    e.mem.free(local);
    e.mem.set_u32(word, saved);
}

// Typed from 00ca7a70
pub fn bhk_ni_tri_strips_shape_load_binary(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    stream: Ptr,
) {
    let stream_addr = stream.addr();
    let cinfo = e.with_stack(4, |e, created| {
        e.vcall(this.addr(), 0xb4, &args![created]).u32()
    });
    let version = e.mem.u32(stream_addr + 4);
    if version < 2 {
        load_old_mesh_shape(e, this, stream_addr, cinfo);
    } else {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_4d00,
            crate::havok::shape_queries_and_streams::bhkshape_geometry::bhk_shape_load_binary(
                e,
                crate::word_as(this),
                crate::word_as(stream)
            )
        );
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_4670,
            crate::nimain::stream::read_multiple_link_ids(e, stream.cast())
        );
        let io = e.mem.u32(stream_addr + 0x24c);
        let (count, read) = e.with_stack(8, |e, cells| {
            e.mem.set_u32(cells.addr() + 4, 4);
            let function = e.mem.u32(io + 8);
            let read = e
                .call(function, &args![io, cells, 4u32, cells.addr() + 4, 1u32])
                .u32();
            (e.mem.u32(cells.addr()), read)
        });
        let total = e.mem.u32(io + 4);
        e.mem.set_u32(io + 4, total.wrapping_add(read));
        let swap = e.mem.u8(stream_addr + 0x1e5) != 1;
        if swap {
            let word = e.mem.u32(cinfo + 4);
            e.mem.set_u32(cinfo + 4, word.swap_bytes());
        }
        let array = cinfo + 8;
        for _ in 0..count {
            let io = e.mem.u32(stream_addr + 0x24c);
            let (first, mut second, read) = e.with_stack(0xc, |e, cells| {
                e.mem.set_u32(cells.addr() + 8, 4);
                let function = e.mem.u32(io + 8);
                let read = e
                    .call(
                        function,
                        &args![io, cells.addr() + 4, 4u32, cells.addr() + 8, 1u32],
                    )
                    .u32();
                (e.mem.u32(cells.addr()), e.mem.u32(cells.addr() + 4), read)
            });
            let total = e.mem.u32(io + 4);
            e.mem.set_u32(io + 4, total.wrapping_add(read));
            if e.mem.u32(stream_addr + 4) < 9 && second & 0x20 != 0 {
                second = (second & 0xffff_ffdf) | 0x8000;
            }
            let size = e.mem.u32(array + 0xc);
            if size >= e.mem.u32(array + 8) {
                let step = e.mem.u32(array + 0x14);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_47f0, crate::havok::triangle_and_weapon_shapes::hknitristripsshape_service::ni_t_large_array_hk_ni_tri_strips_data_set_size(e,crate::word_as(array),crate::word_as(step + size)));
            }
            let leftover = e.with_stack(8, |e, entry| {
                e.mem.set_u32(entry.addr(), first);
                e.mem.set_u32(entry.addr() + 4, second);
                typed_call!(
                    super::FAMILY,
                    0x00ca_49a0,
                    super::entity_simulation::ni_t_large_array_hk_ni_tri_strips_data_set_at(
                        e,
                        array,
                        size,
                        entry.addr()
                    )
                );
                e.mem.u32(entry.addr())
            });
            release_reference(e, leftover);
        }
    }
}

// Typed from 00cbc650
pub fn bhk_liquid_action_load_binary(e: &mut Engine, this: Ptr<BhkLiquidAction>, stream: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_6790,
        crate::havok::unary_action::load_binary(e, crate::word_as(this), crate::word_as(stream))
    );
    if e.mem.u8(stream + 0x1e5) != 1 {
        let info = e
            .with_stack(4, |e, created| e.vcall(this.addr(), 0xb4, &args![created]))
            .u32();
        liquid_swap_cinfo_words(e, info);
    }
}

// Typed from 00cbc6a0
pub fn bhk_liquid_action_save_binary(e: &mut Engine, this: Ptr<BhkLiquidAction>, stream: u32) {
    let info = e
        .with_stack(4, |e, created| e.vcall(this.addr(), 0xb4, &args![created]))
        .u32();
    if e.mem.u8(stream + 0x1e4) != 1 {
        liquid_swap_cinfo_words(e, info);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_68b0,
        crate::havok::unary_action::save_binary(e, crate::word_as(this), crate::word_as(stream))
    );
    if e.mem.u8(stream + 0x1e4) != 1 {
        liquid_swap_cinfo_words(e, info);
    }
}

// Typed from 00cbc7b0
pub fn copy_non_null_word(e: &mut Engine, this: Ptr, source: Ptr) {
    let mut word = e.mem.u32(source.addr());
    if word == 0 {
        return;
    }
    if e.mem.u32(this.addr()) != 0 {
        let node = e
            .call(
                EXTENDED_MEMORY_MANAGER_ALLOCATE,
                &args![LIQUID_ACTION_POOL, 8u32],
            )
            .u32();
        if node != 0 {
            let head = e.mem.u32(this.addr());
            e.mem.set_u32(node, head);
            e.mem.set_u32(node + 4, 0);
            let link = e.mem.u32(this.addr() + 4);
            e.mem.set_u32(node + 4, link);
            e.mem.set_u32(this.addr() + 4, node);
            let new_head = e.mem.u32(source.addr());
            e.mem.set_u32(this.addr(), new_head);
            return;
        }
        let link = e.mem.u32(this.addr() + 4);
        e.mem.set_u32(4, link);
        e.mem.set_u32(this.addr() + 4, 0);
        word = e.mem.u32(source.addr());
    }
    e.mem.set_u32(this.addr(), word);
}

// Typed from 00cbc8f0
pub fn last_byte_index(e: &mut Engine, this: Ptr, value: u32) -> i32 {
    let mut index = (e.mem.u32(this.addr() + 0x10) as i32).wrapping_sub(1);
    if index < 0 {
        return index;
    }
    let data = e.mem.u32(this.addr() + 0xc);
    loop {
        if u32::from(e.mem.u8(data.wrapping_add(index as u32))) == value {
            return index;
        }
        index = index.wrapping_sub(1);
        if index < 0 {
            return index;
        }
    }
}

// Typed from 00cbc920
pub fn bhk_liquid_action_destruct(e: &mut Engine, this: Ptr<BhkLiquidAction>) {
    let me = this.addr();
    e.mem.set_u32(me, VTABLE_LIQUID_ACTION);
    let (word, saved) = enter_scope(e);
    let target = e.get(this, BhkLiquidAction::pTargetObject);
    if target != 0 {
        let list = map_get(e, target);
        if list != 0 {
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), me);
                {
                    let parameters = args![Ptr::<()>::new(list), slot];
                    e.inline_helper().call(0x00cb_c810, &parameters);
                };
            });
            if e.mem.u32(list + 4) == 0 && e.mem.u32(list) == 0 {
                let key = e.get(this, BhkLiquidAction::pTargetObject);
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00e9_1fd0,
                    crate::dispatch::object_callbacks::remove_at_get_slot(
                        e,
                        crate::word_as(TARGET_MAP),
                        crate::word_as(key)
                    )
                );
                engine_core::typed_call!(
                    crate::culling::FAMILY,
                    0x00b4_df30,
                    crate::culling::fade::clear_parents(e, crate::word_as(list))
                );
                e.call(LIQUID_POOL_FREE, &args![LIQUID_ACTION_POOL, list]);
            }
        }
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    e.mem.set_u32(word, saved);
    let count = e.mem.u32(COUNT_LIQUID_ACTION);
    e.mem.set_u32(COUNT_LIQUID_ACTION, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_6720,
        crate::havok::unary_action::destructor(e, crate::word_as(this))
    );
}

// Typed from 00cbcad0
pub fn bhk_liquid_action_create_cinfo(
    e: &mut Engine,
    this: Ptr<BhkLiquidAction>,
    created: Ptr,
) -> u32 {
    let me = this.addr();
    let (word, saved) = enter_scope(e);
    let empty = e.get(this, BhkLiquidAction::pInfo) == 0;
    e.mem.set_u8(created.addr(), u8::from(empty));
    if empty {
        let block = e
            .call(
                EXTENDED_MEMORY_MANAGER_ALLOCATE,
                &args![LIQUID_ACTION_POOL, 0x28u32],
            )
            .u32();
        let pad = 0x10 - (block & 0xf) as u8;
        let info = block.wrapping_add(u32::from(pad));
        e.mem.set_u8(info.wrapping_sub(1), pad);
        e.mem.set_u32(info, 0);
        copy_float(e, 0x0103_0020, info + 8);
        e.mem.set_u32(info + 4, 0);
        copy_float(e, 0x0101_e580, info + 0xc);
        copy_float(e, 0x0101_e6ec, info + 0x10);
        copy_float(e, 0x0101_e580, info + 0x14);
        e.set(this, BhkLiquidAction::pInfo, info);
        if e.get(this, BhkLiquidAction::phkObject) != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_67d0,
                crate::havok::unary_action::fill_cinfo(
                    e,
                    crate::word_as(this),
                    crate::word_as(info)
                )
            );
            copy_float(e, me + 0x1c, info + 8);
            copy_float(e, me + 0x20, info + 0xc);
            copy_float(e, me + 0x14, info + 0x10);
            copy_float(e, me + 0x18, info + 0x14);
        }
    }
    let info = e.get(this, BhkLiquidAction::pInfo);
    e.mem.set_u32(word, saved);
    info
}

// Typed from 00cbcbd0
pub fn bhk_liquid_action_set_target_object(
    e: &mut Engine,
    this: Ptr<BhkLiquidAction>,
    target: u32,
) {
    let (word, saved) = enter_scope(e);
    if target != 0 {
        e.set(this, BhkLiquidAction::pTargetObject, target);
        let mut list = map_get(e, target);
        if list == 0 {
            let head = e
                .call(
                    EXTENDED_MEMORY_MANAGER_ALLOCATE,
                    &args![LIQUID_ACTION_POOL, 8u32],
                )
                .u32();
            if head != 0 {
                e.mem.set_u32(head, 0);
                e.mem.set_u32(head + 4, 0);
                list = head;
            }
            let key = e.get(this, BhkLiquidAction::pTargetObject);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00b5_7ea0,
                crate::dispatch::object_callbacks::set_at_initialize_slot(
                    e,
                    crate::word_as(TARGET_MAP),
                    crate::word_as(key),
                    crate::word_as(list)
                )
            );
            if list == 0 {
                e.mem.set_u32(word, saved);
                return;
            }
        }
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), this.addr());
            typed_call!(
                crate::havok::FAMILY,
                0x00cb_c7b0,
                crate::havok::shape_resources::copy_non_null_word(e, Ptr::new(list), slot)
            );
        });
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00cbccb0
pub fn bhk_liquid_action_update(e: &mut Engine, this: Ptr<BhkLiquidAction>, step: f32) {
    let me = this.addr();
    let hk_object = if me != 0 { e.mem.u32(me + 8) } else { 0 };
    let world_object = if hk_object != 0 {
        e.mem.u32(hk_object + 0x18)
    } else {
        0
    };
    if world_object != 0 {
        let holder = e.mem.u32(world_object + 0xc);
        if holder != 0 {
            update_holder(e, this, holder, step);
        }
    }
    e.set(this, BhkLiquidAction::bFirstUpdate, 0);
}

// Typed from 00cbd650
pub fn bhk_liquid_action_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<BhkLiquidAction>,
    strings: u32,
) {
    let (word, saved) = enter_scope(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_6b80,
        crate::havok::unary_action::get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let class_name = e.global::<u32>(ACTION_RTTI);
    let text = e
        .call(COLLISION_NI_GET_VIEWER_STRING, &args![class_name])
        .u32();
    push_viewer_string(e, strings, text);
    e.mem.set_u32(word, saved);
}

// Typed from 00ccbaa0
pub fn retain_wrapped_object(e: &mut Engine, this: Ptr, object: u32) -> Ptr {
    let wrapper = this.addr();
    e.mem.set_u32(wrapper, 0);
    e.mem.set_u32(wrapper + 4, 0);
    let old = e.mem.u32(wrapper + 4);
    if old != object {
        if old != 0 {
            release_ni_object(e, old);
        }
        e.mem.set_u32(wrapper + 4, object);
        if object != 0 {
            e.call(
                EXTENDED_INTERLOCKED_INCREMENT,
                &args![object.wrapping_add(4)],
            );
        }
    }
    this
}

// Typed from 00ccbc00
pub fn bhk_extended_mesh_shape_destruct(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_u32(me, SHAPE_VTABLE);
    let shape = e.mem.u32(me + 8);
    let entries = e.mem.i32(shape + 0xb8);
    if entries > 0 {
        let mut offset = 0u32;
        let mut remaining = entries;
        loop {
            let array = e.mem.u32(shape + 0xb4);
            e.mem
                .set_u32(array.wrapping_add(offset).wrapping_add(0x14), 0);
            offset = offset.wrapping_add(0x60);
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(COUNT_SHAPE);
    e.mem.set_u32(COUNT_SHAPE, count.wrapping_sub(1));
    let held = e.mem.u32(me + 0x14);
    if held != 0 {
        release_ni_object(e, held);
        e.mem.set_u32(me + 0x14, 0);
    }
    let held = e.mem.u32(me + 0x14);
    if held != 0 {
        release_ni_object(e, held);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_2de0,
        crate::havok::lifecycle::bhk_shape_collection_destructor(e, crate::word_as(this))
    );
}

// Typed from 00ccbce0
pub fn bhk_extended_mesh_shape_copy_cinfo(e: &mut Engine, this: Ptr, cinfo: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4e20,
        crate::havok::components::bhk_shape_copy_cinfo(
            e,
            crate::word_as(this),
            crate::word_as(cinfo)
        )
    );
    let me = this.addr();
    let shape = if me != 0 { e.mem.u32(me + 8) } else { 0 };
    assign_pointer(e, cinfo + 4, me + 0x14);
    let scale = x87_quiet_bits(e.mem.u32(shape + 0xe4));
    e.mem.set_u32(cinfo + 8, scale);
    for lane in 0..4 {
        let word = e.mem.u32(shape + 0x80 + 4 * lane);
        e.mem.set_u32(cinfo + 0x10 + 4 * lane, word);
    }
}

// Typed from 00ccbf00
pub fn bhk_extended_mesh_shape_copy_members(e: &mut Engine, this: Ptr, clone: u32, context: u32) {
    let me = this.addr();
    let cinfo = e.with_stack(4, |e, flag| e.vcall(me, 0xb4, &args![flag]).u32());
    let scale = x87_quiet_bits(e.mem.u32(context + 0x10));
    let mut lanes = [0u32; 4];
    for (lane, word) in (0u32..).zip(lanes.iter_mut()) {
        *word = e.mem.u32(cinfo + 0x10 + 4 * lane);
    }
    for (lane, word) in (0u32..).zip(lanes.iter()) {
        e.mem
            .set_u32(cinfo + 0x10 + 4 * lane, mulps_lane(scale, *word));
    }
    assign_pointer(e, clone + 0x14, me + 0x14);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4df0,
        crate::havok::methods::bhk_shape_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(context)
        )
    );
}

// Typed from 00ccbfa0
pub fn bhk_extended_mesh_shape_create_cinfo(e: &mut Engine, this: Ptr, created: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    let me = this.addr();
    let missing = e.mem.u32(me + 0xc) == 0;
    e.mem.set_u8(created, u8::from(missing));
    if missing {
        let block = allocate_aligned(e, 0x30);
        let constant = e.global::<u32>(CINFO_VECTOR_CONSTANT);
        e.mem.set_u32(block, 0);
        e.mem.set_u32(block + 4, 0);
        e.mem.set_u32(block + 8, 0);
        for lane in 0..4 {
            e.mem.set_u32(block + 0x10 + 4 * lane, constant);
        }
        e.mem.set_u32(me + 0xc, block);
        if e.mem.u32(me + 8) != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_bce0,
                crate::havok::shape_resources::bhk_extended_mesh_shape_copy_cinfo(
                    e,
                    crate::word_as(this),
                    crate::word_as(block)
                )
            );
        }
    }
    let cinfo = e.mem.u32(me + 0xc);
    e.mem.set_u32(word, saved);
    cinfo
}

// Typed from 00ccc080
pub fn bhk_extended_mesh_shape_init(e: &mut Engine, this: Ptr, cinfo: u32) {
    let (word, saved) = enter_scope(e);
    let me = this.addr();
    let block = allocate_havok(e, 0xf0);
    let float = x87_quiet_bits(e.global::<u32>(HK_SHAPE_FLOAT));
    let shape = engine_core::typed_call!(crate::havok::FAMILY, 0x00d5_69c0, crate::havok::extended_mesh_and_constraints::hkpextendedmeshshape_dispatch::hkp_extended_mesh_shape_construct(e,crate::word_as(block),crate::word_as(float),crate::word_as(0xcu32)); registers block, float, 0xcu32)
        .u32();
    e.mem.set_u32(shape + 0xb0, 0xf);
    let scale = x87_quiet_bits(e.mem.u32(cinfo + 8));
    e.mem.set_u32(shape + 0xe4, scale);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d5_54c0,
        crate::havok::collision_agents::initialize_count_2(
            e,
            crate::word_as(shape),
            crate::word_as(cinfo + 0x10)
        )
    );
    let data = e.mem.u32(cinfo + 4);
    if e.mem.u32(data + 8) != 0 {
        e.with_stack(0x54, |e, record| {
            let record = record.addr();
            let mut index = 0u32;
            let mut offset = 0u32;
            loop {
                let element = e.mem.u32(data + 0xc).wrapping_add(offset);
                e.mem.set_u8(record, 0);
                e.mem.set_u8(record + 1, 1);
                e.mem.set_u16(record + 2, 8);
                e.mem.set_u32(record + 4, 0);
                e.mem.set_u16(record + 8, 1);
                e.mem.set_u16(record + 0xa, 1);
                let block = e.mem.u32(element + 0x10);
                e.mem.set_u32(record + 0xc, block);
                e.mem.set_u32(record + 0x10, 0);
                let triangles = e.mem.u32(element + 8);
                e.mem.set_u32(record + 0x14, triangles);
                let vertices = e.mem.u32(element + 4);
                e.mem.set_u32(record + 0x18, vertices);
                e.mem.set_u32(record + 0x1c, 0xc);
                let vertex_count = e.mem.u32(element);
                e.mem.set_u32(record + 0x20, vertex_count);
                for lane in 0..4 {
                    e.mem.set_u32(record + 0x30 + 4 * lane, 0);
                }
                let indices = e.mem.u32(element + 0xc);
                e.mem.set_u32(record + 0x40, indices);
                e.mem.set_u32(record + 0x44, 6);
                e.mem.set_u8(record + 0x48, 2);
                e.mem.set_u8(record + 0x49, 0);
                e.mem.set_u32(record + 0x50, 0);
                e.vcall(shape, 0x34, &args![record]);
                offset = offset.wrapping_add(0x14);
                index += 1;
                if index >= e.mem.u32(data + 8) {
                    break;
                }
            }
        });
    }
    assign_pointer(e, me + 0x14, cinfo + 4);
    e.vcall(me, 0x8c, &args![shape]);
    e.call(STRIPS_HAVOK_RELEASE, &args![shape]);
    e.vcall(me, 0xbc, &args![cinfo]);
    e.mem.set_u32(word, saved);
}

// Typed from 00ccc440
pub fn load_mesh_part(e: &mut Engine, this: Ptr, stream: u32) {
    let (word, saved) = enter_scope(e);
    let me = this.addr();
    let reader = e.mem.u32(stream + 0x24c);
    stream_transfer(e, reader, 8, me, 4, Some(4), 1);
    let vertex_count = e.mem.u32(me);
    let size = saturating_times(vertex_count.wrapping_mul(3), 4);
    let vertices = e
        .call(
            EXTENDED_MEMORY_MANAGER_ALLOCATE,
            &args![EXTENDED_MEMORY_MANAGER, size],
        )
        .u32();
    let vertex_bytes = e.mem.u32(me).wrapping_mul(12);
    e.mem.set_u32(me + 4, vertices);
    let reader = e.mem.u32(stream + 0x24c);
    stream_transfer(e, reader, 8, vertices, vertex_bytes, Some(4), 1);
    let reader = e.mem.u32(stream + 0x24c);
    stream_transfer(e, reader, 8, me + 8, 4, Some(4), 1);
    let triangle_count = e.mem.u32(me + 8);
    let size = saturating_times(triangle_count.wrapping_mul(3), 2);
    let indices = e
        .call(
            EXTENDED_MEMORY_MANAGER_ALLOCATE,
            &args![EXTENDED_MEMORY_MANAGER, size],
        )
        .u32();
    let index_bytes = e.mem.u32(me + 8).wrapping_mul(6);
    e.mem.set_u32(me + 0xc, indices);
    let reader = e.mem.u32(stream + 0x24c);
    stream_transfer(e, reader, 8, indices, index_bytes, Some(2), 1);
    let (first, second) = e.with_stack(8, |e, locals| {
        let locals = locals.addr();
        let reader = e.mem.u32(stream + 0x24c);
        stream_transfer(e, reader, 8, locals, 4, Some(4), 1);
        let reader = e.mem.u32(stream + 0x24c);
        stream_transfer(e, reader, 8, locals + 4, 4, Some(4), 1);
        (e.mem.u32(locals), e.mem.u32(locals + 4))
    });
    let block = allocate_aligned(e, 0x18);
    e.mem.set_u32(block + 4, second);
    e.mem.set_u32(block, first);
    e.mem.set_u32(me + 0x10, block);
    e.mem.set_u32(word, saved);
}

// Typed from 00ccc620
pub fn save_mesh_part(e: &mut Engine, this: Ptr, stream: u32) {
    let me = this.addr();
    let writer = e.mem.u32(stream + 0x250);
    stream_transfer(e, writer, 0xc, me, 4, Some(4), 1);
    let vertex_bytes = e.mem.u32(me).wrapping_mul(12);
    let vertices = e.mem.u32(me + 4);
    let writer = e.mem.u32(stream + 0x250);
    stream_transfer(e, writer, 0xc, vertices, vertex_bytes, Some(4), 1);
    let writer = e.mem.u32(stream + 0x250);
    stream_transfer(e, writer, 0xc, me + 8, 4, Some(4), 1);
    let index_bytes = e.mem.u32(me + 8).wrapping_mul(6);
    let indices = e.mem.u32(me + 0xc);
    let writer = e.mem.u32(stream + 0x250);
    stream_transfer(e, writer, 0xc, indices, index_bytes, Some(2), 1);
    let block = e.mem.u32(me + 0x10);
    let writer = e.mem.u32(stream + 0x250);
    stream_transfer(e, writer, 0xc, block, 4, Some(4), 1);
    let writer = e.mem.u32(stream + 0x250);
    stream_transfer(e, writer, 0xc, block + 4, 4, Some(4), 1);
}

// Typed from 00ccc7e0
pub fn bhk_extended_mesh_shape_data_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let (word, saved) = enter_scope(e);
    let me = this.addr();
    let reader = e.mem.u32(stream + 0x24c);
    stream_transfer(e, reader, 8, me + 8, 4, Some(4), 1);
    let count = e.mem.u32(me + 8);
    let size = saturating_times(count, 0x14).saturating_add(4);
    let block = e
        .call(
            EXTENDED_MEMORY_MANAGER_ALLOCATE,
            &args![EXTENDED_MEMORY_MANAGER, size],
        )
        .u32();
    let array = if block != 0 {
        e.mem.set_u32(block, count);
        e.call(
            VECTOR_CONSTRUCTOR_ITERATOR,
            &args![
                block + 4,
                0x14u32,
                count,
                SUBPART_CONSTRUCTOR,
                SUBPART_DESTRUCTOR
            ],
        );
        block + 4
    } else {
        0
    };
    e.mem.set_u32(me + 0xc, array);
    if e.mem.u32(me + 8) != 0 {
        let mut index = 0u32;
        let mut offset = 0u32;
        loop {
            let element = e.mem.u32(me + 0xc).wrapping_add(offset);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_c440,
                crate::havok::shape_resources::load_mesh_part(
                    e,
                    crate::word_as(element),
                    crate::word_as(stream)
                )
            );
            offset = offset.wrapping_add(0x14);
            index += 1;
            if index >= e.mem.u32(me + 8) {
                break;
            }
        }
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00ccc980
pub fn split_mesh_parts(e: &mut Engine, this: Ptr, source: u32) {
    let (word, saved) = enter_scope(e);
    let mesh = e.mem.u32(source + 4);
    let data = allocate_wrapper_data(e);
    let subparts = u32::from(e.mem.u16(mesh + 0x10));
    let size = saturating_times(subparts, 0x14).saturating_add(4);
    let block = e
        .call(
            EXTENDED_MEMORY_MANAGER_ALLOCATE,
            &args![EXTENDED_MEMORY_MANAGER, size],
        )
        .u32();
    let array = if block != 0 {
        e.mem.set_u32(block, subparts);
        e.call(
            VECTOR_CONSTRUCTOR_ITERATOR,
            &args![
                block + 4,
                0x14u32,
                subparts,
                SUBPART_CONSTRUCTOR,
                SUBPART_DESTRUCTOR
            ],
        );
        block + 4
    } else {
        0
    };
    e.mem.set_u32(data + 0xc, array);
    let subparts = u32::from(e.mem.u16(mesh + 0x10));
    e.mem.set_u32(data + 8, subparts);
    e.with_stack(0x10, |e, indices| {
        let indices = indices.addr();
        e.mem.set_u16(indices + 8, 0);
        e.mem.set_u16(indices + 0xe, 1);
        e.mem.set_u16(indices + 0xa, 0);
        e.mem.set_u16(indices + 0xc, 0);
        e.mem.set_u32(indices + 4, 0);
        e.mem.set_u32(indices, EXTENDED_INDEX_ARRAY_VTABLE);
        if e.mem.u16(mesh + 0x10) != 0 {
            let mut base = 0u32;
            let mut entry = 0u32;
            let mut record_offset = 0u32;
            let mut element4 = array.wrapping_add(4);
            let mut subpart = 0u32;
            loop {
                let record = e.mem.u32(mesh + 0x24).wrapping_add(record_offset);
                let mut triangles = 0u32;

                loop {
                    let entry_count = e.mem.u16(mesh + 8);
                    let table = e.mem.u32(mesh + 0x14);
                    let at = table.wrapping_add((entry & 0xffff) * 8);
                    if (entry & 0xffff) as u16 >= entry_count {
                        break;
                    }
                    let first = u32::from(e.mem.u16(at));
                    let limit = (base & 0xffff).wrapping_add(e.mem.u32(record + 4));
                    if first >= limit {
                        break;
                    }
                    let second = u32::from(e.mem.u16(at + 2));
                    let third = u32::from(e.mem.u16(at + 4));
                    for value in [first, second, third] {
                        index_array_push(e, indices, (value.wrapping_sub(base) & 0xffff) as u16);
                    }
                    entry += 1;
                    triangles += 1;
                }
                let advance = if triangles == 0 {
                    let count = e.mem.u32(data + 8);
                    e.mem.set_u32(data + 8, count.wrapping_sub(1));
                    0
                } else {
                    let vertex_count = u32::from(e.mem.u16(record + 4));
                    let size = saturating_times(vertex_count * 3 + 3, 4);
                    let vertices = e
                        .call(
                            EXTENDED_MEMORY_MANAGER_ALLOCATE,
                            &args![EXTENDED_MEMORY_MANAGER, size],
                        )
                        .u32();
                    let base16 = base & 0xffff;
                    let limit = vertex_count + base16;
                    if (base16 as i32) < (limit as i32) {
                        let mut counter = base16;
                        let mut vertex = base16;
                        loop {
                            let source_offset = vertex.wrapping_mul(12);
                            let target = vertices.wrapping_add((vertex - base16).wrapping_mul(12));
                            for lane in 0..3 {
                                let table = e.mem.u32(mesh + 0x18);
                                let word = e.mem.u32(table.wrapping_add(source_offset) + 4 * lane);
                                e.mem.set_u32(target + 4 * lane, x87_quiet_bits(word));
                            }
                            counter += 1;
                            vertex = counter & 0xffff;
                            if (vertex as i32) >= (vertex_count + base16) as i32 {
                                break;
                            }
                        }
                    }
                    let index_words = u32::from(e.mem.u16(indices + 0xa));
                    let index_block = e
                        .call(
                            EXTENDED_MEMORY_MANAGER_ALLOCATE,
                            &args![EXTENDED_MEMORY_MANAGER, saturating_times(index_words, 2)],
                        )
                        .u32();
                    let index_data = e.mem.u32(indices + 4);
                    engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_44d0,
                        crate::crt::mem::memcpy(
                            e,
                            crate::word_as(index_block),
                            crate::word_as(index_data),
                            crate::word_as(index_words + index_words)
                        )
                    );
                    let small = allocate_aligned(e, 0x18);
                    let record_again = e.mem.u32(mesh + 0x24).wrapping_add(record_offset);
                    let first_word = e.mem.u32(record_again);
                    let second_word = e.mem.u32(record_again + 8);
                    e.mem.set_u32(small, first_word);
                    e.mem.set_u32(small + 4, second_word);
                    e.mem.set_u32(element4 + 0xc, small);
                    e.mem.set_u32(element4 - 4, vertex_count);
                    e.mem.set_u32(element4, vertices);
                    e.mem.set_u32(element4 + 8, index_block);
                    e.mem.set_u32(element4 + 4, triangles);
                    vertex_count
                };

                let size = e.mem.u16(indices + 0xa);
                if size > 0 {
                    let index_data = e.mem.u32(indices + 4);
                    for word in 0..u32::from(size) {
                        e.mem.set_u16(index_data + 2 * word, 0);
                    }
                }
                let subparts = u32::from(e.mem.u16(mesh + 0x10));
                base = base.wrapping_add(advance);
                record_offset = record_offset.wrapping_add(0xc);
                element4 = element4.wrapping_add(0x14);
                e.mem.set_u16(indices + 0xa, 0);
                subpart += 1;
                e.mem.set_u16(indices + 0xc, 0);
                if (subpart as i32) >= (subparts as i32) {
                    break;
                }
            }
        }

        e.with_stack(0x20, |e, wrapper| {
            let wrapper = wrapper.addr();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_baa0,
                crate::havok::shape_resources::retain_wrapped_object(
                    e,
                    crate::word_as(wrapper),
                    crate::word_as(data)
                )
            );
            let scale = x87_quiet_bits(e.mem.u32(source + 8));
            e.mem.set_u32(wrapper + 8, scale);
            for lane in 0..4 {
                let word = e.mem.u32(source + 0x10 + 4 * lane);
                e.mem.set_u32(wrapper + 0x10 + 4 * lane, word);
            }
            e.vcall(this.addr(), 0xb0, &args![wrapper]);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00ca_5620,
                crate::havok::shape_resources::destroy_mesh_info(e, crate::word_as(wrapper))
            );
        });
        let index_data = e.mem.u32(indices + 4);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_10f0,
            crate::dispatch::object_callbacks::release(e, crate::word_as(index_data))
        );
    });
    e.mem.set_u32(word, saved);
}

// Typed from 00cccf00
pub fn bhk_extended_mesh_shape_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let me = this.addr();
    e.with_stack(8, |e, locals| {
        let locals = locals.addr();
        e.vcall(me, 0xb4, &args![locals + 4]);
        let shape = e.mem.u32(me + 8);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_4d50,
            crate::havok::shape_queries_and_streams::bhkshape_query::bhk_shape_save_binary(
                e,
                crate::word_as(this),
                crate::word_as(stream)
            )
        );
        let scale = x87_quiet_bits(e.mem.u32(shape + 0xe4));
        e.mem.set_u32(locals, scale);
        let writer = e.mem.u32(stream + 0x250);
        stream_transfer(e, writer, 0xc, locals, 4, Some(4), 1);
        let writer = e.mem.u32(stream + 0x250);
        stream_transfer(e, writer, 0xc, shape + 0x80, 0x10, Some(0x10), 1);
        let data = e.mem.u32(me + 0x14);
        e.vcall(stream, 0x30, &args![data]);
        let flag = e.mem.u32(locals + 4);
        e.vcall(me, 0xa4, &args![flag]);
    });
}

// Typed from 00cccfd0
pub fn bhk_extended_mesh_shape_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let (word, saved) = enter_scope(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_2fd0,
        crate::havok::constraint_context::bhk_shape_collection_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let class_name = e.global::<u32>(SHAPE_RTTI);
    let text = e
        .call(COLLISION_NI_GET_VIEWER_STRING, &args![class_name])
        .u32();
    push_viewer_string(e, strings, text);
    e.mem.set_u32(word, saved);
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a5_b790, resize_pointer_array(Ptr, u32)),
        entry!(0x00c6_b7b0, bhk_ni_collision_object_get_face_up(Ptr, u32) -> bool),
        entry!(0x00c6_b860, named_object_scale_positive(Ptr, u32) -> bool),
        entry!(
            0x00c6_b980,
            bhk_ni_collision_object_set_world_object(Ptr<BhkNiCollisionObject>, Ptr)
        ),
        entry!(
            0x00c6_ba30,
            copy_collision_members(Ptr<BhkNiCollisionObject>, Ptr<BhkNiCollisionObject>, Ptr)
        ),
        entry!(0x00c6_bd00, bhk_ni_collision_object_reset_sim(Ptr, u8)),
        entry!(
            0x00c6_bd60,
            bhk_ni_collision_object_set_debug_display(Ptr<BhkNiCollisionObject>, bool)
        ),
        entry!(
            0x00c6_c110,
            bhk_ni_collision_object_synchronize_rec(Ptr, u32)
        ),
        entry!(
            0x00c6_c1d0,
            bhk_ni_collision_object_q_keyframe(Ptr<BhkNiCollisionObject>) -> bool
        ),
        entry!(
            0x00c6_c210,
            bhk_ni_collision_object_set_rigid_body_name(Ptr)
        ),
        entry!(
            0x00c6_c330,
            bhk_ni_collision_object_load_binary(Ptr<BhkNiCollisionObject>, Ptr)
        ),
        entry!(
            0x00c6_c380,
            bhk_ni_collision_object_save_binary(Ptr<BhkNiCollisionObject>, Ptr)
        ),
        entry!(
            0x00c6_c430,
            bhk_ni_collision_object_add_viewer_strings(Ptr<BhkNiCollisionObject>, Ptr)
        ),
        entry!(0x00c8_b000, bhk_list_shape_copy_members(Ptr, u32, u32)),
        entry!(0x00c8_b240, bhk_list_shape_register_streamables(Ptr, u32) -> u8),
        entry!(0x00c8_b2b0, retain_wrappers(Ptr)),
        entry!(0x00c8_b310, release_wrappers(Ptr)),
        entry!(0x00c8_b440, bhk_list_shape_can_share(Ptr, u32) -> u8),
        entry!(
            0x00c8_b4d0,
            bhk_list_shape_build_display_geometry(Ptr, u32, u32)
        ),
        entry!(0x00c8_b540, bhk_list_shape_q_sub_material(Ptr, u32) -> u32),
        entry!(0x00c8_b5e0, bhk_list_shape_link_object(Ptr, u32)),
        entry!(0x00c8_b8a0, bhk_list_shape_copy_cinfo(Ptr, u32)),
        entry!(0x00c8_baa0, bhk_list_shape_save_binary(Ptr, u32)),
        entry!(0x00c8_bcd0, bhk_list_shape_get_viewer_strings(Ptr, u32)),
        entry!(
            0x00ca_5360,
            bhk_packed_ni_tri_strips_shape_copy_cinfo(Ptr<BhkPackedNiTriStripsShape>, Ptr)
        ),
        entry!(
            0x00ca_5460,
            bhk_packed_ni_tri_strips_shape_copy_members(Ptr<BhkPackedNiTriStripsShape>, Ptr, Ptr)
        ),
        entry!(
            0x00ca_54c0,
            bhk_packed_ni_tri_strips_shape_register_streamables(
                Ptr<BhkPackedNiTriStripsShape>,
                Ptr,
            ) -> u8
        ),
        entry!(
            0x00ca_54f0,
            bhk_packed_ni_tri_strips_shape_is_equal(
                Ptr<BhkPackedNiTriStripsShape>,
                Ptr<BhkPackedNiTriStripsShape>,
            ) -> bool
        ),
        entry!(
            0x00ca_5540,
            bhk_packed_ni_tri_strips_shape_q_sub_material(
                Ptr<BhkPackedNiTriStripsShape>,
                u32,
            ) -> u32
        ),
        entry!(0x00ca_5580, initialize_mesh_info(Ptr) -> Ptr),
        entry!(0x00ca_5620, destroy_mesh_info(Ptr)),
        entry!(
            0x00ca_57a0,
            bhk_packed_ni_tri_strips_shape_create_cinfo(Ptr<BhkPackedNiTriStripsShape>, Ptr) -> Ptr
        ),
        entry!(
            0x00ca_59d0,
            bhk_packed_ni_tri_strips_shape_save_binary(Ptr<BhkPackedNiTriStripsShape>, Ptr)
        ),
        entry!(
            0x00ca_5b20,
            bhk_packed_ni_tri_strips_shape_get_viewer_strings(Ptr<BhkPackedNiTriStripsShape>, Ptr)
        ),
        entry!(
            0x00ca_5da0,
            bhk_packed_ni_tri_strips_shape_build_display_geometry(
                Ptr<BhkPackedNiTriStripsShape>,
                Ptr,
                Ptr,
            )
        ),
        entry!(
            0x00ca_6810,
            bhk_ni_tri_strips_shape_register_streamables(Ptr<BhkNiTriStripsShape>, Ptr) -> bool
        ),
        entry!(
            0x00ca_6880,
            bhk_ni_tri_strips_shape_is_equal(
                Ptr<BhkNiTriStripsShape>,
                Ptr<BhkNiTriStripsShape>,
            ) -> bool
        ),
        entry!(
            0x00ca_6920,
            bhk_ni_tri_strips_shape_get_sub_material_var_type(
                Ptr<BhkNiTriStripsShape>,
                u32,
                u32,
            ) -> bool
        ),
        entry!(
            0x00ca_6a80,
            bhk_ni_tri_strips_shape_init(Ptr<BhkNiTriStripsShape>, u32)
        ),
        entry!(
            0x00ca_6b60,
            bhk_ni_tri_strips_shape_build_display_geometry(Ptr<BhkNiTriStripsShape>, Ptr, u32)
        ),
        entry!(
            0x00ca_6d40,
            bhk_ni_tri_strips_shape_create_cinfo(Ptr<BhkNiTriStripsShape>, Ptr) -> Ptr
        ),
        entry!(
            0x00ca_6f10,
            bhk_ni_tri_strips_shape_get_viewer_strings(Ptr<BhkNiTriStripsShape>, Ptr)
        ),
        entry!(0x00ca_73c0, destroy_mesh_block(Ptr)),
        entry!(
            0x00ca_77f0,
            bhk_ni_tri_strips_shape_save_binary(Ptr<BhkNiTriStripsShape>, Ptr)
        ),
        entry!(
            0x00ca_7a70,
            bhk_ni_tri_strips_shape_load_binary(Ptr<BhkNiTriStripsShape>, Ptr)
        ),
        entry!(
            0x00cb_c650,
            bhk_liquid_action_load_binary(Ptr<BhkLiquidAction>, u32)
        ),
        entry!(
            0x00cb_c6a0,
            bhk_liquid_action_save_binary(Ptr<BhkLiquidAction>, u32)
        ),
        entry!(0x00cb_c7b0, copy_non_null_word(Ptr, Ptr)),
        entry!(0x00cb_c8f0, last_byte_index(Ptr, u32) -> i32),
        entry!(
            0x00cb_c920,
            bhk_liquid_action_destruct(Ptr<BhkLiquidAction>)
        ),
        entry!(
            0x00cb_cad0,
            bhk_liquid_action_create_cinfo(Ptr<BhkLiquidAction>, Ptr) -> u32
        ),
        entry!(
            0x00cb_cbd0,
            bhk_liquid_action_set_target_object(Ptr<BhkLiquidAction>, u32)
        ),
        entry!(
            0x00cb_ccb0,
            bhk_liquid_action_update(Ptr<BhkLiquidAction>, f32)
        ),
        entry!(
            0x00cb_d650,
            bhk_liquid_action_get_viewer_strings(Ptr<BhkLiquidAction>, u32)
        ),
        entry!(0x00cc_baa0, retain_wrapped_object(Ptr, u32) -> Ptr),
        entry!(0x00cc_bc00, bhk_extended_mesh_shape_destruct(Ptr)),
        entry!(0x00cc_bce0, bhk_extended_mesh_shape_copy_cinfo(Ptr, u32)),
        entry!(
            0x00cc_bf00,
            bhk_extended_mesh_shape_copy_members(Ptr, u32, u32)
        ),
        entry!(0x00cc_bfa0, bhk_extended_mesh_shape_create_cinfo(Ptr, u32) -> u32),
        entry!(0x00cc_c080, bhk_extended_mesh_shape_init(Ptr, u32)),
        entry!(0x00cc_c440, load_mesh_part(Ptr, u32)),
        entry!(0x00cc_c620, save_mesh_part(Ptr, u32)),
        entry!(
            0x00cc_c7e0,
            bhk_extended_mesh_shape_data_load_binary(Ptr, u32)
        ),
        entry!(0x00cc_c980, split_mesh_parts(Ptr, u32)),
        entry!(0x00cc_cf00, bhk_extended_mesh_shape_save_binary(Ptr, u32)),
        entry!(
            0x00cc_cfd0,
            bhk_extended_mesh_shape_get_viewer_strings(Ptr, u32)
        ),
    ]
}
