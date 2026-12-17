use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn allocate(e: &mut Engine, size: u32) -> u32 {
    let allocator = allocator(e);
    e.vcall(allocator, 4, &args![size]).u32()
}

fn grow_array(e: &mut Engine, array: u32, wanted: i32, element_size: u32) {
    let allocator = allocator(e);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                new_capacity,
                element_size as i32
            )
        );
    }
}

fn init_empty_array(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}

fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

fn convert_contact_group_in_frame(
    e: &mut Engine,
    frame: u32,
    converter: Ptr,
    group: Ptr,
    container: Ptr,
) {
    let converter = converter.addr();
    let group = group.addr();
    let container = container.addr();
    let mut data: u32 = 0;
    let mut capacity: u32 = 0x8000_0000;
    let allocator_object = allocator(e);
    if 0 < e.mem.i32(group + 0x2c) {
        let wanted = e.mem.i32(group + 0x2c).wrapping_mul(4);
        let bytes = frame + 0x28;
        e.mem.set_i32(bytes, wanted);
        data = e.vcall(allocator_object, 0xc, &args![bytes]).u32();
        let granted = e.mem.i32(bytes);
        capacity = (granted.wrapping_add((granted >> 31) & 3) >> 2) as u32;
    }
    let count = e.mem.i32(group + 0x2c);
    let source = e.mem.u32(group + 0x28);
    if count > 0 {
        for index in 0..count as u32 {
            let item = e.mem.u32(source.wrapping_add(index.wrapping_mul(4)));
            e.mem
                .set_u32(data.wrapping_add(index.wrapping_mul(4)), item);
        }
    }
    let inserted_count = e.mem.u32(group + 0x38);
    let inserted = e.mem.u32(group + 0x34);
    let allocator_object = allocator(e);
    let array = frame + 0x14;
    e.mem.set_u32(array, data);
    e.mem.set_u32(array + 4, count as u32);
    e.mem.set_u32(array + 8, capacity);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_1e20,
        crate::havok::operations::hkvisualdebugger_invoke(
            e,
            crate::word_as(array),
            crate::word_as(allocator_object),
            crate::word_as(count),
            crate::word_as(inserted),
            crate::word_as(inserted_count)
        )
    );

    let data = e.mem.u32(array);
    let count = e.mem.i32(array + 4);
    let capacity = e.mem.u32(array + 8);
    if count > 0 {
        let mut item_index: u32 = 0;
        loop {
            let mut item = e.mem.u32(data.wrapping_add(item_index.wrapping_mul(4)));
            let mut block_index: i32 = 0;
            if e.mem.i32(item + 0x60) > 0 {
                loop {
                    let current = e.mem.u32(data.wrapping_add(item_index.wrapping_mul(4)));
                    let blocks = e.mem.u32(current + 0x5c);
                    let block = e
                        .mem
                        .u32(blocks.wrapping_add((block_index as u32).wrapping_mul(4)));
                    block_index += 1;
                    let end = if block_index == e.mem.i32(current + 0x60) {
                        e.mem.u32(item + 0x58).wrapping_add(block)
                    } else {
                        block.wrapping_add(0x200)
                    };
                    let mut entry = block;
                    while entry < end {
                        let fresh = allocate(e, 0x140);
                        e.mem.set_u16(fresh + 4, 0x140);
                        let record = engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_e930, crate::havok::allocator_tables::hkpsavecontactpointsutil_construct(e,crate::word_as(fresh)); registers fresh).u32();
                        let context = e.mem.u32(group + 0x78);
                        let failed = engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_d720, crate::havok::contact_storage::hkpsavecontactpointsutil_saved_contacts::hkp_save_contact_points_util_serialize_collision_entry(e,crate::word_as(converter),crate::word_as(entry),crate::word_as(context),crate::word_as(record)); registers converter, entry, context, record)
                            .u32();
                        if failed == 0 {
                            typed_call!(FAMILY,0x00dc_ec70, crate::havok::components::hkpphysicssystemwithcontacts_update_add_reference(e, Ptr::new(container), record));
                        }
                        e.call(REMOVE_REFERENCE, &args![record]);
                        entry = entry.wrapping_add(u32::from(e.mem.u8(entry + 3)));
                    }
                    item = e.mem.u32(data.wrapping_add(item_index.wrapping_mul(4)));
                    if block_index >= e.mem.i32(item + 0x60) {
                        break;
                    }
                }
            }
            item_index += 1;
            if item_index as i32 >= count {
                break;
            }
        }
    }
    let allocator_object = allocator(e);
    if (capacity as i32) >= 0 {
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator_object, 0x10, &args![data, bytes]);
    }
}

const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

const MAP_FIND_KEY: u32 = 0x00cb_18f0;

const MAP_INSERT: u32 = 0x00cb_1870;

const MAP_RESERVE: u32 = 0x00cb_1fe0;

fn serialize_1n_track_in_frame(
    e: &mut Engine,
    frame: u32,
    source: u32,
    context: Ptr,
    track: u32,
) -> u32 {
    let (track_at, size_at, kind_at) = (frame + 0x14, frame + 0x18, frame + 0x24);
    let mut item_index: i32 = 0;
    loop {
        let item = e.mem.u32(
            e.mem
                .u32(source)
                .wrapping_add((item_index as u32).wrapping_mul(4)),
        );
        let end = e.mem.u32(item).wrapping_add(item).wrapping_add(0x10);
        let mut cursor = item.wrapping_add(0x10);
        if cursor < end {
            loop {
                e.mem.set_u32(track_at, 0);
                e.mem.set_u32(size_at, 0);
                let record = allocate(e, 0x20);
                if record != 0 {
                    e.mem.set_u32(record, 0);
                    e.mem.set_u32(record + 4, 0);
                    e.mem.set_u32(record + 8, 0x8000_0000);
                    e.mem.set_u32(record + 0xc, 0);
                    e.mem.set_u32(record + 0x10, 0);
                    e.mem.set_u32(record + 0x14, 0x8000_0000);
                    e.mem.set_u32(record + 0x18, u32::MAX);
                }
                let failed = engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_d550, crate::havok::contact_storage::hkpsavecontactpointsutil_saved_contacts::hkp_save_contact_points_util_serialize_entry(e,crate::word_as(cursor),crate::word_as(0u32),crate::word_as(context),crate::word_as(size_at),crate::word_as(kind_at),crate::word_as(track_at),crate::word_as(record)); registers cursor, 0u32, context, size_at, kind_at, track_at, record)
                    .u32();
                if failed != 0 {
                    if record != 0 {
                        engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x00e0_5c20,
                            crate::havok::serialized_blocks::release_tree(
                                e,
                                crate::word_as(Ptr::<()>::new(record))
                            )
                        );
                        free_block(e, record, 0x20);
                    }
                    return 1;
                }
                assert!(record != 0, "00dcdf70: the allocation of a record failed");
                if e.mem.u32(record + 4) != 0 {
                    let written = e.mem.u32(track_at);
                    e.mem.set_u32(record + 0x18, item_index as u32);
                    e.mem
                        .set_u32(record + 0x1c, written.wrapping_sub(item).wrapping_sub(0x10));
                    let list = track + 0xc;
                    let allocator_object = allocator(e);
                    if e.mem.u32(list + 4) == e.mem.u32(list + 8) & 0x3fff_ffff {
                        typed_call!(
                            FAMILY,
                            0x00c9_0940,
                            crate::havok::world::reserve_more(
                                e,
                                Ptr::new(allocator_object),
                                Ptr::new(list),
                                4u32 as i32
                            )
                        );
                    }
                    let at = e
                        .mem
                        .u32(list)
                        .wrapping_add(e.mem.u32(list + 4).wrapping_mul(4));
                    e.mem.set_u32(at, record);
                    let size = e.mem.u32(list + 4).wrapping_add(1);
                    e.mem.set_u32(list + 4, size);
                } else {
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00e0_5c20,
                        crate::havok::serialized_blocks::release_tree(
                            e,
                            crate::word_as(Ptr::<()>::new(record))
                        )
                    );
                    free_block(e, record, 0x20);
                }
                cursor = cursor.wrapping_add(e.mem.u32(size_at));
                if cursor >= end {
                    break;
                }
            }
        }
        let allocator_object = allocator(e);
        if e.mem.u32(track + 4) == e.mem.u32(track + 8) & 0x3fff_ffff {
            typed_call!(
                FAMILY,
                0x00c9_0940,
                crate::havok::world::reserve_more(
                    e,
                    Ptr::new(allocator_object),
                    Ptr::new(track),
                    4u32 as i32
                )
            );
        }
        let size = e.mem.u32(track + 4).wrapping_add(1);
        e.mem.set_u32(track + 4, size);
        let block = allocate(e, 0x200);
        if block != 0 {
            e.mem.set_u32(block, 0);
        }
        let at = e
            .mem
            .u32(track)
            .wrapping_add((item_index as u32).wrapping_mul(4));
        e.mem.set_u32(at, block);
        let destination = e.mem.u32(
            e.mem
                .u32(track)
                .wrapping_add((item_index as u32).wrapping_mul(4)),
        );
        assert!(
            destination != 0,
            "00dcdf70: the allocation of a block failed"
        );
        for word in 0..0x80 {
            let value = e.mem.u32(item + 4 * word);
            e.mem.set_u32(destination + 4 * word, value);
        }
        item_index += 1;
        if item_index >= e.mem.i32(source + 4) {
            break;
        }
    }
    0
}

fn free_block(e: &mut Engine, block: u32, size: u32) {
    let allocator = allocator(e);
    e.vcall(allocator, 8, &args![block, size]);
}

// Typed from 00dcd950
pub fn hkp_save_contact_points_util_deserialize_1n_track(
    e: &mut Engine,
    source: Ptr,
    context: u32,
    track: Ptr,
) -> u32 {
    let source = source.addr();
    let track = track.addr();
    let count = e.mem.i32(source + 4);
    grow_array(e, track, count, 4);
    e.mem.set_u32(track + 4, count as u32);
    if e.mem.i32(source + 4) > 0 {
        let mut index: u32 = 0;
        loop {
            let block = allocate(e, 0x200);
            if block != 0 {
                e.mem.set_u32(block, 0);
            }
            let destination_list = e.mem.u32(track);
            e.mem
                .set_u32(destination_list.wrapping_add(index.wrapping_mul(4)), block);
            let from = e
                .mem
                .u32(e.mem.u32(source).wrapping_add(index.wrapping_mul(4)));
            let to = e
                .mem
                .u32(e.mem.u32(track).wrapping_add(index.wrapping_mul(4)));
            assert!(to != 0, "00dcd950: the allocation of an item block failed");
            for word in 0..0x80 {
                let value = e.mem.u32(from + 4 * word);
                e.mem.set_u32(to + 4 * word, value);
            }
            index += 1;
            if index as i32 >= e.mem.i32(source + 4) {
                break;
            }
        }
    }
    if e.mem.i32(source + 0x10) > 0 {
        let mut index: u32 = 0;
        loop {
            let child = e.mem.u32(e.mem.u32(source + 0xc).wrapping_add(index * 4));
            let items = e.mem.u32(track);
            let item = e
                .mem
                .u32(items.wrapping_add(e.mem.u32(child + 0x18).wrapping_mul(4)));
            let nested = item
                .wrapping_add(e.mem.u32(child + 0x1c))
                .wrapping_add(0x10);
            if nested != 0 {
                init_empty_array(e, nested);
            }
            let result = typed_call!(FAMILY,0x00dc_d950, crate::havok::contact_storage::hkpsavecontactpointsutil_scene::hkp_save_contact_points_util_deserialize_1n_track(e, Ptr::new(child), context, Ptr::new(nested)));
            if result == 1 {
                return 1;
            }
            index += 1;
            if index as i32 >= e.mem.i32(source + 0x10) {
                break;
            }
        }
    }
    0
}

// Typed from 00dcda40
pub fn serializes_every_entry_of_every_item(
    e: &mut Engine,
    converter: Ptr,
    group: Ptr,
    container: Ptr,
) {
    // The exe's frame (`SUB ESP,0x10`, four pushes) taken with the arguments: the local array
    // at +0x14 (00dcda4d, 00dcdaf3), the return address at +0x20; the byte count goes to the
    // allocator through the `group` argument's own slot, +0x28 (00dcda9c).
    e.with_stack(0x30, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u32(frame + 0x24, converter.addr());
        e.mem.set_u32(frame + 0x28, group.addr());
        e.mem.set_u32(frame + 0x2c, container.addr());
        convert_contact_group_in_frame(e, frame, converter, group, container)
    });
}

// Typed from 00dcdc00
pub fn hkp_save_contact_points_util_save_contact_points(
    e: &mut Engine,
    converter: Ptr,
    bodies: Ptr,
    count: i32,
    container: Ptr,
) {
    let converter = converter.addr();
    let bodies = bodies.addr();
    let container = container.addr();
    let world = e.mem.u32(e.mem.u32(bodies) + 8);
    // The exe's frame (`SUB ESP,0x1c`, four pushes): 0x2c bytes, the entries list at +0x14
    // (00dcdc6a) and the body map at +0x20 (00dcdc16).
    e.with_stack(0x2c, |e, frame| {
        let map = frame.addr() + 0x20;
        e.mem.set_u32(map, 0);
        e.mem.set_u32(map + 4, 0);
        e.mem.set_u32(map + 8, u32::MAX);
        let allocator_object = allocator(e);
        e.call(MAP_RESERVE, &args![map, allocator_object, count]);
        let list = frame.addr() + 0x14;
        if count > 0 {
            let mut body_index: u32 = 0;
            loop {
                let collidable = e.mem.u32(bodies.wrapping_add(body_index.wrapping_mul(4))) + 0x10;
                let allocator_object = allocator(e);
                e.call(MAP_INSERT, &args![map, allocator_object, collidable, 0u32]);
                init_empty_array(e, list);
                let collidable = e.mem.u32(bodies.wrapping_add(body_index.wrapping_mul(4))) + 0x10;
                typed_call!(FAMILY,0x00d0_8260, crate::havok::linear_casting::hkplinkedcollidable_dispatch::hkp_linked_collidable_get_collision_entries_sorted(e, Ptr::new(collidable), Ptr::new(list)));
                let mut pair_index: u32 = 0;
                if e.mem.i32(list + 4) > 0 {
                    loop {
                        let pairs = e.mem.u32(list);
                        let pair = pairs.wrapping_add(pair_index.wrapping_mul(8));
                        let other = e.mem.u32(pair.wrapping_add(4));
                        let found = e.call(MAP_FIND_KEY, &args![map, other]).i32();
                        if found > e.mem.i32(map + 8) {
                            let fresh = allocate(e, 0x140);
                            e.mem.set_u16(fresh + 4, 0x140);
                            let record = engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_e930, crate::havok::allocator_tables::hkpsavecontactpointsutil_construct(e,crate::word_as(fresh)); registers fresh).u32();
                            let context = e.mem.u32(world + 0x78);
                            let entry = e.mem.u32(pair);
                            let failed = engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_d720, crate::havok::contact_storage::hkpsavecontactpointsutil_saved_contacts::hkp_save_contact_points_util_serialize_collision_entry(e,crate::word_as(converter),crate::word_as(entry),crate::word_as(context),crate::word_as(record)); registers converter, entry, context, record)
                                .u32();
                            if failed == 0 {
                                typed_call!(FAMILY,0x00dc_ec70, crate::havok::components::hkpphysicssystemwithcontacts_update_add_reference(e, Ptr::new(container), record));
                            }
                            e.call(REMOVE_REFERENCE, &args![record]);
                        }
                        pair_index += 1;
                        if pair_index as i32 >= e.mem.i32(list + 4) {
                            break;
                        }
                    }
                }
                let allocator_object = allocator(e);
                let capacity = e.mem.u32(list + 8);
                e.mem.set_u32(list + 4, 0);
                if (capacity as i32) >= 0 {
                    let data = e.mem.u32(list);
                    let bytes = (capacity & 0x3fff_ffff).wrapping_mul(8);
                    e.vcall(allocator_object, 0x10, &args![data, bytes]);
                }
                body_index += 1;
                init_empty_array(e, list);
                if body_index as i32 >= count {
                    break;
                }
            }
        }
        let allocator_object = allocator(e);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1a90, crate::havok::operations::hk_map_base_u32_clear_and_deallocate(e,crate::word_as(map),crate::word_as(allocator_object)));
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
    });
}

// Typed from 00dcde10
pub fn hkp_save_contact_points_util_deserialize_entry(
    e: &mut Engine,
    record: Ptr,
    kind: u32,
    track: Ptr,
    context: Ptr,
    entry: Ptr,
) -> u32 {
    let record = record.addr();
    let entry = entry.addr();
    let payload = match e.mem.u8(entry) {
        2 => entry.wrapping_add(0x20),
        4 => entry.wrapping_add(0x30),
        _ => return 1,
    };
    let agent_at = e
        .mem
        .u32(context.addr())
        .wrapping_add(u32::from(e.mem.u8(entry + 1)) * 0x50)
        .wrapping_add(0x16dc);
    let agent_process = e.mem.u32(agent_at);
    let agent = typed_call!(
        FAMILY,
        0x00dc_d4d0,
        crate::havok::allocator_tables::hkp_save_contact_points_util_get_serialized_agent_type(
            e,
            agent_process
        )
    );
    if agent != kind || kind.wrapping_sub(1) > 8 {
        return 1;
    }
    match kind {
        1..=5 => {
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00cb_1260, crate::dispatch::forward::hk_string_mem_cpy(e,crate::word_as(Ptr::<()>::new(entry + 0x18)),crate::word_as(Ptr::<()>::new(record + 0x8c)),crate::word_as(0x68u32)); registers Ptr::<()>::new(entry + 0x18),
                    Ptr::<()>::new(record + 0x8c),
                    0x68u32).ptr::<()>();
            let first = e.mem.u8(record + 0x76);
            e.mem.set_u8(entry + 2, first);
            let second = e.mem.u8(record + 0x77);
            e.mem.set_u8(entry + 3, second);
            if kind != 5 || e.mem.u8(payload + 0xb) & 0x20 != 0 {
                return 0;
            }
            let found = typed_call!(
                FAMILY,
                0x00d3_2ac0,
                crate::havok::fields::get_agent_1n_track(e, entry, payload)
            );
            if found != 0 {
                init_empty_array(e, found);
            }
            typed_call!(FAMILY,0x00dc_d950, crate::havok::contact_storage::hkpsavecontactpointsutil_scene::hkp_save_contact_points_util_deserialize_1n_track(e, track, context.addr(), Ptr::new(found)))
        }
        _ => {
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00cb_1260, crate::dispatch::forward::hk_string_mem_cpy(e,crate::word_as(Ptr::<()>::new(entry + 0x18)),crate::word_as(Ptr::<()>::new(record + 0x8c)),crate::word_as(0x68u32)); registers Ptr::<()>::new(entry + 0x18),
                    Ptr::<()>::new(record + 0x8c),
                    0x68u32).ptr::<()>();
            if payload != 0 {
                init_empty_array(e, payload);
            }
            typed_call!(FAMILY,0x00dc_d950, crate::havok::contact_storage::hkpsavecontactpointsutil_scene::hkp_save_contact_points_util_deserialize_1n_track(e, track, context.addr(), Ptr::new(payload)))
        }
    }
}

// Typed from 00dcdf70
pub fn hkp_save_contact_points_util_serialize_1n_track(
    e: &mut Engine,
    source: Ptr,
    context: Ptr,
    track: Ptr,
) -> u32 {
    let source = source.addr();
    let track = track.addr();
    let count = e.mem.i32(source + 4);
    grow_array(e, track, count, 4);
    if e.mem.i32(source + 4) <= 0 {
        return 0;
    }
    // The exe's frame (`SUB ESP,0x18`, four pushes): 0x28 bytes, the track word at +0x14, the
    // size at +0x18 and the kind at +0x24 (00dce037..00dce049).
    e.with_stack(0x28, |e, frame| {
        let frame = frame.addr();
        serialize_1n_track_in_frame(e, frame, source, context, track)
    })
}
