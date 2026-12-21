use super::HkStreamStatisticsCollector;
use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator as heap_allocator;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const NODE_SIZE: u32 = 0x58;

const SLOT_FREE: u32 = 8;

const DEFAULT_NODE_NAME: u32 = 0x010d_8038;

const SLOT_ALLOCATE: u32 = 4;

fn array_capacity(e: &Engine, array: u32) -> i32 {
    (e.mem.u32(array + 8) & CAPACITY_MASK) as i32
}

const CAPACITY_MASK: u32 = 0x3fff_ffff;

const COLLECTOR_VTABLE: u32 = 0x010d_8040;

const EMPTY_ARRAY_CAPACITY: u32 = 0x8000_0000;

const SLOT_ALLOCATE_BUFFER: u32 = 0xc;

const SLOT_FREE_BUFFER: u32 = 0x10;

const HEADER_SIZE: i32 = 6;

const COMMAND_PUSH: u8 = 0x50;

const SLOT_OBJECT_ID: u32 = 0x2c;

fn name_sizes(e: &mut Engine, name: Ptr) -> (i32, i32) {
    if name.is_null() {
        return (0, 0);
    }
    let length = typed_call!(
        FAMILY,
        0x00cb_10d0,
        crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_len(e, name)
    );
    let size = length.wrapping_add(1);
    (size, size % 2)
}

#[allow(clippy::too_many_arguments)]
fn write_command(
    e: &mut Engine,
    command: u32,
    kind: u8,
    first: u16,
    second: u16,
    name: Ptr,
    size: i32,
    padding: i32,
) {
    e.mem.set_u8(command, kind);
    e.mem.set_u8(
        command.wrapping_add(1),
        (size.wrapping_add(padding)).to_le_bytes()[0],
    );
    e.mem.set_u16(command.wrapping_add(2), first);
    e.mem.set_u16(command.wrapping_add(4), second);
    if size > 0 {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00cb_1260, crate::dispatch::forward::hk_string_mem_cpy(e,crate::word_as(Ptr::<()>::new(command.wrapping_add(HEADER_SIZE as u32))),crate::word_as(name),crate::word_as(size as u32)); registers Ptr::<()>::new(command.wrapping_add(HEADER_SIZE as u32)),
                name,
                size as u32).ptr::<()>();
        if padding != 0 {
            e.mem.set_u8(
                command
                    .wrapping_add(size as u32)
                    .wrapping_add(HEADER_SIZE as u32),
                0,
            );
        }
    }
}

const COMMAND_CHUNK: u8 = 0x43;

fn has_room(e: &Engine, this: Ptr<HkStreamStatisticsCollector>) -> bool {
    let size = e.get(this, HkStreamStatisticsCollector::m_size);
    (e.get(this, HkStreamStatisticsCollector::m_capacityAndFlags) & CAPACITY_MASK) as i32
        > size.wrapping_add(COMMAND_ROOM)
}

const COMMAND_ROOM: i32 = 0x46;

const COMMAND_POP: u8 = 0x70;

const SELF_NODE_NAME: u32 = 0x010d_8060;

fn truncate(e: &mut Engine, bits: u32) -> i32 {
    engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, x87_load32(bits)); registers x87_load32(bits)).i32()
}

const ROOT_NODE_NAME: u32 = 0x0106_3cbc;

fn destroy_node(e: &mut Engine, node: u32) {
    if node != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_d0a0, crate::havok::monitor_analysis::hkmonitorstreamanalyzer_dispatch::hk_monitor_stream_analyzer_node_destructor(e,crate::word_as(Ptr::<()>::new(node))));
        let allocator = heap_allocator(e);
        e.vcall(allocator, SLOT_FREE, &args![node, NODE_SIZE]);
    }
}

fn push_pointer(e: &mut Engine, array: u32, value: u32) {
    let allocator = heap_allocator(e);
    if e.mem.i32(array + 4) == array_capacity(e, array) {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

fn release_pointer_array(e: &mut Engine, array: u32) {
    let allocator = heap_allocator(e);
    let capacity_word = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity_word as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            SLOT_FREE_BUFFER,
            &args![data, (capacity_word & CAPACITY_MASK).wrapping_mul(4)],
        );
    }
}

fn enter_object(e: &mut Engine, this: Ptr<HkStreamStatisticsCollector>, object: u32) -> bool {
    if !has_room(e, this) || object == 0 {
        return false;
    }
    let map = this.addr().wrapping_add(0x20);
    if engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(map),crate::word_as(object),crate::word_as(0u32)); registers map, object, 0u32)
        .u32()
        != 0
    {
        return false;
    }
    let allocator = heap_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1870,
        crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(
            e,
            crate::word_as(map),
            crate::word_as(allocator),
            crate::word_as(object),
            crate::word_as(1u32)
        )
    );
    true
}

// Typed from 00ddf070
pub fn new_node(e: &mut Engine, eax: Ptr, ebx: Ptr, parent: Ptr, first: i32, second: i32) -> Ptr {
    let second = if second == 0 { first } else { second };
    let mut name = eax.addr();
    if name == 0 {
        name = DEFAULT_NODE_NAME;
    }
    let mut node = 0u32;
    if !parent.is_null() {
        let mut index = 0i32;
        while index < e.mem.i32(parent.addr() + 0x34) {
            let children = e.mem.u32(parent.addr() + 0x30);
            let child = e
                .mem
                .u32(children.wrapping_add((index as u32).wrapping_mul(4)));
            let child_name = e.mem.u32(child.wrapping_add(0x4c));
            if typed_call!(
                FAMILY,
                0x00cb_0fa0,
                crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(
                    e,
                    Ptr::new(child_name),
                    Ptr::new(name)
                )
            ) == 0
            {
                let children = e.mem.u32(parent.addr() + 0x30);
                node = e
                    .mem
                    .u32(children.wrapping_add((index as u32).wrapping_mul(4)));
                break;
            }
            index += 1;
        }
    }
    if node == 0 {
        if !ebx.is_null() && name != 0 {
            let names = ebx.addr();
            e.with_stack(4, |e, temporary| {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0b80, crate::havok::operations::hk_string_ptr_hk_string_ptr_ov2(e, crate::word_as(temporary), crate::word_as(name)); words temporary, name);
                let allocator = heap_allocator(e);
                if e.mem.i32(names + 4) == array_capacity(e, names) {
                    typed_call!(
                        FAMILY,
                        0x00c9_0940,
                        crate::havok::world::reserve_more(
                            e,
                            Ptr::new(allocator),
                            Ptr::new(names),
                            4i32
                        )
                    );
                }
                let size = e.mem.u32(names + 4);
                let data = e.mem.u32(names);
                let slot = data.wrapping_add(size.wrapping_mul(4));
                if slot != 0 {
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0bd0, crate::havok::operations::hk_string_ptr_hk_string_ptr_ov3(e, crate::word_as(slot), crate::word_as(temporary)); words slot, temporary);
                }
                e.mem.set_u32(names + 4, size.wrapping_add(1));
                typed_call!(
                    FAMILY,
                    0x00cb_0c00,
                    crate::havok::operations::hk_string_ptr_dtor(e, temporary.cast())
                );
            });
            let size = e.mem.u32(names + 4);
            let data = e.mem.u32(names);
            name = e
                .mem
                .u32(data.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4))
                & 0xffff_fffe;
        }
        let allocator = heap_allocator(e);
        let block = e.vcall(allocator, SLOT_ALLOCATE, &args![NODE_SIZE]).u32();
        node = if block == 0 {
            0
        } else {
            typed_call!(
                FAMILY,
                0x00e0_d000,
                crate::havok::allocator_tables::hkmonitorstreamanalyzer_node(
                    e,
                    Ptr::new(block),
                    parent,
                    name,
                    1u32
                )
            )
            .addr()
        };
    }
    let count = e.mem.u16(node.wrapping_add(0x20)).wrapping_add(1);
    e.mem.set_u16(node.wrapping_add(0x20), count);
    let total = x87_add(f64::from(first), x87_m32(e.mem.u32(node)));
    let count = e.mem.u16(node.wrapping_add(0x22)).wrapping_add(1);
    e.mem.set_u16(node.wrapping_add(0x22), count);
    e.mem.set_u32(node, x87_store32(total));
    let total = x87_add(f64::from(second), x87_m32(e.mem.u32(node.wrapping_add(4))));
    e.mem.set_u32(node.wrapping_add(4), x87_store32(total));
    Ptr::new(node)
}

// Typed from 00ddf170
pub fn hk_stream_statistics_collector_hk_stream_statistics_collector(
    e: &mut Engine,
    this: Ptr<HkStreamStatisticsCollector>,
    registry: u32,
    buffer_size: i32,
) -> Ptr<HkStreamStatisticsCollector> {
    typed_call!(
        FAMILY,
        0x00d0_6f50,
        crate::havok::lifecycle::hk_statistics_collector_constructor(e, this.cast(), registry)
    );
    e.mem.set_u32(this.addr(), COLLECTOR_VTABLE);
    e.set(this, HkStreamStatisticsCollector::m_data, Ptr::NULL);
    e.set(this, HkStreamStatisticsCollector::m_size, 0);
    e.set(
        this,
        HkStreamStatisticsCollector::m_capacityAndFlags,
        EMPTY_ARRAY_CAPACITY,
    );
    let allocator = heap_allocator(e);
    let (data, size, capacity) = if buffer_size == 0 {
        (0u32, 0i32, EMPTY_ARRAY_CAPACITY)
    } else {
        e.with_stack(4, |e, request| {
            e.mem.set_i32(request.addr(), buffer_size);
            let block = e
                .vcall(allocator, SLOT_ALLOCATE_BUFFER, &args![request])
                .u32();
            let granted = e.mem.i32(request.addr());
            let capacity = if granted == 0 {
                EMPTY_ARRAY_CAPACITY
            } else {
                granted as u32
            };
            (block, granted, capacity)
        })
    };
    e.set(this, HkStreamStatisticsCollector::m_size, size);
    e.set(this, HkStreamStatisticsCollector::m_data, Ptr::new(data));
    e.set(
        this,
        HkStreamStatisticsCollector::m_capacityAndFlags,
        capacity,
    );
    e.set(this, HkStreamStatisticsCollector::m_mapElem, 0);
    e.set(this, HkStreamStatisticsCollector::m_mapNumElems, 0);
    e.set(this, HkStreamStatisticsCollector::m_mapHashMod, -1);
    let map = this.addr().wrapping_add(0x20);
    let allocator = heap_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1fe0,
        crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(
            e,
            crate::word_as(map),
            crate::word_as(allocator),
            crate::word_as(0u32)
        )
    );
    let allocator = heap_allocator(e);
    let masked = e.mem.i32(this.addr() + 0x1c) & CAPACITY_MASK as i32;
    if masked < 0 {
        // Unreachable in the exe: the masked capacity is never negative.
        let doubled = masked.wrapping_add(masked);
        let count = if doubled <= 0 { 0 } else { doubled };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(this.addr().wrapping_add(0x14)),
                count,
                1i32
            )
        );
    }
    e.set(this, HkStreamStatisticsCollector::m_size, 0);
    this
}

// Typed from 00ddf2a0
pub fn copies_and_swaps_the_header_numbers(
    e: &mut Engine,
    this: Ptr<HkStreamStatisticsCollector>,
    source: Ptr,
    size: i32,
    swap: u8,
) {
    let array = this.addr().wrapping_add(0x14);
    let allocator = heap_allocator(e);
    let capacity = array_capacity(e, array);
    if capacity < size {
        let doubled = capacity.wrapping_add(capacity);
        let count = if size < doubled { doubled } else { size };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(e, Ptr::new(allocator), Ptr::new(array), count, 1i32)
        );
    }
    e.mem.set_i32(array + 4, size);
    let data = e.mem.u32(array);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00cb_1260, crate::dispatch::forward::hk_string_mem_cpy(e,crate::word_as(Ptr::<()>::new(data)),crate::word_as(source),crate::word_as(size as u32)); registers Ptr::<()>::new(data),
            source,
            size as u32).ptr::<()>();
    if swap != 0 {
        let mut offset = 0i32;
        if e.get(this, HkStreamStatisticsCollector::m_size) > offset {
            loop {
                let data = e.mem.u32(array);
                let header = data.wrapping_add(offset as u32);
                let first = e.mem.u16(header.wrapping_add(2));
                e.mem.set_u16(header.wrapping_add(2), first.swap_bytes());
                let second = e.mem.u16(header.wrapping_add(4));
                e.mem.set_u16(header.wrapping_add(4), second.swap_bytes());
                let payload = i32::from(e.mem.u8(header.wrapping_add(1)));
                offset = offset.wrapping_add(payload).wrapping_add(HEADER_SIZE);
                if offset >= e.get(this, HkStreamStatisticsCollector::m_size) {
                    break;
                }
            }
        }
    }
}

// Typed from 00ddf370
pub fn new_command(e: &mut Engine, esi: Ptr, payload: i32) -> u32 {
    let array = esi.addr();
    let address = if e.mem.i32(array + 4) > 0 {
        e.mem.u32(array).wrapping_add(e.mem.u32(array + 4))
    } else {
        let allocator = heap_allocator(e);
        if e.mem.i32(array + 4) == array_capacity(e, array) {
            typed_call!(
                FAMILY,
                0x00c9_0940,
                crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 1i32)
            );
        }
        let size = e.mem.u32(array + 4);
        let start = e.mem.u32(array).wrapping_add(size);
        e.mem.set_u32(array + 4, size.wrapping_add(1));
        let allocator = heap_allocator(e);
        let masked = array_capacity(e, array);
        if masked < 0 {
            // Unreachable in the exe: the masked capacity is never negative.
            let doubled = masked.wrapping_add(masked);
            let count = if doubled <= 0 { 0 } else { doubled };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(e, Ptr::new(allocator), Ptr::new(array), count, 1i32)
            );
        }
        e.mem.set_u32(array + 4, 0);
        start
    };
    let size = e.mem.i32(array + 4);
    let new_size = payload.wrapping_add(size).wrapping_add(HEADER_SIZE);
    let allocator = heap_allocator(e);
    let capacity = array_capacity(e, array);
    if capacity < new_size {
        let doubled = capacity.wrapping_add(capacity);
        let count = if new_size < doubled {
            doubled
        } else {
            new_size
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(e, Ptr::new(allocator), Ptr::new(array), count, 1i32)
        );
    }
    e.mem.set_i32(array + 4, new_size);
    address
}

// Typed from 00ddf420
pub fn hk_stream_statistics_collector_start_object(
    e: &mut Engine,
    this: Ptr<HkStreamStatisticsCollector>,
    name: Ptr,
    address: u32,
    size: i32,
) {
    let (name_size, padding) = name_sizes(e, name);
    let command = typed_call!(
        FAMILY,
        0x00dd_f370,
        crate::havok::streams_and_strings::hkstreamstatisticscollector_scene::new_command(
            e,
            Ptr::<()>::new(this.addr().wrapping_add(0x14)),
            padding.wrapping_add(name_size)
        )
    );
    let second = if size == 0 {
        0
    } else {
        let allocator = heap_allocator(e);
        e.vcall(allocator, SLOT_OBJECT_ID, &args![address, size])
            .u16()
    };
    write_command(
        e,
        command,
        COMMAND_PUSH,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
        second,
        name,
        name_size,
        padding,
    );
}

// Typed from 00ddf4d0
pub fn hk_stream_statistics_collector_add_chunk(
    e: &mut Engine,
    this: Ptr<HkStreamStatisticsCollector>,
    _unused_0: u32,
    name: Ptr,
    address: u32,
    used: u32,
    size: i32,
) {
    if !has_room(e, this) || (used == 0 && size == 0) {
        return;
    }
    let (name_size, padding) = name_sizes(e, name);
    let command = typed_call!(
        FAMILY,
        0x00dd_f370,
        crate::havok::streams_and_strings::hkstreamstatisticscollector_scene::new_command(
            e,
            Ptr::<()>::new(this.addr().wrapping_add(0x14)),
            padding.wrapping_add(name_size)
        )
    );
    let second = if size == 0 {
        0
    } else {
        let allocator = heap_allocator(e);
        e.vcall(allocator, SLOT_OBJECT_ID, &args![address, size])
            .u16()
    };
    write_command(
        e,
        command,
        COMMAND_CHUNK,
        u16::from_le_bytes([used.to_le_bytes()[0], used.to_le_bytes()[1]]),
        second,
        name,
        name_size,
        padding,
    );
}

// Typed from 00ddf5a0
pub fn hk_stream_statistics_collector_push_dir(
    e: &mut Engine,
    this: Ptr<HkStreamStatisticsCollector>,
    name: Ptr,
) {
    if !has_room(e, this) {
        return;
    }
    let (name_size, padding) = name_sizes(e, name);
    let command = typed_call!(
        FAMILY,
        0x00dd_f370,
        crate::havok::streams_and_strings::hkstreamstatisticscollector_scene::new_command(
            e,
            Ptr::<()>::new(this.addr().wrapping_add(0x14)),
            padding.wrapping_add(name_size)
        )
    );
    write_command(e, command, COMMAND_PUSH, 0, 0, name, name_size, padding);
}

// Typed from 00ddf680
pub fn sum_nodes(e: &mut Engine, node: Ptr, names: Ptr) {
    if node.is_null() {
        return;
    }
    let node_address = node.addr();
    let child_count = e.mem.i32(node_address + 0x34);
    if child_count == 0 {
        return;
    }
    let mut index = 0i32;
    if child_count > 0 {
        loop {
            let children = e.mem.u32(node_address + 0x30);
            let child = e
                .mem
                .u32(children.wrapping_add((index as u32).wrapping_mul(4)));
            typed_call!(
                FAMILY,
                0x00dd_f680,
                crate::havok::streams_and_strings::hkstreamstatisticscollector_scene::sum_nodes(
                    e,
                    Ptr::new(child),
                    names
                )
            );
            index += 1;
            if index >= e.mem.i32(node_address + 0x34) {
                break;
            }
        }
    }
    let first_bits = e.mem.u32(node_address);
    if f32::from_bits(first_bits) != 0.0 {
        let second_bits = e.mem.u32(node_address + 4);
        let second = truncate(e, second_bits);
        let first_bits = e.mem.u32(node_address);
        let first = truncate(e, first_bits);
        let own = typed_call!(
            FAMILY,
            0x00dd_f070,
            crate::havok::streams_and_strings::hkstreamstatisticscollector_scene::new_node(
                e,
                Ptr::new(SELF_NODE_NAME),
                names,
                node,
                first,
                second
            )
        )
        .cast::<()>();
        let size = e.mem.i32(node_address + 0x34);
        let children = e.mem.u32(node_address + 0x30);
        if e.mem.u32(
            children
                .wrapping_add((size as u32).wrapping_mul(4))
                .wrapping_sub(4),
        ) == own.addr()
        {
            e.mem.set_i32(node_address + 0x34, size.wrapping_sub(1));
            let allocator = heap_allocator(e);
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), own.addr());
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x00d1_0710, crate::dispatch::forward::hkpcontinuoussimulation_forward_array_insert_at(e, crate::word_as(node_address + 0x30), crate::word_as(allocator), crate::word_as(0u32), crate::word_as(slot)); words node_address + 0x30, allocator, 0u32, slot);
            });
        }
    }
    e.mem.set_u32(node_address, 0);
    e.mem.set_u32(node_address + 4, 0);
    let mut index = 0i32;
    if e.mem.i32(node_address + 0x34) > index {
        loop {
            let children = e.mem.u32(node_address + 0x30);
            let child = e
                .mem
                .u32(children.wrapping_add((index as u32).wrapping_mul(4)));
            index += 1;
            let first = x87_add(
                x87_load32(e.mem.u32(child)),
                x87_m32(e.mem.u32(node_address)),
            );
            e.mem.set_u32(node_address, x87_store32(first));
            let second = x87_add(
                x87_load32(e.mem.u32(child + 4)),
                x87_m32(e.mem.u32(node_address + 4)),
            );
            e.mem.set_u32(node_address + 4, x87_store32(second));
            if index >= e.mem.i32(node_address + 0x34) {
                break;
            }
        }
    }
}

// Typed from 00ddf740
pub fn hk_stream_statistics_collector_make_tree(
    e: &mut Engine,
    this: Ptr<HkStreamStatisticsCollector>,
    roots: Ptr,
    names: Ptr,
) {
    let roots_address = roots.addr();
    e.with_stack(0xc, |e, stack| {
        let stack_address = stack.addr();
        e.mem.set_u32(stack_address, 0);
        e.mem.set_u32(stack_address + 4, 0);
        e.mem.set_u32(stack_address + 8, EMPTY_ARRAY_CAPACITY);
        let root = if e.mem.i32(roots_address + 4) <= 0 {
            let allocator = heap_allocator(e);
            let block = e.vcall(allocator, SLOT_ALLOCATE, &args![NODE_SIZE]).u32();
            let made = if block == 0 {
                0
            } else {
                typed_call!(FAMILY,0x00e0_d000, crate::havok::allocator_tables::hkmonitorstreamanalyzer_node(e, Ptr::new(block), Ptr::new(0u32), ROOT_NODE_NAME, 1u32)).addr()
            };
            push_pointer(e, roots_address, made);
            made
        } else {
            let first = e.mem.u32(e.mem.u32(roots_address));
            if e.mem.i32(roots_address + 4) > 1 {
                loop {
                    let size = e.mem.u32(roots_address + 4);
                    let data = e.mem.u32(roots_address);
                    let last = e
                        .mem
                        .u32(data.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4));
                    destroy_node(e, last);
                    let size = e.mem.i32(roots_address + 4);
                    e.mem.set_i32(roots_address + 4, size.wrapping_sub(1));
                    if e.mem.i32(roots_address + 4) <= 1 {
                        break;
                    }
                }
            }
            first
        };
        push_pointer(e, stack_address, root);
        let mut offset = 0i32;
        let mut finished = true;
        if e.get(this, HkStreamStatisticsCollector::m_size) > offset {
            loop {
                let data = e.get(this, HkStreamStatisticsCollector::m_data).addr();
                let command = data.wrapping_add(offset as u32);
                let payload = e.mem.u8(command.wrapping_add(1));
                let name = if payload > 0 {
                    command.wrapping_add(HEADER_SIZE as u32)
                } else {
                    0
                };
                let advance = i32::from(payload) + HEADER_SIZE;
                let kind = e.mem.u8(command);
                let top_of_stack = |e: &Engine| {
                    let size = e.mem.u32(stack_address + 4);
                    let data = e.mem.u32(stack_address);
                    e.mem
                        .u32(data.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4))
                };
                match kind {
                    COMMAND_CHUNK => {
                        let parent = top_of_stack(&*e);
                        let first = i32::from(e.mem.u16(command.wrapping_add(2)));
                        let second = i32::from(e.mem.u16(command.wrapping_add(4)));
                        typed_call!(FAMILY,0x00dd_f070, crate::havok::streams_and_strings::hkstreamstatisticscollector_scene::new_node(e, Ptr::new(name), names, Ptr::new(parent), first, second)).cast::<()>();
                    }
                    COMMAND_PUSH => {
                        let parent = top_of_stack(&*e);
                        let first = i32::from(e.mem.u16(command.wrapping_add(2)));
                        let second = i32::from(e.mem.u16(command.wrapping_add(4)));
                        let node =
                            typed_call!(FAMILY,0x00dd_f070, crate::havok::streams_and_strings::hkstreamstatisticscollector_scene::new_node(e, Ptr::new(name), names, Ptr::new(parent), first, second)).cast::<()>();
                        push_pointer(e, stack_address, node.addr());
                    }
                    COMMAND_POP => {
                        let size = e.mem.i32(stack_address + 4);
                        e.mem.set_i32(stack_address + 4, size.wrapping_sub(1));
                    }
                    _ => {
                        finished = false;
                        break;
                    }
                }
                offset = offset.wrapping_add(advance);
                if offset >= e.get(this, HkStreamStatisticsCollector::m_size) {
                    break;
                }
            }
        }
        if finished {
            typed_call!(FAMILY,0x00dd_f680, crate::havok::streams_and_strings::hkstreamstatisticscollector_scene::sum_nodes(e, Ptr::new(root), names));
        }
        release_pointer_array(e, stack_address);
    });
}

// Typed from 00ddf970
pub fn hk_stream_statistics_collector_write_statistics(
    e: &mut Engine,
    this: Ptr<HkStreamStatisticsCollector>,
    _unused_0: u32,
    _unused_1: u32,
) {
    e.with_stack(0xc, |e, roots| {
        let roots_address = roots.addr();
        e.mem.set_u32(roots_address, 0);
        e.mem.set_u32(roots_address + 4, 0);
        e.mem.set_u32(roots_address + 8, EMPTY_ARRAY_CAPACITY);
        typed_call!(FAMILY,0x00dd_f740, crate::havok::streams_and_strings::hkstreamstatisticscollector_scene::hk_stream_statistics_collector_make_tree(e, this.cast(), roots, Ptr::NULL));
        if e.mem.i32(roots_address + 4) != 0 {
            loop {
                let size = e.mem.u32(roots_address + 4);
                let data = e.mem.u32(roots_address);
                let node = e
                    .mem
                    .u32(data.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4));
                destroy_node(e, node);
                let size = e.mem.i32(roots_address + 4).wrapping_sub(1);
                e.mem.set_i32(roots_address + 4, size);
                if size == 0 {
                    break;
                }
            }
        }
        release_pointer_array(e, roots_address);
    });
}

// Typed from 00ddfa10
pub fn hk_stream_statistics_collector_add_referenced_object(
    e: &mut Engine,
    this: Ptr<HkStreamStatisticsCollector>,
    name: Ptr,
    object: Ptr,
    flags: u8,
) {
    if !enter_object(e, this, object.addr()) {
        return;
    }
    if flags & 1 == 0 {
        let size = typed_call!(
            FAMILY,
            0x00d0_6d90,
            crate::havok::methods::hk_statistics_collector_get_referenced_object_size(
                e,
                this.cast(),
                object.addr()
            )
        ) as i32;
        typed_call!(FAMILY,0x00dd_f420, crate::havok::streams_and_strings::hkstreamstatisticscollector_scene::hk_stream_statistics_collector_start_object(e, this.cast(), name, object.addr(), size));
    }
    let vtable = e.mem.u32(object.addr());
    let contents = typed_call!(
        FAMILY,
        0x00d0_6d50,
        crate::havok::methods::get_slot(e, this.cast(), object)
    );
    let calculate = e.mem.u32(vtable.wrapping_add(8));
    e.call(calculate, &args![object, this, contents]);
    if flags & 1 == 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00dd_f020,
            crate::dispatch::forward::hk_stream_statistics_collector_add_known(
                e,
                crate::word_as(Ptr::<()>::new(this.addr()))
            )
        );
    }
}

// Typed from 00ddfab0
pub fn hk_stream_statistics_collector_add_object(
    e: &mut Engine,
    this: Ptr<HkStreamStatisticsCollector>,
    class: Ptr,
    name: Ptr,
    object: Ptr,
    flags: u8,
) {
    if !enter_object(e, this, object.addr()) {
        return;
    }
    if flags & 1 == 0 {
        let size = typed_call!(
            FAMILY,
            0x00d4_70d0,
            crate::havok::fields::hk_class_get_object_size(e, class)
        );
        typed_call!(FAMILY,0x00dd_f420, crate::havok::streams_and_strings::hkstreamstatisticscollector_scene::hk_stream_statistics_collector_start_object(e, this.cast(), name, object.addr(), size));
    }
    typed_call!(
        FAMILY,
        0x00cf_6920,
        crate::havok::entity_simulation::hk_statistics_collector_util_add_class_contents_all(
            e,
            object.addr(),
            class.addr(),
            this.addr()
        )
    );
    if flags & 1 == 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00dd_f020,
            crate::dispatch::forward::hk_stream_statistics_collector_add_known(
                e,
                crate::word_as(Ptr::<()>::new(this.addr()))
            )
        );
    }
}
