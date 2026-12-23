//! `NiMeshPSysData` mesh pools, particle lifecycle, cloning, streaming and viewer strings.

use super::shared::{push_viewer_class_name, stream_read, stream_write};
use super::{data, modifiers, objects, psys_data, FAMILY};
use crate::nimain::helpers::{
    add_ref, assign_ref_counted, low_u16, ni_free, ni_new, ni_sized_delete, release_ref,
};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `NiMeshPSysData` vtable, size, RTTI record and pool array vtables.
const VTABLE: u32 = 0x010c_07ec;
const OBJECT_SIZE: u32 = 0x98;
const RTTI: u32 = 0x0120_27c0;
const POOLS_VTABLE: u32 = 0x010c_08a0;
const POOLS_ARRAY_VTABLE: u32 = 0x010c_07e0;
const POOL_VTABLE: u32 = 0x0101_fbd4;

/// Field offsets on `NiMeshPSysData` and `NiPSysData`.
const DATA_VERTICES: u32 = 0x08;
const DATA_ACTIVE: u32 = 0x50;
const DATA_INFO: u32 = 0x70;
const DATA_NUM_ADDED: u32 = 0x78;
const DATA_ADDED_BASE: u32 = 0x7a;
const PARTICLE_MESHES: u32 = 0x7c;
const FILL_POOLS_ON_LOAD: u32 = 0x80;
const DEFAULT_POOL_SIZE: u32 = 0x84;
const POOLS: u32 = 0x88;
const POOLS_BASE: u32 = 0x8c;
const POOLS_MAX_SIZE: u32 = 0x90;
const POOLS_SIZE: u32 = 0x92;
const POOLS_USED: u32 = 0x94;
const POOLS_GROW_BY: u32 = 0x96;

/// Pool allocator global and overridable heap functions (kept on `e.call`).
const POOL_ALLOCATOR: u32 = 0x011f_6238;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const POOL_FREE: u32 = 0x00aa_4060;

/// `NiStream` file version (+0xd8); versions up to `0a010000` carry no pool metadata.
const STREAM_VERSION: u32 = 0xd8;
const POOL_DATA_VERSION: u32 = 0x0a01_0000;

/// Vtable slots.
const DELETE_SLOT: u32 = 0x00;
const SAVE_LINK_ID_SLOT: u32 = 0x30;
const CREATE_CLONE_SLOT: u32 = 0x48;
const REGISTER_STREAMABLES_SLOT: u32 = 0x54;
const IS_EQUAL_SLOT: u32 = 0x5c;
const PROCESS_CLONE_SLOT: u32 = 0x68;
const DETACH_CHILD_AT_SLOT: u32 = 0xec;
const DETACH_CHILD_SLOT: u32 = 0xf0;
const SET_AT_SLOT: u32 = 0xf8;

fn drop_pools_down_to(e: &mut Engine, base: u32, keep: u32) {
    loop {
        let size = e.mem.u16(base.wrapping_add(POOLS_SIZE));
        if size != 0 {
            let index = size - 1;
            e.mem.set_u16(base.wrapping_add(POOLS_SIZE), index);
            let slot = e
                .mem
                .u32(base.wrapping_add(POOLS_BASE))
                .wrapping_add(u32::from(index) * 4);
            let pool = e.mem.u32(slot);
            e.mem.set_u32(slot, 0);
            if pool != 0 {
                let used = e
                    .mem
                    .u16(base.wrapping_add(POOLS_USED))
                    .wrapping_add(0xffff);
                e.mem.set_u16(base.wrapping_add(POOLS_USED), used);
                e.vcall(pool, DELETE_SLOT, &args![1u32]);
            }
        }
        if u32::from(e.mem.u16(base.wrapping_add(POOLS_SIZE))) <= keep {
            break;
        }
    }
}

fn new_pool(e: &mut Engine) -> u32 {
    let pool = e.call(POOL_ALLOCATE, &args![POOL_ALLOCATOR, 0x10u32]).u32();
    if pool == 0 {
        return 0;
    }
    e.mem.set_u16(pool.wrapping_add(0x0e), 1);
    e.mem.set_u16(pool.wrapping_add(0x08), 0);
    e.mem.set_u16(pool.wrapping_add(0x0a), 0);
    e.mem.set_u16(pool.wrapping_add(0x0c), 0);
    e.mem.set_u32(pool.wrapping_add(0x04), 0);
    e.mem.set_u32(pool, POOL_VTABLE);
    pool
}

fn add_pool(e: &mut Engine, base: u32, index: u32, size: u32, slot: u32) {
    let pool = new_pool(e);
    e.mem.set_u32(slot, pool);
    typed_call!(
        crate::scripts::FAMILY,
        0x0060_bef0,
        crate::scripts::quest::fn_0060bef0(e, Ptr::new(pool), size)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x00ba_3aa0,
        crate::scene::frame::texture_array_set_at(
            e,
            Ptr::new(base.wrapping_add(POOLS)),
            index,
            Ptr::new(slot)
        )
    );
}

// Typed from 00c30a80
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c30bd0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00c3_09d0, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), OBJECT_SIZE);
    }
    this
}

// Typed from 00c308d0
pub fn set_active_vertex_count(e: &mut Engine, this: Ptr, count: u32) {
    let base = this.addr();
    let count = low_u16(count);
    let mut index = count;
    if index < e.mem.u16(base.wrapping_add(DATA_ACTIVE)) {
        loop {
            let meshes = e.mem.u32(base.wrapping_add(PARTICLE_MESHES));
            e.vcall(meshes, DETACH_CHILD_SLOT, &args![u32::from(index)]);
            index = index.wrapping_add(1);
            if index >= e.mem.u16(base.wrapping_add(DATA_ACTIVE)) {
                break;
            }
        }
    }
    let vertices = e.mem.u16(base.wrapping_add(DATA_VERTICES));
    let active = count.min(vertices);
    e.mem.set_u16(base.wrapping_add(DATA_ACTIVE), active);
}

// Typed from 00c30920
pub fn process_clone(e: &mut Engine, this: Ptr, cloning: u32) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d430,
        crate::nimain::object::process_clone(e, this, Ptr::new(cloning))
    );
    let meshes = e.mem.u32(this.addr().wrapping_add(PARTICLE_MESHES));
    e.vcall(meshes, PROCESS_CLONE_SLOT, &args![cloning]);
}

// Typed from 00c30940
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: u32) -> bool {
    if !typed_call!(
        FAMILY,
        0x00a7_5f00,
        psys_data::register_streamables(e, this, Ptr::new(stream))
    ) {
        return false;
    }
    let meshes = e.mem.u32(this.addr().wrapping_add(PARTICLE_MESHES));
    e.vcall(meshes, REGISTER_STREAMABLES_SLOT, &args![stream]);
    true
}

// Typed from 00c30970
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(FAMILY, 0x00c2_4de0, psys_data::is_equal(e, this, other)) {
        return false;
    }
    let meshes = e.mem.u32(this.addr().wrapping_add(PARTICLE_MESHES));
    let theirs = e.mem.u32(other.addr().wrapping_add(PARTICLE_MESHES));
    e.vcall(meshes, IS_EQUAL_SLOT, &args![theirs]).bool()
}

// Typed from 00c309a0
pub fn pool_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let buffer = e.mem.u32(this.addr().wrapping_add(4));
    e.mem.set_u32(this.addr(), POOLS_ARRAY_VTABLE);
    ni_free(e, buffer);
    if flags & 1 != 0 {
        e.call(POOL_FREE, &args![POOL_ALLOCATOR, this]);
    }
    this
}

// Typed from 00c309d0
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    if e.mem.u16(base.wrapping_add(POOLS_SIZE)) > 0 {
        drop_pools_down_to(e, base, 0);
    }
    let buffer = e.mem.u32(base.wrapping_add(POOLS_BASE));
    e.mem.set_u32(base.wrapping_add(POOLS), POOLS_ARRAY_VTABLE);
    ni_free(e, buffer);
    let meshes = e.mem.u32(base.wrapping_add(PARTICLE_MESHES));
    if meshes != 0 {
        release_ref(e, meshes);
    }
    typed_call!(FAMILY, 0x00c2_4ef0, psys_data::destruct(e, this));
}

// Typed from 00c30a90
pub fn resolve_added_particles(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let first = u32::from(e.mem.u16(base.wrapping_add(DATA_ADDED_BASE)));
    let mut index = first;
    let mut end = first + u32::from(e.mem.u16(base.wrapping_add(DATA_NUM_ADDED)));
    while (index as i32) < end as i32 {
        let meshes = e.mem.u32(base.wrapping_add(PARTICLE_MESHES));
        let children = e.mem.u32(meshes.wrapping_add(0xa0));
        let child = e.mem.u32(children.wrapping_add(index * 4));
        if child != 0 {
            let flags = e.mem.u32(child.wrapping_add(0x30)) & 0xffff_fffe;
            e.mem.set_u32(child.wrapping_add(0x30), flags);
        }
        index = (index + 1) & 0xffff;
        end = u32::from(e.mem.u16(base.wrapping_add(DATA_ADDED_BASE)))
            + u32::from(e.mem.u16(base.wrapping_add(DATA_NUM_ADDED)));
    }
    typed_call!(FAMILY, 0x00c2_4d20, data::resolve_added(e, Ptr::new(base)));
}

// Typed from 00c30ae0
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning: u32) {
    typed_call!(
        FAMILY,
        0x00c2_4f20,
        psys_data::copy_members(e, this, clone, Ptr::new(cloning))
    );
    let meshes = e.mem.u32(this.addr().wrapping_add(PARTICLE_MESHES));
    let copy = e.vcall(meshes, CREATE_CLONE_SLOT, &args![cloning]).u32();
    assign_ref_counted(e, clone.addr().wrapping_add(PARTICLE_MESHES), copy);
    let fill = e.mem.u8(this.addr().wrapping_add(FILL_POOLS_ON_LOAD));
    e.mem
        .set_u8(clone.addr().wrapping_add(FILL_POOLS_ON_LOAD), fill);
}

// Typed from 00c30b70
pub fn link_object(e: &mut Engine, this: Ptr, stream: u32) {
    typed_call!(
        FAMILY,
        0x00a7_b7d0,
        psys_data::link_object(e, this, Ptr::new(stream))
    );
    let object = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3430,
        crate::nimain::stream::get_object_from_link_id(e, Ptr::new(stream))
    );
    assign_ref_counted(e, this.addr().wrapping_add(PARTICLE_MESHES), object);
}

// Typed from 00c30c00
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00c2_4c90,
        objects::psys_data_constructor(e, Ptr::new(base))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base.wrapping_add(PARTICLE_MESHES), 0);
    e.mem.set_u16(base.wrapping_add(POOLS_GROW_BY), 1);
    e.mem.set_u32(base.wrapping_add(POOLS_BASE), 0);
    e.mem.set_u16(base.wrapping_add(POOLS_MAX_SIZE), 0);
    e.mem.set_u16(base.wrapping_add(POOLS_SIZE), 0);
    e.mem.set_u16(base.wrapping_add(POOLS_USED), 0);
    e.mem.set_u32(base.wrapping_add(POOLS), POOLS_VTABLE);
    this
}

// Typed from 00c30c50
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> u32 {
    let block = ni_new(e, OBJECT_SIZE);
    let clone = if block != 0 {
        typed_call!(FAMILY, 0x00c3_0c00, construct(e, Ptr::new(block))).addr()
    } else {
        0
    };
    typed_call!(
        FAMILY,
        0x00c3_0ae0,
        copy_members(e, this, Ptr::new(clone), cloning)
    );
    clone
}

// Typed from 00c30ca0
pub fn factory(e: &mut Engine) -> u32 {
    let block = ni_new(e, OBJECT_SIZE);
    if block == 0 {
        return 0;
    }
    typed_call!(FAMILY, 0x00c3_0c00, construct(e, Ptr::new(block))).addr()
}

// Typed from 00c30cc0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(FAMILY, 0x00c2_5560, psys_data::save_binary(e, this, stream));
    e.with_stack(0x0c, |e, frame| {
        let (first, second, argument) = (frame.addr(), frame.addr() + 4, frame.addr() + 8);
        let stream_addr = stream.addr();
        e.mem.set_u32(argument, stream_addr);
        stream_write(
            e,
            stream_addr,
            base.wrapping_add(DEFAULT_POOL_SIZE),
            4,
            argument,
        );
        let fill = e.mem.u8(base.wrapping_add(FILL_POOLS_ON_LOAD));
        e.mem.set_u8(argument, fill);
        stream_write(e, stream_addr, argument, 1, first);
        let count = u32::from(e.mem.u16(base.wrapping_add(POOLS_SIZE)));
        e.mem.set_u32(first, count);
        stream_write(e, stream_addr, first, 4, argument);
        let mut index = 0u32;
        if e.mem.u16(base.wrapping_add(POOLS_SIZE)) != 0 {
            loop {
                let pool = e.mem.u32(
                    e.mem
                        .u32(base.wrapping_add(POOLS_BASE))
                        .wrapping_add(index * 4),
                );
                let buffer = if pool != 0 {
                    e.mem
                        .set_u32(first, u32::from(e.mem.u16(pool.wrapping_add(8))));
                    first
                } else {
                    e.mem.set_u32(second, 0);
                    second
                };
                stream_write(e, stream_addr, buffer, 4, argument);
                index += 1;
                if index >= u32::from(e.mem.u16(base.wrapping_add(POOLS_SIZE))) {
                    break;
                }
            }
        }
    });
    let meshes = e.mem.u32(base.wrapping_add(PARTICLE_MESHES));
    e.vcall(stream.addr(), SAVE_LINK_ID_SLOT, &args![meshes]);
}

// Typed from 00c30df0
pub fn return_to_pool(e: &mut Engine, this: Ptr, pool_index: u32, object: u32) {
    let base = this.addr();
    e.with_stack(4, |e, argument| {
        let argument_addr = argument.addr();
        e.mem.set_u32(argument_addr, object);
        if pool_index < u32::from(e.mem.u16(base.wrapping_add(POOLS_SIZE))) {
            let slot = e
                .mem
                .u32(base.wrapping_add(POOLS_BASE))
                .wrapping_add(pool_index.wrapping_mul(4));
            if e.mem.u32(slot) != 0 {
                let pool = e.mem.u32(slot);
                if e.mem.u16(pool.wrapping_add(0x0a)) < e.mem.u16(pool.wrapping_add(8)) {
                    let pool = e.mem.u32(slot);
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_fc50,
                        crate::cell_refs::methods::bipedanim_invoke_step(
                            e,
                            Ptr::new(pool),
                            argument
                        )
                    );
                }
            }
        }
        let held = e.mem.u32(argument_addr);
        if held != 0 {
            release_ref(e, held);
        }
    });
}

// Typed from 00c30e80
pub fn remove_particle(e: &mut Engine, this: Ptr, index: u32) {
    let base = this.addr();
    let last = u32::from(e.mem.u16(base.wrapping_add(DATA_ACTIVE)).wrapping_sub(1));
    let particle = index & 0xffff;
    let info = e.mem.u32(base.wrapping_add(DATA_INFO));
    let generation = e
        .mem
        .u16(info.wrapping_add(particle * 0x1c).wrapping_add(0x18));
    typed_call!(
        FAMILY,
        0x00c2_4cc0,
        modifiers::remove_particle(e, Ptr::new(base), index)
    );
    e.with_stack(8, |e, frame| {
        let (moved, removed) = (frame.addr(), frame.addr() + 4);
        let meshes = e.mem.u32(base.wrapping_add(PARTICLE_MESHES));
        e.mem.set_u32(removed, 0);
        if particle == last {
            e.vcall(meshes, DETACH_CHILD_AT_SLOT, &args![last, removed]);
        } else {
            e.mem.set_u32(moved, 0);
            e.vcall(meshes, DETACH_CHILD_AT_SLOT, &args![last, moved]);
            let meshes = e.mem.u32(base.wrapping_add(PARTICLE_MESHES));
            e.vcall(meshes, DETACH_CHILD_AT_SLOT, &args![particle, removed]);
            let meshes = e.mem.u32(base.wrapping_add(PARTICLE_MESHES));
            let child = e.mem.u32(moved);
            e.vcall(meshes, SET_AT_SLOT, &args![particle, child]);
            let child = e.mem.u32(moved);
            if child != 0 {
                release_ref(e, child);
            }
        }
        let object = e.mem.u32(removed);
        if object != 0 {
            add_ref(e, object);
        }
        typed_call!(
            FAMILY,
            0x00c3_0df0,
            return_to_pool(e, this, u32::from(generation), object)
        );
        let object = e.mem.u32(removed);
        if object != 0 {
            release_ref(e, object);
        }
    });
}

// Typed from 00c30f90
pub fn set_num_generations(e: &mut Engine, this: Ptr, count: u32) {
    let base = this.addr();
    let current = u32::from(e.mem.u16(base.wrapping_add(POOLS_SIZE)));
    if count < current {
        drop_pools_down_to(e, base, count);
        return;
    }
    if count == current {
        return;
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(
            e,
            Ptr::new(base.wrapping_add(POOLS)),
            count
        )
    );
    e.with_stack(4, |e, slot| {
        let mut index = current;
        while index < count {
            let size = e.mem.u32(base.wrapping_add(DEFAULT_POOL_SIZE));
            add_pool(e, base, index, size, slot.addr());
            index += 1;
        }
    });
}

// Typed from 00c31090
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    let stream_addr = stream.addr();
    typed_call!(FAMILY, 0x00c2_5340, psys_data::load_binary(e, this, stream));
    if e.mem.u32(stream_addr.wrapping_add(STREAM_VERSION)) <= POOL_DATA_VERSION {
        let vertices = u32::from(e.mem.u16(base.wrapping_add(DATA_VERTICES)));
        e.mem
            .set_u32(base.wrapping_add(DEFAULT_POOL_SIZE), vertices);
        typed_call!(FAMILY, 0x00c3_0f90, set_num_generations(e, this, 1));
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_45b0,
            crate::nimain::stream::read_link_id(e, Ptr::new(stream_addr))
        );
        return;
    }
    e.with_stack(0x10, |e, frame| {
        let (count_slot, size_slot, component_slot, argument) = (
            frame.addr(),
            frame.addr() + 4,
            frame.addr() + 8,
            frame.addr() + 0x0c,
        );
        e.mem.set_u32(argument, stream_addr);
        stream_read(
            e,
            stream_addr,
            base.wrapping_add(DEFAULT_POOL_SIZE),
            4,
            4,
            component_slot,
        );
        stream_read(e, stream_addr, argument, 1, 1, component_slot);
        let fill = u8::from(e.mem.u8(argument) != 0);
        e.mem.set_u8(base.wrapping_add(FILL_POOLS_ON_LOAD), fill);
        stream_read(e, stream_addr, count_slot, 4, 4, component_slot);
        let count = e.mem.u32(count_slot);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a9_0180,
            crate::nimain::old_screen_space::element_array_set_size(
                e,
                Ptr::new(base.wrapping_add(POOLS)),
                count
            )
        );
        let mut index = 0u32;
        while index < e.mem.u32(count_slot) {
            stream_read(e, stream_addr, size_slot, 4, 4, component_slot);
            let size = e.mem.u32(size_slot);
            if size != 0 {
                add_pool(e, base, index, size, component_slot);
            }
            index += 1;
        }
    });
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_45b0,
        crate::nimain::stream::read_link_id(e, Ptr::new(stream_addr))
    );
}

// Typed from 00c31210
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c2_55b0,
        psys_data::get_viewer_strings(e, this, strings)
    );
    push_viewer_class_name(e, strings, RTTI);
}
