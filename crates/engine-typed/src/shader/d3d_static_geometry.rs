//! `NiStaticGeometryGroup` (15), `NiUnsharedGeometryGroup` (4), and `NiVBSet` (3)
//! (`gamebryo-058`, 22 functions).

use super::d3d_geometry_buffers::{
    construct_map, destruct_map, group_add_geometry_or_partition, group_add_object,
    group_remove_object, map_first, map_next, new_buffer_data, vb_dynamic_set_array_remove_at,
};
use super::d3d_shader_declaration::packer_array_delete_with;
use super::d3d_shader_factory::map_remove_at;
use crate::nimain::helpers::{ni_new, ni_sized_delete};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const STATIC_GROUP_VTABLE: u32 = 0x010f_0fd4;
const SET_MAP_VTABLE: u32 = 0x010f_0fb4;
const SET_MAP_BASE_VTABLE: u32 = 0x010f_0f94;
const BLOCK_ARRAY_VTABLE: u32 = 0x010f_0f84;
const SET_BLOCK_ARRAY_VTABLE: u32 = 0x010f_1000;
const UNSHARED_GROUP_VTABLE: u32 = 0x010f_1008;

const STATIC_GROUP_SIZE: u32 = 0x1c;
const UNSHARED_GROUP_SIZE: u32 = 0x0c;
const VB_SET_SIZE: u32 = 0x34;
const VB_CHIP_SIZE: u32 = 0x20;
const DEFAULT_STATIC_SET_BLOCK_SIZE: u32 = 0x1_0000;

const FIELD_SETS_MAP: u32 = 0x0c;
const FIELD_SET_BLOCKS: u32 = 0x1c;
const FIELD_SET_BLOCKS_DATA: u32 = 0x20;
const FIELD_SET_BLOCK_LIST: u32 = 0x2c;
const FIELD_BLOCK_VB: u32 = 0x08;
const FIELD_BLOCK_SIZE: u32 = 0x0c;
const FIELD_BLOCK_FREE_BYTES: u32 = 0x24;
const FIELD_BLOCK_TOTAL_FREE_BYTES: u32 = 0x28;
const FIELD_BLOCK_NEXT: u32 = 0x3c;
const FIELD_BLOCK_PREVIOUS: u32 = 0x40;

const DEFAULT_BLOCK_SIZE: u32 = 0x011c_0ce0;
const DEFAULT_FREE_SPACE_THRESHOLD: u32 = 0x011c_0ce4;
const BLOCK_DUMP_GLOBAL: u32 = 0x0126_fa30;
const UNSHARED_GROUP_INSTANCE: u32 = 0x0126_fa34;
const POOL_FLAG_GLOBAL: u32 = 0x0126_f0d0;

const SLOT_DELETE: u32 = 0x00;
const SLOT_COM_ADD_REF: u32 = 0x04;
const SLOT_COM_RELEASE: u32 = 0x08;

const D3DUSAGE_WRITEONLY: u32 = 0x08;
const D3DUSAGE_WRITEONLY_SOFTWARE: u32 = 0x18;
const KEY_STRIDE_TAG: u32 = 0x8000_0000;
const KEY_SOFTWARE_VP_TAG: u32 = 0x4000_0000;
const SET_FLAG_SOFTWARE_VP: u32 = 0x8000_0000;
const DEFAULT_GROUP_BUFFER_FLAGS: u32 = 0x0140_0000;
const DEFAULT_PRIMITIVE_TYPE: u32 = 4;

fn static_remove_buffer_data(e: &mut Engine, this: Ptr, owner: Ptr, slot: u32) {
    let addr = owner.addr().wrapping_add(slot);
    let data = e.mem.u32(addr);
    if data != 0 {
        typed_call!(
            super::FAMILY,
            0x00e9_8750,
            group_remove_object(e, this, Ptr::new(data))
        );
        e.vcall(data, SLOT_DELETE, &args![1u32]);
        e.mem.set_u32(addr, 0);
    }
}

fn stream_stride(e: &Engine, data: u32, stream: u32) -> u32 {
    if stream < e.mem.u32(data.wrapping_add(0x20)) {
        let strides = e.mem.u32(data.wrapping_add(0x24));
        e.mem.u32(strides.wrapping_add(stream.wrapping_mul(4)))
    } else {
        0
    }
}

// Typed from 00e94150
pub fn vb_set_remove_block_from_list(e: &mut Engine, this: Ptr, block: u32) {
    let set = this.addr();
    let mut current = e.mem.u32(set.wrapping_add(FIELD_SET_BLOCK_LIST));
    if current == 0 {
        return;
    }
    while current != block {
        current = e.mem.u32(current.wrapping_add(FIELD_BLOCK_NEXT));
        if current == 0 {
            return;
        }
    }
    let next = e.mem.u32(current.wrapping_add(FIELD_BLOCK_NEXT));
    if next != 0 {
        let previous = e.mem.u32(current.wrapping_add(FIELD_BLOCK_PREVIOUS));
        e.mem
            .set_u32(next.wrapping_add(FIELD_BLOCK_PREVIOUS), previous);
    }
    let previous = e.mem.u32(current.wrapping_add(FIELD_BLOCK_PREVIOUS));
    if previous != 0 {
        let next = e.mem.u32(current.wrapping_add(FIELD_BLOCK_NEXT));
        e.mem.set_u32(previous.wrapping_add(FIELD_BLOCK_NEXT), next);
    }
    if current == e.mem.u32(set.wrapping_add(FIELD_SET_BLOCK_LIST)) {
        let next = e.mem.u32(current.wrapping_add(FIELD_BLOCK_NEXT));
        e.mem.set_u32(set.wrapping_add(FIELD_SET_BLOCK_LIST), next);
    }
}

// Typed from 00e94330
pub fn vb_set_destroy_block(e: &mut Engine, _this: Ptr, block: u32) {
    if block == 0 {
        return;
    }
    let vertex_buffer = e.mem.u32(block.wrapping_add(FIELD_BLOCK_VB));
    if vertex_buffer != 0 {
        engine_core::native_draw::release(e, vertex_buffer);
        e.mem.set_u32(block.wrapping_add(FIELD_BLOCK_VB), 0);
    }
    typed_call!(
        super::FAMILY,
        0x00e9_42d0,
        super::d3d_vb_blocks::vb_block_clear(e, Ptr::new(block))
    );
    let next = e.mem.u32(block.wrapping_add(FIELD_BLOCK_NEXT));
    let previous = e.mem.u32(block.wrapping_add(FIELD_BLOCK_PREVIOUS));
    if next != 0 {
        e.mem
            .set_u32(next.wrapping_add(FIELD_BLOCK_PREVIOUS), previous);
    }
    if previous != 0 {
        e.mem.set_u32(previous.wrapping_add(FIELD_BLOCK_NEXT), next);
    }
    let dump = e.global::<u32>(BLOCK_DUMP_GLOBAL);
    if dump != 0 {
        e.mem
            .set_u32(dump.wrapping_add(FIELD_BLOCK_PREVIOUS), block);
    }
    let dump = e.global::<u32>(BLOCK_DUMP_GLOBAL);
    e.mem.set_u32(block.wrapping_add(FIELD_BLOCK_NEXT), dump);
    e.mem.set_u32(block.wrapping_add(FIELD_BLOCK_PREVIOUS), 0);
    e.set_global(BLOCK_DUMP_GLOBAL, block);
}

// Typed from 00e94490
pub fn vb_set_free_chip(e: &mut Engine, this: Ptr, index: u32, chip_index: u32) {
    let set = this.addr();
    let blocks = e.mem.u32(set.wrapping_add(FIELD_SET_BLOCKS_DATA));
    let block = e.mem.u32(blocks.wrapping_add(index.wrapping_mul(4)));
    if block == 0 {
        return;
    }
    let free_before = e.mem.u32(block.wrapping_add(FIELD_BLOCK_FREE_BYTES));
    let _: u32 = typed_call!(
        super::FAMILY,
        0x00e9_8500,
        super::d3d_vb_blocks::vb_block_free_chunk(e, Ptr::new(block), chip_index)
    );
    if free_before == e.mem.u32(block.wrapping_add(FIELD_BLOCK_FREE_BYTES)) {
        return;
    }
    typed_call!(
        super::FAMILY,
        0x00e9_4150,
        vb_set_remove_block_from_list(e, this, block)
    );
    if e.mem.u32(block.wrapping_add(FIELD_BLOCK_TOTAL_FREE_BYTES))
        == e.mem.u32(block.wrapping_add(FIELD_BLOCK_SIZE))
    {
        typed_call!(
            super::FAMILY,
            0x00a9_3c50,
            vb_dynamic_set_array_remove_at(e, Ptr::new(set.wrapping_add(FIELD_SET_BLOCKS)), index)
        );
        typed_call!(
            super::FAMILY,
            0x00e9_4330,
            vb_set_destroy_block(e, this, block)
        );
        return;
    }
    typed_call!(
        super::FAMILY,
        0x00e9_4220,
        super::d3d_vb_blocks::vb_set_insert_block_sorted(e, Ptr::new(set), block)
    );
}

// Typed from 00e94650
pub fn vb_set_allocate_chip(e: &mut Engine, this: Ptr, size: u32, new_block: u8) -> u32 {
    let set = this.addr();
    let mut block = 0u32;
    if new_block == 0 {
        block = typed_call!(
            super::FAMILY,
            0x00e9_41d0,
            super::d3d_vb_blocks::vb_set_take_fitting_block(e, Ptr::new(set), size)
        );
    }
    if block == 0 {
        block = typed_call!(
            super::FAMILY,
            0x00e9_4580,
            super::d3d_vb_blocks::vb_set_create_block(e, Ptr::new(set), size)
        );
        if block == 0 {
            return 0;
        }
    }
    let chip = typed_call!(
        super::FAMILY,
        0x00e9_8660,
        super::d3d_vb_blocks::vb_block_alloc_chunk(e, Ptr::new(block), size)
    );
    if e.mem.u32(block.wrapping_add(FIELD_BLOCK_FREE_BYTES)) > e.mem.u32(set.wrapping_add(0x30)) {
        typed_call!(
            super::FAMILY,
            0x00e9_4220,
            super::d3d_vb_blocks::vb_set_insert_block_sorted(e, Ptr::new(set), block)
        );
    }
    chip
}

// Typed from 00e946b0
pub fn static_group_purge(e: &mut Engine, this: Ptr) {
    let map = this.addr().wrapping_add(FIELD_SETS_MAP);
    let mut item = map_first(e, map);
    while item != 0 {
        let key = e.mem.u32(item.wrapping_add(4));
        let set = e.mem.u32(item.wrapping_add(8));
        item = map_next(e, map, item);
        map_remove_at(e, map, key);
        if set != 0 {
            typed_call!(
                super::FAMILY,
                0x00e9_43c0,
                super::d3d_vb_blocks::vb_set_destruct(e, Ptr::new(set))
            );
            ni_sized_delete(e, set, VB_SET_SIZE);
        }
    }
}

// Typed from 00e94740
pub fn static_group_remove_object(e: &mut Engine, this: Ptr, geometry: Ptr) {
    static_remove_buffer_data(e, this, geometry, 0x34);
}

// Typed from 00e94770
pub fn static_group_release_chip(e: &mut Engine, _this: Ptr, data: Ptr, stream: u32) {
    let data = data.addr();
    if stream >= e.mem.u32(data.wrapping_add(0x20)) {
        return;
    }
    let chips = e.mem.u32(data.wrapping_add(0x28));
    let chip = e.mem.u32(chips.wrapping_add(stream.wrapping_mul(4)));
    if chip == 0 {
        return;
    }
    if e.mem.u32(chip.wrapping_add(8)) != 0 {
        let block = e.mem.u32(chip.wrapping_add(4));
        let chip_index = e.mem.u32(chip);
        let block_index = e.mem.u32(block.wrapping_add(4));
        let set = e.mem.u32(block);
        typed_call!(
            super::FAMILY,
            0x00e9_4490,
            vb_set_free_chip(e, Ptr::new(set), block_index, chip_index)
        );
    }
    if stream < e.mem.u32(data.wrapping_add(0x20)) {
        let chips = e.mem.u32(data.wrapping_add(0x28));
        e.mem.set_u32(chips.wrapping_add(stream.wrapping_mul(4)), 0);
    }
}

// Typed from 00e94890
pub fn static_group_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let group = this.addr();
    e.mem.set_u32(group, STATIC_GROUP_VTABLE);
    typed_call!(super::FAMILY, 0x00e9_46b0, static_group_purge(e, this));
    destruct_map(
        e,
        group.wrapping_add(FIELD_SETS_MAP),
        SET_MAP_VTABLE,
        SET_MAP_BASE_VTABLE,
    );
    typed_call!(
        super::FAMILY,
        0x00e9_8710,
        super::d3d_vb_blocks::geometry_group_base_destruct(e, Ptr::new(group))
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, group, STATIC_GROUP_SIZE);
    }
    this
}

// Typed from 00e948f0
pub fn static_group_add_object_ext(
    e: &mut Engine,
    this: Ptr,
    geometry: Ptr,
    _unused_1: u32,
    part: Ptr,
) {
    let _ = group_add_geometry_or_partition(e, this, geometry.addr(), part.addr());
}

// Typed from 00e94a30
pub fn static_group_add_object(e: &mut Engine, this: Ptr, object: Ptr) {
    if e.mem.u32(object.addr().wrapping_add(0x1c)) != 0 {
        return;
    }
    let data = new_buffer_data(e);
    e.mem
        .set_u32(data.wrapping_add(0x3c), DEFAULT_PRIMITIVE_TYPE);
    e.mem
        .set_u32(data.wrapping_add(4), DEFAULT_GROUP_BUFFER_FLAGS);
    typed_call!(
        super::FAMILY,
        0x00e9_8730,
        group_add_object(e, this, Ptr::new(data))
    );
}

// Typed from 00e94a80
pub fn block_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    packer_array_delete_with(e, this, flags, BLOCK_ARRAY_VTABLE)
}

// Typed from 00e94ab0
pub fn static_group_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let group = this.addr();
    let _: Ptr = typed_call!(
        super::FAMILY,
        0x00e9_86f0,
        super::d3d_vb_blocks::geometry_group_base_construct(e, Ptr::new(group))
    );
    e.mem.set_u32(group, STATIC_GROUP_VTABLE);
    construct_map(
        e,
        group.wrapping_add(FIELD_SETS_MAP),
        SET_MAP_BASE_VTABLE,
        SET_MAP_VTABLE,
    );
    this
}

// Typed from 00e94b00
pub fn vb_set_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let set = this.addr();
    e.mem
        .set_u32(set.wrapping_add(FIELD_SET_BLOCKS), SET_BLOCK_ARRAY_VTABLE);
    e.mem.set_u16(set.wrapping_add(0x24), 0);
    e.mem.set_u16(set.wrapping_add(0x26), 0);
    e.mem.set_u16(set.wrapping_add(0x2a), 1);
    e.mem.set_u16(set.wrapping_add(0x28), 0);
    e.mem.set_u32(set.wrapping_add(FIELD_SET_BLOCKS_DATA), 0);
    let block_size = e.global::<u32>(DEFAULT_BLOCK_SIZE);
    e.mem.set_u32(set.wrapping_add(0x0c), block_size);
    for offset in [4u32, 8, 0, 0x10, 0x14, 0x18] {
        e.mem.set_u32(set.wrapping_add(offset), 0);
    }
    if e.mem.u16(set.wrapping_add(0x26)) != 0 {
        let mut slot = 0u16;
        loop {
            let elements = e.mem.u32(set.wrapping_add(FIELD_SET_BLOCKS_DATA));
            e.mem
                .set_u32(elements.wrapping_add(u32::from(slot).wrapping_mul(4)), 0);
            slot = slot.wrapping_add(1);
            if slot >= e.mem.u16(set.wrapping_add(0x26)) {
                break;
            }
        }
    }
    e.mem.set_u16(set.wrapping_add(0x26), 0);
    e.mem.set_u16(set.wrapping_add(0x28), 0);
    e.mem.set_u32(set.wrapping_add(FIELD_SET_BLOCK_LIST), 0);
    let threshold = e.global::<u32>(DEFAULT_FREE_SPACE_THRESHOLD);
    e.mem.set_u32(set.wrapping_add(0x30), threshold);
    this
}

// Typed from 00e94b80
pub fn vb_set_create(
    e: &mut Engine,
    block_size: u32,
    device: u32,
    fvf: u32,
    flags: u32,
    index: u32,
) -> u32 {
    let block = ni_new(e, VB_SET_SIZE);
    if block == 0 {
        return 0;
    }
    let set = typed_call!(
        super::FAMILY,
        0x00e9_4b00,
        vb_set_construct(e, Ptr::new(block))
    )
    .addr();
    if set == 0 {
        return 0;
    }
    e.mem.set_u32(set.wrapping_add(0x0c), block_size);
    if device != 0 {
        e.mem.set_u32(set.wrapping_add(0x10), device);
        e.vcall(device, SLOT_COM_ADD_REF, &args![]);
    } else {
        let held = e.mem.u32(set.wrapping_add(0x10));
        if held != 0 {
            e.vcall(held, SLOT_COM_RELEASE, &args![]);
        }
        e.mem.set_u32(set.wrapping_add(0x10), 0);
    }
    e.mem.set_u32(set.wrapping_add(4), fvf);
    e.mem.set_u32(set.wrapping_add(8), flags);
    e.mem.set_u32(set, index);
    let _: u32 = typed_call!(
        super::FAMILY,
        0x00e9_41a0,
        super::d3d_vb_blocks::vb_set_desc_init_usage(e, set)
    );
    set
}

// Typed from 00e94c00
pub fn static_group_create(e: &mut Engine) -> u32 {
    let block = ni_new(e, STATIC_GROUP_SIZE);
    if block == 0 {
        return 0;
    }
    typed_call!(
        super::FAMILY,
        0x00e9_4ab0,
        static_group_construct(e, Ptr::new(block))
    )
    .addr()
}

// Typed from 00e94c20
pub fn static_group_create_chip(e: &mut Engine, this: Ptr, data: Ptr, stream: u32) -> u32 {
    let group = this.addr();
    let data = data.addr();
    let mut key = e.mem.u32(data.wrapping_add(0x0c));
    let stride = stream_stride(e, data, stream);
    if key == 0 {
        key = stride | KEY_STRIDE_TAG;
    }
    let mut set_flags = 0u32;
    if e.mem.u8(data.wrapping_add(0x14)) != 0 {
        key |= KEY_SOFTWARE_VP_TAG;
        set_flags = SET_FLAG_SOFTWARE_VP;
    }
    let map = group.wrapping_add(FIELD_SETS_MAP);
    let set = e.with_stack(4, |e, found| {
        let found = found.addr();
        e.mem.set_u32(found, 0);
        let held = engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(map), crate::word_as(key), crate::word_as(found)); registers map, key, found).bool();
        let set = e.mem.u32(found);
        if held && set != 0 {
            return set;
        }
        let device = e.mem.u32(group.wrapping_add(8));
        let set = typed_call!(
            super::FAMILY,
            0x00e9_4b80,
            vb_set_create(e, DEFAULT_STATIC_SET_BLOCK_SIZE, device, key, set_flags, 0)
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x00b5_7ea0,
            crate::dispatch::object_callbacks::set_at_initialize_slot(e, Ptr::new(map), key, set)
        );
        set
    });
    let streams = e.mem.u32(data.wrapping_add(0x20));
    let size = e.mem.u32(data.wrapping_add(0x1c)).wrapping_mul(stride);
    let chip = typed_call!(
        super::FAMILY,
        0x00e9_4650,
        vb_set_allocate_chip(e, Ptr::new(set), size, u8::from(streams > 1))
    );
    let offset = e.mem.u32(chip.wrapping_add(0x0c));
    // Exe runs unsigned `DIV` by `stride`; zero stride faults as in the executable.
    e.mem.set_u32(data.wrapping_add(0x38), offset / stride);
    chip
}

// Typed from 00e94d00
pub fn static_group_remove_object_ov2(e: &mut Engine, this: Ptr, part: Ptr) {
    static_remove_buffer_data(e, this, part, 0x28);
}

// Typed from 00e94db0
pub fn static_group_remove_object_ov3(e: &mut Engine, this: Ptr, object: Ptr) {
    static_remove_buffer_data(e, this, object, 0x1c);
}

// Typed from 00e94d30
pub fn unshared_group_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, UNSHARED_GROUP_VTABLE);
    if base == e.global::<u32>(UNSHARED_GROUP_INSTANCE) {
        e.set_global(UNSHARED_GROUP_INSTANCE, 0u32);
    }
    typed_call!(
        super::FAMILY,
        0x00e9_8710,
        super::d3d_vb_blocks::geometry_group_base_destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, base, UNSHARED_GROUP_SIZE);
    }
    this
}

// Typed from 00e94de0
pub fn unshared_group_add_object(e: &mut Engine, this: Ptr, object: Ptr) {
    let object = object.addr();
    if e.mem.u32(object.wrapping_add(0x1c)) != 0 {
        return;
    }
    let data = new_buffer_data(e);
    e.mem
        .set_u32(data.wrapping_add(0x3c), DEFAULT_PRIMITIVE_TYPE);
    e.mem.set_u32(object.wrapping_add(0x1c), data);
    e.mem
        .set_u32(data.wrapping_add(4), DEFAULT_GROUP_BUFFER_FLAGS);
    typed_call!(
        super::FAMILY,
        0x00e9_8730,
        group_add_object(e, this, Ptr::new(data))
    );
}

// Typed from 00e94e30
pub fn unshared_group_create_chip(e: &mut Engine, this: Ptr, data: Ptr, stream: u32) -> Ptr {
    let group = this.addr();
    let data = data.addr();
    let vertices = e.mem.u32(data.wrapping_add(0x1c));
    let stride = stream_stride(e, data, stream);
    let length = stride.wrapping_mul(vertices);
    let usage = if e.mem.u8(data.wrapping_add(0x14)) != 0 {
        D3DUSAGE_WRITEONLY_SOFTWARE
    } else {
        D3DUSAGE_WRITEONLY
    };
    let device = e.mem.u32(group.wrapping_add(8));
    let fvf = e.mem.u32(data.wrapping_add(0x0c));
    let pool = u32::from(e.global::<u8>(POOL_FLAG_GLOBAL) == 0);
    // The exe reuses the `data` argument slot, initialized with the device's vtable, as the out buffer.
    let buffer = e.with_stack(4, |e, slot| {
        let vtable = e.mem.u32(device);
        e.mem.set_u32(slot.addr(), vtable);
        engine_core::native_draw::make_buffer(
            e,
            device,
            engine_core::native_draw::NewBuffer {
                index: false,
                length,
                usage,
                format: fvf,
                pool,
                shared: 0,
            },
            slot.addr(),
        );
        e.mem.u32(slot.addr())
    });
    let chip = ni_new(e, VB_CHIP_SIZE);
    if chip == 0 {
        return Ptr::NULL;
    }
    for offset in [0x00u32, 0x04, 0x08, 0x0c, 0x14, 0x10, 0x18, 0x1c] {
        e.mem.set_u32(chip.wrapping_add(offset), 0);
    }
    e.mem.set_u32(chip.wrapping_add(0x08), buffer);
    e.mem.set_u32(chip.wrapping_add(0x14), length);
    e.mem.set_u32(chip, 0);
    e.mem.set_u32(chip.wrapping_add(0x04), 0);
    e.mem.set_u32(chip.wrapping_add(0x0c), 0);
    e.mem.set_u32(chip.wrapping_add(0x10), 0);
    Ptr::new(chip)
}

// Typed from 00e94ee0
pub fn unshared_group_release_chip(e: &mut Engine, _this: Ptr, data: Ptr, stream: u32) {
    let data = data.addr();
    if stream >= e.mem.u32(data.wrapping_add(0x20)) {
        return;
    }
    let chips = e.mem.u32(data.wrapping_add(0x28));
    let chip = e.mem.u32(chips.wrapping_add(stream.wrapping_mul(4)));
    if chip == 0 {
        return;
    }
    let buffer = e.mem.u32(chip.wrapping_add(0x08));
    if buffer != 0 {
        engine_core::native_draw::release(e, buffer);
    }
    if stream < e.mem.u32(data.wrapping_add(0x20)) {
        let chips = e.mem.u32(data.wrapping_add(0x28));
        e.mem.set_u32(chips.wrapping_add(stream.wrapping_mul(4)), 0);
    }
    e.mem.set_u32(chip.wrapping_add(0x08), 0);
    ni_sized_delete(e, chip, VB_CHIP_SIZE);
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e9_4150, vb_set_remove_block_from_list(Ptr, u32)),
        entry!(0x00e9_4330, vb_set_destroy_block(Ptr, u32)),
        entry!(0x00e9_4490, vb_set_free_chip(Ptr, u32, u32)),
        entry!(0x00e9_4650, vb_set_allocate_chip(Ptr, u32, u8) -> u32),
        entry!(0x00e9_46b0, static_group_purge(Ptr)),
        entry!(0x00e9_4740, static_group_remove_object(Ptr, Ptr)),
        entry!(0x00e9_4770, static_group_release_chip(Ptr, Ptr, u32)),
        entry!(
            0x00e9_4890,
            static_group_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x00e9_48f0, static_group_add_object_ext(Ptr, Ptr, u32, Ptr)),
        entry!(0x00e9_4a30, static_group_add_object(Ptr, Ptr)),
        entry!(
            0x00e9_4a80,
            block_array_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x00e9_4ab0, static_group_construct(Ptr) -> Ptr),
        entry!(0x00e9_4b00, vb_set_construct(Ptr) -> Ptr),
        entry!(0x00e9_4b80, vb_set_create(u32, u32, u32, u32, u32) -> u32),
        entry!(0x00e9_4c00, static_group_create() -> u32),
        entry!(0x00e9_4c20, static_group_create_chip(Ptr, Ptr, u32) -> u32),
        entry!(0x00e9_4d00, static_group_remove_object_ov2(Ptr, Ptr)),
        entry!(
            0x00e9_4d30,
            unshared_group_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x00e9_4db0, static_group_remove_object_ov3(Ptr, Ptr)),
        entry!(0x00e9_4de0, unshared_group_add_object(Ptr, Ptr)),
        entry!(0x00e9_4e30, unshared_group_create_chip(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00e9_4ee0, unshared_group_release_chip(Ptr, Ptr, u32)),
    ]
}
