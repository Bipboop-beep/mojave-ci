//! `NiD3DGeometryGroupManager` (`gamebryo-051`, 11 functions; `00e88dc0` already native in
//! `shader::state::add_object_to_group`).

use crate::nimain::helpers::{ni_free, ni_new, ni_sized_delete};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const MANAGER_VTABLE: u32 = 0x010e_f718;
const MANAGER_SIZE: u32 = 0x1c;

const PARTITION_STRIDE: u32 = 0x2c;
const SLOT_COM_ADD_REF: u32 = 0x04;
const SLOT_COM_RELEASE: u32 = 0x08;
const SLOT_GROUP_PURGE: u32 = 0x00;
const SLOT_GROUP_ADD_OBJECT: u32 = 0x04;
const SLOT_GROUP_REMOVE_OBJECT: u32 = 0x0c;
const SLOT_GROUP_REMOVE_PARTITION: u32 = 0x10;
const SLOT_GROUP_REMOVE_DATA: u32 = 0x14;
const SLOT_GROUP_DELETE: u32 = 0x24;
const SLOT_MANAGER_IS_EMPTY: u32 = 0x0c;

// Typed from 00e88c30
pub fn destroy_group(e: &mut Engine, this: Ptr, group: u32) -> bool {
    let base = this.addr();
    if group == 0 {
        return false;
    }
    if !e.vcall(base, SLOT_MANAGER_IS_EMPTY, &args![group]).bool() {
        return false;
    }
    let count = e.mem.u32(base.wrapping_add(0xc));
    let array = e.mem.u32(base.wrapping_add(4));
    let mut index = 0xffff_ffffu32;
    for at in 0..count {
        if e.mem.u32(array.wrapping_add(at.wrapping_mul(4))) == group {
            index = at;
            break;
        }
    }
    let count = e.mem.u32(base.wrapping_add(0xc)).wrapping_sub(1);
    e.mem.set_u32(base.wrapping_add(0xc), count);
    let array = e.mem.u32(base.wrapping_add(4));
    let last = e.mem.u32(array.wrapping_add(count.wrapping_mul(4)));
    e.mem
        .set_u32(array.wrapping_add(index.wrapping_mul(4)), last);
    e.vcall(group, SLOT_GROUP_DELETE, &args![1u32]);
    true
}

// Typed from 00e88c90
pub fn is_group_empty(e: &mut Engine, _this: Ptr, group: u32) -> bool {
    e.mem.u32(group.wrapping_add(4)) == 0
}

// Typed from 00e88ca0
pub fn add_object_to_group_entry(e: &mut Engine, _this: Ptr, group: u32, object: u32) -> bool {
    if e.mem.u32(object.wrapping_add(0x1c)) != 0 {
        return false;
    }
    e.vcall(group, SLOT_GROUP_ADD_OBJECT, &args![object]);
    true
}

// Typed from 00e88cc0
pub fn remove_object_from_group_entry(e: &mut Engine, _this: Ptr, object: u32) -> bool {
    let entry = e.mem.u32(object.wrapping_add(0x1c));
    if entry == 0 {
        return false;
    }
    let group = e.mem.u32(entry.wrapping_add(8));
    e.vcall(group, SLOT_GROUP_REMOVE_OBJECT, &args![object]);
    if e.mem.u32(group.wrapping_add(4)) == 0 {
        e.vcall(group, SLOT_GROUP_PURGE, &args![]);
    }
    true
}

// Typed from 00e88d00
pub fn remove_skin_partition_from_group(e: &mut Engine, _this: Ptr, skin_partition: u32) -> bool {
    let count = e.mem.u32(skin_partition.wrapping_add(8));
    let mut partition = e.mem.u32(skin_partition.wrapping_add(0xc));
    let first_data = e.mem.u32(partition.wrapping_add(0x28));
    let group = e.mem.u32(first_data.wrapping_add(8));
    let mut removed = false;
    if count == 0 {
        return removed;
    }
    for _ in 0..count {
        let data = e.mem.u32(partition.wrapping_add(0x28));
        if data != 0 {
            let owner = e.mem.u32(data.wrapping_add(8));
            e.vcall(owner, SLOT_GROUP_REMOVE_PARTITION, &args![partition]);
            removed = true;
        }
        partition = partition.wrapping_add(PARTITION_STRIDE);
    }
    if removed && e.mem.u32(group.wrapping_add(4)) == 0 {
        e.vcall(group, SLOT_GROUP_PURGE, &args![]);
    }
    removed
}

// Typed from 00e88d60
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let count = e.mem.u32(base.wrapping_add(0xc));
    e.mem.set_u32(base, MANAGER_VTABLE);
    for index in 0..count {
        let array = e.mem.u32(base.wrapping_add(4));
        let group = e.mem.u32(array.wrapping_add(index.wrapping_mul(4)));
        if group != 0 {
            e.vcall(group, SLOT_GROUP_DELETE, &args![1u32]);
        }
    }
    typed_call!(
        super::FAMILY,
        0x00e9_4290,
        super::d3d_vb_blocks::vb_free_pools_shutdown(e)
    );
    let device = e.mem.u32(base.wrapping_add(0x10));
    if device != 0 {
        e.vcall(device, SLOT_COM_RELEASE, &args![]);
    }
    let array = e.mem.u32(base.wrapping_add(4));
    ni_free(e, array);
    typed_call!(
        crate::geometry::FAMILY,
        0x00a7_f820,
        crate::geometry::nimain_lifecycle::instance_destruct(e, this)
    );
}

// Typed from 00e88e40
pub fn remove_object_from_group(e: &mut Engine, this: Ptr, data: u32, skin_instance: u32) -> bool {
    if skin_instance != 0 {
        let skin_partition = e.mem.u32(skin_instance.wrapping_add(0xc));
        if skin_partition != 0 {
            return typed_call!(
                super::FAMILY,
                0x00e8_8d00,
                remove_skin_partition_from_group(e, this, skin_partition)
            );
        }
    }
    let buffer_data = e.mem.u32(data.wrapping_add(0x34));
    if buffer_data == 0 {
        return false;
    }
    let group = e.mem.u32(buffer_data.wrapping_add(8));
    e.vcall(group, SLOT_GROUP_REMOVE_DATA, &args![data]);
    if e.mem.u32(group.wrapping_add(4)) == 0 {
        e.vcall(group, SLOT_GROUP_PURGE, &args![]);
    }
    true
}

// Typed from 00e88e90
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00e8_8d60, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), MANAGER_SIZE);
    }
    this
}

// Typed from 00e88eb0
pub fn create_manager(e: &mut Engine, device: u32, second: u32) -> u32 {
    let block = ni_new(e, MANAGER_SIZE);
    let manager = if block != 0 {
        typed_call!(
            crate::geometry::FAMILY,
            0x00a7_f810,
            crate::geometry::nimain_lifecycle::instance_construct(e, Ptr::new(block))
        );
        e.mem.set_u32(block, MANAGER_VTABLE);
        for offset in [4u32, 8, 0xc, 0x10, 0x14] {
            e.mem.set_u32(block + offset, 0);
        }
        e.mem.set_u8(block + 0x18, 0);
        block
    } else {
        0
    };
    e.mem.set_u32(manager.wrapping_add(0x10), device);
    e.vcall(device, SLOT_COM_ADD_REF, &args![]);
    e.mem.set_u32(manager.wrapping_add(0x14), second);
    manager
}

// Typed from 00e88f10
pub fn create_group(e: &mut Engine, this: Ptr, group_type: u32) -> u32 {
    let base = this.addr();
    let group = match group_type {
        0 => typed_call!(
            super::FAMILY,
            0x00e9_4c00,
            super::d3d_static_geometry::static_group_create(e)
        ),
        1 => typed_call!(
            super::FAMILY,
            0x00e9_4d70,
            super::d3d_vb_blocks::unshared_geometry_group_create(e)
        ),
        2 => typed_call!(
            super::FAMILY,
            0x00e9_5b10,
            super::d3d_geometry_buffers::dynamic_group_create(e)
        ),
        _ => return 0,
    };
    if group == 0 {
        return 0;
    }
    let count = e.mem.u32(base.wrapping_add(0xc));
    let array = e.mem.u32(base.wrapping_add(4));
    for index in 0..count {
        if e.mem.u32(array.wrapping_add(index.wrapping_mul(4))) == group {
            // Exe tests `TEST EAX,EAX; JGE`: indices with bit 31 set count as absent.
            if i32::from_ne_bytes(index.to_ne_bytes()) >= 0 {
                return group;
            }
            break;
        }
    }
    let set = base.wrapping_add(4);
    let capacity = e.mem.u32(set.wrapping_add(4));
    if count == capacity {
        let grown = if capacity != 0 {
            capacity.wrapping_add(capacity)
        } else {
            1
        };
        engine_core::typed_call!(
            crate::misc_arrays::FAMILY,
            0x00a3_11e0,
            crate::misc_arrays::arrays::resize_word_set(e, set, grown)
        );
    }
    let used = e.mem.u32(set.wrapping_add(8));
    let array = e.mem.u32(set);
    e.mem
        .set_u32(array.wrapping_add(used.wrapping_mul(4)), group);
    let used = e.mem.u32(set.wrapping_add(8)).wrapping_add(1);
    e.mem.set_u32(set.wrapping_add(8), used);
    let device = e.mem.u32(base.wrapping_add(0x10));
    e.mem.set_u32(group.wrapping_add(8), device);
    e.vcall(device, SLOT_COM_ADD_REF, &args![]);
    group
}

// Typed from 00e88fa0
pub fn add_object_to_group_default(
    e: &mut Engine,
    this: Ptr,
    group: u32,
    data: u32,
    skin_instance: u32,
) -> bool {
    let flag = e.mem.u8(this.addr() + 0x18);
    typed_call!(
        super::FAMILY,
        0x00e8_8dc0,
        super::state::add_object_to_group(
            e,
            this.addr(),
            group,
            Ptr::new(data),
            Ptr::new(skin_instance),
            flag,
            0,
            0,
        )
    )
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e8_8c30, destroy_group(Ptr, u32) -> bool),
        entry!(0x00e8_8c90, is_group_empty(Ptr, u32) -> bool),
        entry!(0x00e8_8ca0, add_object_to_group_entry(Ptr, u32, u32) -> bool),
        entry!(0x00e8_8cc0, remove_object_from_group_entry(Ptr, u32) -> bool),
        entry!(
            0x00e8_8d00,
            remove_skin_partition_from_group(Ptr, u32) -> bool
        ),
        entry!(0x00e8_8d60, destruct(Ptr)),
        entry!(
            0x00e8_8e40,
            remove_object_from_group(Ptr, u32, u32) -> bool
        ),
        entry!(0x00e8_8e90, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00e8_8eb0, create_manager(u32, u32) -> u32),
        entry!(0x00e8_8f10, create_group(Ptr, u32) -> u32),
        entry!(
            0x00e8_8fa0,
            add_object_to_group_default(Ptr, u32, u32, u32) -> bool
        ),
    ]
}
