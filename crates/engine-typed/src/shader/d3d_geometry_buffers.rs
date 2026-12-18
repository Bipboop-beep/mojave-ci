//! `NiDynamicGeometryGroup` (19), `NiGeometryBufferData` (8), and `NiGeometryGroup` (3)
//! (`gamebryo-055`, 30 functions).

use super::d3d_shader_factory::{map_free, map_level_down, map_remove_at};
use crate::nimain::helpers::{
    ni_alloc, ni_free, ni_new, ni_sized_delete, INTERLOCKED_DECREMENT, INTERLOCKED_INCREMENT,
};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const GEOMETRY_BUFFER_DATA_VTABLE: u32 = 0x010f_017c;
const RENDERER_DATA_VTABLE: u32 = 0x010f_0170;
const GEOMETRY_GROUP_VTABLE: u32 = 0x010f_1644;
const DYNAMIC_GROUP_VTABLE: u32 = 0x010f_10c4;
const BUFFER_MAP_BASE_VTABLE: u32 = 0x010f_103c;
const BUFFER_MAP_VTABLE: u32 = 0x010f_107c;
const CHIP_MAP_BASE_VTABLE: u32 = 0x010f_105c;
const CHIP_MAP_VTABLE: u32 = 0x010f_109c;
const RECORD_ARRAY_BASE_VTABLE: u32 = 0x010f_1034;
const RECORD_ARRAY_VTABLE: u32 = 0x010f_10bc;
const CHIP_ARRAY_BASE_VTABLE: u32 = 0x010f_0f7c;
const CHIP_ARRAY_VTABLE: u32 = 0x010f_0f8c;

const DYNAMIC_GROUP_SINGLETON: u32 = 0x0126_fa38;
const STREAM_LIMIT_GLOBAL: u32 = 0x011b_f558;
const SIGNATURE_RECORD: u32 = 0x011f_4a70;
const TRISHAPE_RTTI: u32 = 0x011f_4a88;

const MEMORY_MANAGER_OBJECT: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;

const BUFFER_DATA_SIZE: u32 = 0x54;
const BUFFER_RECORD_SIZE: u32 = 0x18;
const CHIP_SIZE: u32 = 0x20;
const DYNAMIC_GROUP_SIZE: u32 = 0x50;
const GEOMETRY_GROUP_SIZE: u32 = 0x0c;
const MAP_BUCKET_COUNT: u32 = 0x25;
const MAP_BUCKET_BYTES: u32 = MAP_BUCKET_COUNT * 4;

const SLOT_DELETE: u32 = 0x00;
const SLOT_COM_ADD_REF: u32 = 0x04;
const SLOT_MAP_HASH: u32 = 0x04;
const SLOT_COM_RELEASE: u32 = 0x08;
const SLOT_GET_RTTI: u32 = 0x08;
const SLOT_GROUP_RELEASE_CHIP: u32 = 0x1c;

const FIELD_FLAGS: u32 = 0x04;
const FIELD_GROUP: u32 = 0x08;
const FIELD_FVF: u32 = 0x0c;
const FIELD_DECLARATION: u32 = 0x10;
const FIELD_STREAM_COUNT: u32 = 0x20;
const FIELD_STRIDES: u32 = 0x24;
const FIELD_CHIPS: u32 = 0x28;
const FIELD_IB_SIZE: u32 = 0x30;
const FIELD_IB: u32 = 0x34;

pub(super) fn map_first(e: &Engine, map: u32) -> u32 {
    let count = e.mem.u32(map.wrapping_add(4));
    let buckets = e.mem.u32(map.wrapping_add(8));
    for index in 0..count {
        let node = e.mem.u32(buckets.wrapping_add(index.wrapping_mul(4)));
        if node != 0 {
            return node;
        }
    }
    0
}

pub(super) fn map_next(e: &mut Engine, map: u32, node: u32) -> u32 {
    let next = e.mem.u32(node);
    if next != 0 {
        return next;
    }
    let key = e.mem.u32(node.wrapping_add(4));
    let mut index = e
        .vcall(map, SLOT_MAP_HASH, &args![key])
        .u32()
        .wrapping_add(1);
    while index < e.mem.u32(map.wrapping_add(4)) {
        let buckets = e.mem.u32(map.wrapping_add(8));
        let node = e.mem.u32(buckets.wrapping_add(index.wrapping_mul(4)));
        if node != 0 {
            return node;
        }
        index += 1;
    }
    0
}

fn free_buffer_record(e: &mut Engine, record: u32) {
    for offset in [0x10u32, 0xc] {
        let object = e.mem.u32(record.wrapping_add(offset));
        if object != 0 {
            engine_core::native_draw::release(e, object);
        }
    }
    ni_sized_delete(e, record, BUFFER_RECORD_SIZE);
}

fn purge_buffer_map(e: &mut Engine, map: u32) {
    let mut node = map_first(e, map);
    while node != 0 {
        let key = e.mem.u32(node.wrapping_add(4));
        let value = e.mem.u32(node.wrapping_add(8));
        node = map_next(e, map, node);
        map_remove_at(e, map, key);
        if value != 0 {
            free_buffer_record(e, value);
        }
    }
}

pub(super) fn take_from_array(
    e: &mut Engine,
    data: u32,
    size: u32,
    count: u32,
    index: u32,
) -> Option<u32> {
    if index >= u32::from(e.mem.u16(size)) {
        return None;
    }
    let slot = e.mem.u32(data).wrapping_add(index.wrapping_mul(4));
    let record = e.mem.u32(slot);
    e.mem.set_u32(slot, 0);
    if record != 0 {
        let left = e.mem.u16(count).wrapping_add(0xffff);
        e.mem.set_u16(count, left);
    }
    let last = e.mem.u16(size).wrapping_sub(1);
    if index == u32::from(last) {
        e.mem.set_u16(size, last);
    }
    Some(record)
}

pub(super) fn new_buffer_data(e: &mut Engine) -> u32 {
    let block = e
        .call(
            MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER_OBJECT, BUFFER_DATA_SIZE],
        )
        .u32();
    if block == 0 {
        return 0;
    }
    typed_call!(
        super::FAMILY,
        0x00e9_47c0,
        buffer_data_construct(e, Ptr::new(block))
    )
    .addr()
}

fn remove_buffer_data_at(e: &mut Engine, this: Ptr, object: u32, slot: u32) {
    let buffer_data = e.mem.u32(object.wrapping_add(slot));
    if buffer_data == 0 {
        return;
    }
    typed_call!(
        super::FAMILY,
        0x00e9_8750,
        group_remove_object(e, this, Ptr::new(buffer_data))
    );
    let chips = e.mem.u32(buffer_data.wrapping_add(FIELD_CHIPS));
    if chips != 0 {
        let count = e.mem.u32(buffer_data.wrapping_add(FIELD_STREAM_COUNT));
        let bytes = count.wrapping_mul(4);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, chips, 0, bytes)
        );
    }
    e.vcall(buffer_data, SLOT_DELETE, &args![1u32]);
    e.mem.set_u32(object.wrapping_add(slot), 0);
}

pub(super) fn construct_map(e: &mut Engine, map: u32, base_table: u32, table: u32) {
    e.mem.set_u32(map, base_table);
    e.mem.set_u32(map.wrapping_add(4), MAP_BUCKET_COUNT);
    e.mem.set_u32(map.wrapping_add(0xc), 0);
    let buckets = ni_alloc(e, MAP_BUCKET_BYTES);
    e.mem.set_u32(map.wrapping_add(8), buckets);
    let bytes = e.mem.u32(map.wrapping_add(4)).wrapping_mul(4);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, buckets, 0, bytes)
    );
    e.mem.set_u32(map, table);
}

pub(super) fn destruct_map(e: &mut Engine, map: u32, table: u32, base_table: u32) {
    let ptr = Ptr::new(map);
    map_level_down(e, ptr, table);
    map_level_down(e, ptr, base_table);
    let buckets = e.mem.u32(map.wrapping_add(8));
    ni_free(e, buckets);
}

pub(super) fn delete_map(e: &mut Engine, this: Ptr, flags: u32, tables: &[u32]) -> Ptr {
    for &table in tables {
        map_level_down(e, this, table);
    }
    map_free(e, this, flags)
}

// Typed from 00a93c50
pub fn vb_dynamic_set_array_remove_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let base = this.addr();
    take_from_array(
        e,
        base.wrapping_add(4),
        base.wrapping_add(0xa),
        base.wrapping_add(0xc),
        index,
    )
    .unwrap_or(0)
}

// Typed from 00e8ee80
pub fn renderer_data_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), RENDERER_DATA_VTABLE);
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, this]);
    }
    this
}

// Typed from 00e8eee0
pub fn buffer_data_remove_ib(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let ib = e.mem.u32(base.wrapping_add(FIELD_IB));
    if ib != 0 {
        engine_core::native_draw::release(e, ib);
        e.mem.set_u32(base.wrapping_add(FIELD_IB), 0);
    }
    e.mem.set_u32(base.wrapping_add(FIELD_IB_SIZE), 0);
}

// Typed from 00e8ef10
pub fn buffer_data_set_stream_count(e: &mut Engine, this: Ptr, count: u32) {
    let base = this.addr();
    if count == e.mem.u32(base.wrapping_add(FIELD_STREAM_COUNT)) {
        return;
    }
    let bytes = count.wrapping_mul(4);
    let chips = ni_alloc(e, bytes);
    let strides = ni_alloc(e, bytes);
    let old_count = e.mem.u32(base.wrapping_add(FIELD_STREAM_COUNT));
    if count < old_count {
        let old_chips = e.mem.u32(base.wrapping_add(FIELD_CHIPS));
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(e, chips, old_chips, bytes)
        );
        let old_strides = e.mem.u32(base.wrapping_add(FIELD_STRIDES));
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(e, strides, old_strides, bytes)
        );
        if e.mem.u32(base.wrapping_add(FIELD_GROUP)) != 0 {
            let mut stream = count;
            while stream < e.mem.u32(base.wrapping_add(FIELD_STREAM_COUNT)) {
                let group = e.mem.u32(base.wrapping_add(FIELD_GROUP));
                e.vcall(group, SLOT_GROUP_RELEASE_CHIP, &args![this, stream]);
                stream = stream.wrapping_add(1);
            }
        }
    } else {
        let old_chips = e.mem.u32(base.wrapping_add(FIELD_CHIPS));
        let copy_bytes = old_count.wrapping_mul(4);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(e, chips, old_chips, copy_bytes)
        );
        let old_count = e.mem.u32(base.wrapping_add(FIELD_STREAM_COUNT));
        let old_strides = e.mem.u32(base.wrapping_add(FIELD_STRIDES));
        let copy_bytes = old_count.wrapping_mul(4);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(e, strides, old_strides, copy_bytes)
        );
        let old_count = e.mem.u32(base.wrapping_add(FIELD_STREAM_COUNT));
        let tail = count.wrapping_sub(old_count).wrapping_mul(4);
        let chips_tail = chips.wrapping_add(old_count.wrapping_mul(4));
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, chips_tail, 0, tail)
        );
        let old_count = e.mem.u32(base.wrapping_add(FIELD_STREAM_COUNT));
        let tail = count.wrapping_sub(old_count).wrapping_mul(4);
        let strides_tail = strides.wrapping_add(old_count.wrapping_mul(4));
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, strides_tail, 0, tail)
        );
    }
    let old_chips = e.mem.u32(base.wrapping_add(FIELD_CHIPS));
    e.call(
        MEMORY_MANAGER_FREE,
        &args![MEMORY_MANAGER_OBJECT, old_chips],
    );
    let old_strides = e.mem.u32(base.wrapping_add(FIELD_STRIDES));
    ni_free(e, old_strides);
    e.mem.set_u32(base.wrapping_add(FIELD_CHIPS), chips);
    e.mem.set_u32(base.wrapping_add(FIELD_STRIDES), strides);
    e.mem.set_u32(base.wrapping_add(FIELD_STREAM_COUNT), count);
}

// Typed from 00e8f010
pub fn buffer_data_set_fvf(e: &mut Engine, this: Ptr, fvf: u32) {
    let base = this.addr();
    e.mem.set_u32(base.wrapping_add(FIELD_FVF), fvf);
    let declaration = e.mem.u32(base.wrapping_add(FIELD_DECLARATION));
    if declaration != 0 {
        engine_core::native_draw::release(e, declaration);
        e.mem.set_u32(base.wrapping_add(FIELD_DECLARATION), 0);
    }
}

// Typed from 00e8f040
pub fn buffer_data_set_declaration(e: &mut Engine, this: Ptr, declaration: u32) {
    let base = this.addr();
    let old = e.mem.u32(base.wrapping_add(FIELD_DECLARATION));
    if declaration != old {
        if old != 0 {
            engine_core::native_draw::release(e, old);
        }
        e.mem
            .set_u32(base.wrapping_add(FIELD_DECLARATION), declaration);
        if declaration != 0 {
            engine_core::native_draw::add_ref(e, declaration);
        }
    }
    e.mem.set_u32(base.wrapping_add(FIELD_FVF), 0);
}

// Typed from 00e8f080
pub fn buffer_data_contains_vertex_data(e: &mut Engine, this: Ptr, kind: u32) -> bool {
    let base = this.addr();
    let flags = e.mem.u32(base.wrapping_add(FIELD_FLAGS));
    match kind.wrapping_sub(3) {
        0 => (flags >> 0x17) & 1 != 0,
        1 => (flags >> 0x16) & 1 != 0,
        2..=9 => kind.wrapping_sub(5) < u32::from(e.mem.u8(base.wrapping_add(7))),
        10 | 11 => (flags >> 0x15) & 1 != 0,
        _ => false,
    }
}

// Typed from 00e8f0f0
pub fn buffer_data_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, GEOMETRY_BUFFER_DATA_VTABLE);
    if e.mem.u32(base.wrapping_add(FIELD_GROUP)) != 0 {
        let mut stream = 0u32;
        while stream < e.mem.u32(base.wrapping_add(FIELD_STREAM_COUNT)) {
            let group = e.mem.u32(base.wrapping_add(FIELD_GROUP));
            e.vcall(group, SLOT_GROUP_RELEASE_CHIP, &args![this, stream]);
            stream = stream.wrapping_add(1);
        }
    }
    let ib = e.mem.u32(base.wrapping_add(FIELD_IB));
    if ib != 0 {
        engine_core::native_draw::release(e, ib);
        e.mem.set_u32(base.wrapping_add(FIELD_IB), 0);
    }
    let chips = e.mem.u32(base.wrapping_add(FIELD_CHIPS));
    e.mem.set_u32(base.wrapping_add(FIELD_IB_SIZE), 0);
    ni_free(e, chips);
    let strides = e.mem.u32(base.wrapping_add(FIELD_STRIDES));
    ni_free(e, strides);
    let declaration = e.mem.u32(base.wrapping_add(FIELD_DECLARATION));
    if declaration != 0 {
        engine_core::native_draw::release(e, declaration);
    }
    e.mem.set_u32(base, RENDERER_DATA_VTABLE);
}

// Typed from 00e8f170
pub fn buffer_data_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00e8_f0f0, buffer_data_destruct(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, this]);
    }
    this
}

// Typed from 00e947c0
pub fn buffer_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, GEOMETRY_BUFFER_DATA_VTABLE);
    for offset in [4u32, 8, 0xc, 0x10] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    e.mem.set_u8(base.wrapping_add(0x14), 0);
    for offset in (0x18u32..=0x38).step_by(4) {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    e.mem.set_u32(base.wrapping_add(0x3c), 4);
    for offset in (0x40u32..=0x50).step_by(4) {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    this
}

// Typed from 00e94f30
pub fn dynamic_group_purge(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    purge_buffer_map(e, base.wrapping_add(0xc));
    let chips = base.wrapping_add(0x1c);
    let mut node = map_first(e, chips);
    while node != 0 {
        let value = e.mem.u32(node.wrapping_add(8));
        node = map_next(e, chips, node);
        e.mem.set_u32(value.wrapping_add(8), 0);
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(base.wrapping_add(0x34))) {
        let taken = take_from_array(
            e,
            base.wrapping_add(0x30),
            base.wrapping_add(0x36),
            base.wrapping_add(0x38),
            index,
        );
        if let Some(record) = taken {
            if record != 0 {
                free_buffer_record(e, record);
            }
        }
        let chip_array = e.mem.u32(base.wrapping_add(0x40));
        let chip = e.mem.u32(chip_array.wrapping_add(index.wrapping_mul(4)));
        e.mem.set_u32(chip.wrapping_add(8), 0);
        index += 1;
    }
}

// Typed from 00e950f0
pub fn dynamic_group_remove_object(e: &mut Engine, this: Ptr, data: u32) {
    remove_buffer_data_at(e, this, data, 0x34);
}

// Typed from 00e95140
pub fn dynamic_group_remove_object_ov2(e: &mut Engine, this: Ptr, object: u32) {
    remove_buffer_data_at(e, this, object, 0x28);
}

// Typed from 00e95190
pub fn dynamic_group_remove_object_ov3(e: &mut Engine, this: Ptr, object: u32) {
    remove_buffer_data_at(e, this, object, 0x1c);
}

// Typed from 00e951e0
pub fn dynamic_group_release_chip(e: &mut Engine, _this: Ptr, buffer_data: u32, index: u32) {
    if index >= e.mem.u32(buffer_data.wrapping_add(FIELD_STREAM_COUNT)) {
        return;
    }
    let chips = e.mem.u32(buffer_data.wrapping_add(FIELD_CHIPS));
    let chip = e.mem.u32(chips.wrapping_add(index.wrapping_mul(4)));
    if chip == 0 {
        return;
    }
    let held = e.mem.u32(chip.wrapping_add(8));
    if held != 0 {
        let owner = e.mem.u32(chip.wrapping_add(4));
        typed_call!(
            crate::scene::FAMILY,
            0x00a8_9af0,
            crate::scene::helpers::nothing(e, Ptr::new(owner), held)
        );
        e.mem.set_u32(chip.wrapping_add(8), 0);
    }
    if index < e.mem.u32(buffer_data.wrapping_add(FIELD_STREAM_COUNT)) {
        let chips = e.mem.u32(buffer_data.wrapping_add(FIELD_CHIPS));
        e.mem.set_u32(chips.wrapping_add(index.wrapping_mul(4)), 0);
    }
}

// Typed from 00e95230
pub fn create_buffer_record(
    e: &mut Engine,
    size: u32,
    device: u32,
    third: u32,
    fourth: u32,
) -> u32 {
    let record = ni_new(e, BUFFER_RECORD_SIZE);
    if record == 0 {
        return 0;
    }
    for offset in [0u32, 4, 8, 0xc, 0x10] {
        e.mem.set_u32(record.wrapping_add(offset), 0);
    }
    let rounded = if size & 0xf != 0 {
        (size & 0xffff_fff0).wrapping_add(0x20)
    } else {
        size
    };
    e.mem.set_u32(record.wrapping_add(8), rounded);
    let old = e.mem.u32(record.wrapping_add(0xc));
    if old != 0 {
        e.vcall(old, SLOT_COM_RELEASE, &args![]);
    }
    if device != 0 {
        e.mem.set_u32(record.wrapping_add(0xc), device);
        e.vcall(device, SLOT_COM_ADD_REF, &args![]);
    } else {
        e.mem.set_u32(record.wrapping_add(0xc), 0);
    }
    e.mem.set_u32(record.wrapping_add(4), third);
    e.mem.set_u32(record, fourth);
    record
}

// Typed from 00e952c0
pub fn buffer_map_base_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(e, this, flags, &[BUFFER_MAP_BASE_VTABLE])
}

// Typed from 00e95300
pub fn buffer_map_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(e, this, flags, &[BUFFER_MAP_VTABLE, BUFFER_MAP_BASE_VTABLE])
}

// Typed from 00e95340
pub fn chip_map_base_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(e, this, flags, &[CHIP_MAP_BASE_VTABLE])
}

// Typed from 00e95380
pub fn chip_map_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(e, this, flags, &[CHIP_MAP_VTABLE, CHIP_MAP_BASE_VTABLE])
}

pub(super) fn group_add_geometry_or_partition(
    e: &mut Engine,
    this: Ptr,
    data: u32,
    partition: u32,
) -> bool {
    let buffer_data;
    if partition != 0 {
        if e.mem.u32(partition.wrapping_add(0x28)) != 0 {
            return false;
        }
        buffer_data = new_buffer_data(e);
        let kind = if e.mem.u16(partition.wrapping_add(0x22)) != 0 {
            5
        } else {
            4
        };
        e.mem.set_u32(buffer_data.wrapping_add(0x3c), kind);
        e.mem.set_u32(partition.wrapping_add(0x28), buffer_data);
    } else {
        if e.mem.u32(data.wrapping_add(0x34)) != 0 {
            return false;
        }
        buffer_data = new_buffer_data(e);
        let mut rtti = e.vcall(data, SLOT_GET_RTTI, &args![]).u32();
        let mut found = false;
        while rtti != 0 {
            if rtti == TRISHAPE_RTTI {
                found = true;
                break;
            }
            rtti = e.mem.u32(rtti.wrapping_add(4));
        }
        if found {
            e.mem.set_u32(buffer_data.wrapping_add(0x3c), 4);
        } else if typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(e, SIGNATURE_RECORD, Ptr::new(data))
        ) {
            e.mem.set_u32(buffer_data.wrapping_add(0x3c), 5);
        }
        e.mem.set_u32(data.wrapping_add(0x34), buffer_data);
    }
    let has_28 = e.mem.u32(data.wrapping_add(0x28)) != 0;
    let has_24 = e.mem.u32(data.wrapping_add(0x24)) != 0;
    let flags = e.mem.u16(data.wrapping_add(0xc));
    let marked = has_24 && flags & 0xf000 != 0;
    let mut streams = u32::from(flags) & 1;
    let limit = e.mem.u32(STREAM_LIMIT_GLOBAL);
    if streams > limit {
        streams = limit;
    }
    let mut bits = if has_28 { 0x40_0000 } else { 0 };
    if has_24 {
        bits |= 0x80_0000;
    }
    if marked {
        bits |= 0x20_0000;
    }
    e.mem.set_u32(
        buffer_data.wrapping_add(FIELD_FLAGS),
        (streams << 24) | bits,
    );
    typed_call!(
        super::FAMILY,
        0x00e9_8730,
        group_add_object(e, this, Ptr::new(buffer_data))
    );
    true
}

// Typed from 00e953c0
pub fn dynamic_group_add_object(
    e: &mut Engine,
    this: Ptr,
    data: u32,
    _unused_2: u32,
    partition: u32,
) {
    if group_add_geometry_or_partition(e, this, data, partition) {
        typed_call!(
            crate::particles::FAMILY,
            0x00a6_7090,
            crate::particles::data::mark_as_changed(e, Ptr::new(data), 0xffff)
        );
    }
}

// Typed from 00e95500
pub fn dynamic_group_add_object_ov2(e: &mut Engine, this: Ptr, object: u32) {
    if e.mem.u32(object.wrapping_add(0x1c)) != 0 {
        return;
    }
    let data = new_buffer_data(e);
    e.mem.set_u32(data.wrapping_add(0x3c), 4);
    e.mem.set_u32(object.wrapping_add(0x1c), data);
    e.mem.set_u32(data.wrapping_add(FIELD_FLAGS), 0x0140_0000);
    typed_call!(
        super::FAMILY,
        0x00e9_8730,
        group_add_object(e, this, Ptr::new(data))
    );
    e.mem.set_u16(object.wrapping_add(0x18), 0xffff);
}

// Typed from 00e95780
pub fn record_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let array = this.addr();
    let elements = e.mem.u32(array.wrapping_add(4));
    e.mem.set_u32(array, RECORD_ARRAY_BASE_VTABLE);
    ni_free(e, elements);
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, array]);
    }
    this
}

// Typed from 00e957b0
pub fn dynamic_group_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    let _: Ptr = typed_call!(
        super::FAMILY,
        0x00e9_86f0,
        super::d3d_vb_blocks::geometry_group_base_construct(e, Ptr::new(base))
    );
    e.mem.set_u32(base, DYNAMIC_GROUP_VTABLE);
    construct_map(
        e,
        base.wrapping_add(0xc),
        BUFFER_MAP_BASE_VTABLE,
        BUFFER_MAP_VTABLE,
    );
    construct_map(
        e,
        base.wrapping_add(0x1c),
        CHIP_MAP_BASE_VTABLE,
        CHIP_MAP_VTABLE,
    );
    e.mem.set_u32(base.wrapping_add(0x30), 0);
    e.mem.set_u32(base.wrapping_add(0x2c), RECORD_ARRAY_VTABLE);
    e.mem.set_u16(base.wrapping_add(0x34), 0);
    e.mem.set_u16(base.wrapping_add(0x38), 0);
    e.mem.set_u16(base.wrapping_add(0x3a), 1);
    e.mem.set_u16(base.wrapping_add(0x36), 0);
    e.mem.set_u16(base.wrapping_add(0x46), 0);
    e.mem.set_u32(base.wrapping_add(0x40), 0);
    e.mem.set_u16(base.wrapping_add(0x44), 0);
    e.mem.set_u16(base.wrapping_add(0x4a), 1);
    e.mem.set_u16(base.wrapping_add(0x48), 0);
    e.mem.set_u32(base.wrapping_add(0x3c), CHIP_ARRAY_VTABLE);
    e.mem.set_u32(base.wrapping_add(0x4c), 0);
    this
}

// Typed from 00e95880
pub fn dynamic_group_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, DYNAMIC_GROUP_VTABLE);
    purge_buffer_map(e, base.wrapping_add(0xc));
    let chips = base.wrapping_add(0x1c);
    let mut node = map_first(e, chips);
    while node != 0 {
        let key = e.mem.u32(node.wrapping_add(4));
        let chip = e.mem.u32(node.wrapping_add(8));
        node = map_next(e, chips, node);
        map_remove_at(e, chips, key);
        e.mem.set_u32(chip.wrapping_add(8), 0);
        ni_sized_delete(e, chip, CHIP_SIZE);
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(base.wrapping_add(0x34))) {
        let taken = take_from_array(
            e,
            base.wrapping_add(0x30),
            base.wrapping_add(0x36),
            base.wrapping_add(0x38),
            index,
        );
        if let Some(record) = taken {
            if record != 0 {
                free_buffer_record(e, record);
            }
        }
        let chip = take_from_array(
            e,
            base.wrapping_add(0x40),
            base.wrapping_add(0x46),
            base.wrapping_add(0x48),
            index,
        )
        .unwrap_or(0);
        e.mem.set_u32(chip.wrapping_add(8), 0);
        ni_sized_delete(e, chip, CHIP_SIZE);
        index += 1;
    }
    if base == e.mem.u32(DYNAMIC_GROUP_SINGLETON) {
        e.mem.set_u32(DYNAMIC_GROUP_SINGLETON, 0);
    }
    let chip_data = e.mem.u32(base.wrapping_add(0x40));
    e.mem
        .set_u32(base.wrapping_add(0x3c), CHIP_ARRAY_BASE_VTABLE);
    ni_free(e, chip_data);
    let record_data = e.mem.u32(base.wrapping_add(0x30));
    e.mem
        .set_u32(base.wrapping_add(0x2c), RECORD_ARRAY_BASE_VTABLE);
    ni_free(e, record_data);
    destruct_map(
        e,
        base.wrapping_add(0x1c),
        CHIP_MAP_VTABLE,
        CHIP_MAP_BASE_VTABLE,
    );
    destruct_map(
        e,
        base.wrapping_add(0xc),
        BUFFER_MAP_VTABLE,
        BUFFER_MAP_BASE_VTABLE,
    );
    typed_call!(
        super::FAMILY,
        0x00e9_8710,
        super::d3d_vb_blocks::geometry_group_base_destruct(e, Ptr::new(base))
    );
}

// Typed from 00e95b10
pub fn dynamic_group_create(e: &mut Engine) -> u32 {
    let group = e.mem.u32(DYNAMIC_GROUP_SINGLETON);
    if group != 0 {
        return group;
    }
    let block = ni_new(e, DYNAMIC_GROUP_SIZE);
    if block == 0 {
        e.mem.set_u32(DYNAMIC_GROUP_SINGLETON, 0);
        return 0;
    }
    let group = typed_call!(
        super::FAMILY,
        0x00e9_57b0,
        dynamic_group_construct(e, Ptr::new(block))
    )
    .addr();
    e.mem.set_u32(DYNAMIC_GROUP_SINGLETON, group);
    group
}

// Typed from 00e95b40
pub fn dynamic_group_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00e9_5880, dynamic_group_destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), DYNAMIC_GROUP_SIZE);
    }
    this
}

// Typed from 00e98730
pub fn group_add_object(e: &mut Engine, this: Ptr, data: Ptr) {
    e.call(INTERLOCKED_INCREMENT, &args![this.addr().wrapping_add(4)]);
    e.mem
        .set_u32(data.addr().wrapping_add(FIELD_GROUP), this.addr());
}

// Typed from 00e98750
pub fn group_remove_object(e: &mut Engine, this: Ptr, data: Ptr) {
    e.call(INTERLOCKED_DECREMENT, &args![this.addr().wrapping_add(4)]);
    let streams = e.mem.u32(data.addr().wrapping_add(FIELD_STREAM_COUNT));
    e.mem.set_u32(data.addr().wrapping_add(FIELD_GROUP), 0);
    let mut stream = 0u32;
    while stream < streams {
        e.vcall(this.addr(), SLOT_GROUP_RELEASE_CHIP, &args![data, stream]);
        stream += 1;
    }
    typed_call!(super::FAMILY, 0x00e8_eee0, buffer_data_remove_ib(e, data));
}

// Typed from 00e98790
pub fn group_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let held = e.mem.u32(this.addr().wrapping_add(8));
    e.mem.set_u32(this.addr(), GEOMETRY_GROUP_VTABLE);
    if held != 0 {
        e.vcall(held, SLOT_COM_RELEASE, &args![]);
    }
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), GEOMETRY_GROUP_SIZE);
    }
    this
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_3c50, vb_dynamic_set_array_remove_at(Ptr, u32) -> u32),
        entry!(0x00e8_ee80, renderer_data_delete(Ptr, u32) -> Ptr),
        entry!(0x00e8_eee0, buffer_data_remove_ib(Ptr)),
        entry!(0x00e8_ef10, buffer_data_set_stream_count(Ptr, u32)),
        entry!(0x00e8_f010, buffer_data_set_fvf(Ptr, u32)),
        entry!(0x00e8_f040, buffer_data_set_declaration(Ptr, u32)),
        entry!(0x00e8_f080, buffer_data_contains_vertex_data(Ptr, u32) -> bool),
        entry!(0x00e8_f0f0, buffer_data_destruct(Ptr)),
        entry!(0x00e8_f170, buffer_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00e9_47c0, buffer_data_construct(Ptr) -> Ptr),
        entry!(0x00e9_4f30, dynamic_group_purge(Ptr)),
        entry!(0x00e9_50f0, dynamic_group_remove_object(Ptr, u32)),
        entry!(0x00e9_5140, dynamic_group_remove_object_ov2(Ptr, u32)),
        entry!(0x00e9_5190, dynamic_group_remove_object_ov3(Ptr, u32)),
        entry!(0x00e9_51e0, dynamic_group_release_chip(Ptr, u32, u32)),
        entry!(0x00e9_5230, create_buffer_record(u32, u32, u32, u32) -> u32),
        entry!(0x00e9_52c0, buffer_map_base_delete(Ptr, u32) -> Ptr),
        entry!(0x00e9_5300, buffer_map_delete(Ptr, u32) -> Ptr),
        entry!(0x00e9_5340, chip_map_base_delete(Ptr, u32) -> Ptr),
        entry!(0x00e9_5380, chip_map_delete(Ptr, u32) -> Ptr),
        entry!(0x00e9_53c0, dynamic_group_add_object(Ptr, u32, u32, u32)),
        entry!(0x00e9_5500, dynamic_group_add_object_ov2(Ptr, u32)),
        entry!(0x00e9_5780, record_array_delete(Ptr, u32) -> Ptr),
        entry!(0x00e9_57b0, dynamic_group_construct(Ptr) -> Ptr),
        entry!(0x00e9_5880, dynamic_group_destruct(Ptr)),
        entry!(0x00e9_5b10, dynamic_group_create() -> u32),
        entry!(0x00e9_5b40, dynamic_group_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00e9_8730, group_add_object(Ptr, Ptr)),
        entry!(0x00e9_8750, group_remove_object(Ptr, Ptr)),
        entry!(0x00e9_8790, group_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
