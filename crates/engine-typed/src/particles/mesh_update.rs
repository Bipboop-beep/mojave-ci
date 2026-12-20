//! `NiPSysMeshUpdateModifier` and mesh pool helpers (`gamebryo-046`: 19 functions).

use super::shared::{copy_words, push_viewer_class_name, stream_write};
use super::{mesh_data, modifier_base, FAMILY};
use crate::nimain::helpers::{
    add_ref, low_u16, ni_new, ni_sized_delete, release_and_clear, release_ref,
};
use engine_core::ptr::Ptr;
use engine_core::types::NiTArray;
use engine_core::x87::{x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `NiPSysMeshUpdateModifier` vtable, size, RTTI record and array vtables.
const VTABLE: u32 = 0x010b_dc4c;
const OBJECT_SIZE: u32 = 0x28;
const RTTI: u32 = 0x0120_2530;
const OBJECT_ARRAY_VTABLE: u32 = 0x0101_fbd4;
const ARRAY_VTABLE: u32 = 0x0101_fbcc;
const LOADED_ORDER: u32 = 0x1964;
const VERSION_POOLS: u32 = 0x0a01_0000;
const STREAM_VERSION: u32 = 0xd8;

/// Offsets on `NiPSysModifier`, `NiPSysMeshUpdateModifier`, `NiPSysData`, `NiMeshPSysData`,
/// `NiNode` and `NiAVObject`.
const MODIFIER_ORDER: u32 = 0x0c;
const MODIFIER_TARGET: u32 = 0x10;
const MESHES_ARRAY: u32 = 0x18;
const DATA_VERTICES: u32 = 0x20;
const DATA_RADII: u32 = 0x4c;
const DATA_ACTIVE: u32 = 0x50;
const DATA_SIZES: u32 = 0x54;
const DATA_ROTATION_ANGLES: u32 = 0x5c;
const DATA_ROTATION_AXES: u32 = 0x60;
const DATA_INFOS: u32 = 0x70;
const INFO_SIZE: u32 = 0x1c;
const INFO_AGE: u32 = 0x0c;
const INFO_GENERATION: u32 = 0x18;
const DATA_PARTICLE_MESHES: u32 = 0x7c;
const DATA_FILL_POOLS_ON_LOAD: u32 = 0x80;
const DATA_POOLS: u32 = 0x8c;
const DATA_POOL_COUNT: u32 = 0x92;
const SYSTEM_MODEL_DATA: u32 = 0xb8;
const SYSTEM_MESH_TARGET: u32 = 0x9c;
const NODE_CHILDREN: u32 = 0xa0;
const OBJECT_FLAGS: u32 = 0x30;
const OBJECT_ROTATION: u32 = 0x34;
const OBJECT_TRANSLATION: u32 = 0x58;
const OBJECT_SCALE: u32 = 0x64;

/// Vtable slots.
const STREAM_SAVE_LINK_ID: u32 = 0x30;
const CREATE_CLONE_SLOT: u32 = 0x48;
const REGISTER_STREAMABLES_SLOT: u32 = 0x54;
const IS_EQUAL_SLOT: u32 = 0x5c;
const PROCESS_CLONE_SLOT: u32 = 0x68;
const AV_OBJECT_UPDATE_SLOT: u32 = 0xa4;
const MESH_TARGET_SLOT: u32 = 0xb0;
const MESHES_SET_AT_SLOT: u32 = 0xf8;

fn meshes(this: Ptr) -> Ptr<NiTArray> {
    Ptr::new(this.addr().wrapping_add(MESHES_ARRAY))
}

fn init_meshes(e: &mut Engine, this: Ptr) {
    let array = meshes(this);
    e.set(array, NiTArray::m_usGrowBy, 1);
    e.set(array, NiTArray::m_usMaxSize, 0);
    e.set(array, NiTArray::m_usSize, 0);
    e.set(array, NiTArray::m_usESize, 0);
    e.set(array, NiTArray::m_pBase, 0);
    e.mem.set_u32(array.addr(), OBJECT_ARRAY_VTABLE);
}

// Typed from 00c21720
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c21840
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_19e0,
        modifier_base::get_viewer_strings(e, Ptr::new(this.addr()), strings)
    );
    push_viewer_class_name(e, strings, RTTI);
}

// Typed from 00c20f00
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_18b0,
        modifier_base::load_binary(e, Ptr::new(this.addr()), stream)
    );
    e.mem
        .set_u32(this.addr().wrapping_add(MODIFIER_ORDER), LOADED_ORDER);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_4670,
        crate::nimain::stream::read_multiple_link_ids(e, stream.cast())
    );
}

// Typed from 00c20f30
pub fn process_clone(e: &mut Engine, this: Ptr, process: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_17e0,
        modifier_base::process_clone(e, Ptr::new(this.addr()), process)
    );
    let array = meshes(this);
    let mut i = 0u32;
    while i < u32::from(e.get(array, NiTArray::m_usSize)) {
        let mesh = e
            .mem
            .u32(e.get(array, NiTArray::m_pBase).wrapping_add(4 * i));
        if mesh != 0 {
            e.vcall(mesh, PROCESS_CLONE_SLOT, &args![process]);
        }
        i += 1;
    }
}

// Typed from 00c20f80
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !typed_call!(
        FAMILY,
        0x00c3_1670,
        modifier_base::register_streamables(e, Ptr::new(this.addr()), stream)
    ) {
        return false;
    }
    let array = meshes(this);
    let mut i = 0u32;
    while i < u32::from(e.get(array, NiTArray::m_usSize)) {
        let mesh = e
            .mem
            .u32(e.get(array, NiTArray::m_pBase).wrapping_add(4 * i));
        if mesh != 0 {
            e.vcall(mesh, REGISTER_STREAMABLES_SLOT, &args![stream]);
        }
        i += 1;
    }
    true
}

// Typed from 00c20fd0
pub fn array_pop_back(e: &mut Engine, this: Ptr<NiTArray>, result: Ptr) -> Ptr {
    let size = e.get(this, NiTArray::m_usSize);
    if size == 0 {
        e.mem.set_u32(result.addr(), 0);
        return result;
    }
    let size = size - 1;
    e.set(this, NiTArray::m_usSize, size);
    let element = e.mem.u32(
        e.get(this, NiTArray::m_pBase)
            .wrapping_add(4 * u32::from(size)),
    );
    if element != 0 {
        add_ref(e, element);
    }
    let size = e.get(this, NiTArray::m_usSize);
    let slot = e
        .get(this, NiTArray::m_pBase)
        .wrapping_add(4 * u32::from(size));
    release_and_clear(e, slot);
    if element != 0 {
        let count = e.get(this, NiTArray::m_usESize);
        e.set(this, NiTArray::m_usESize, count.wrapping_add(0xffff));
    }
    e.mem.set_u32(result.addr(), element);
    if element != 0 {
        add_ref(e, element);
        release_ref(e, element);
    }
    result
}

// Typed from 00c21080
pub fn update(e: &mut Engine, _this: Ptr, _time: f32, data: Ptr) {
    let d = data.addr();
    e.with_stack(0x60, |e, frame| {
        let at = |x: u32| frame.addr() + x;
        let angles = e.mem.u32(d.wrapping_add(DATA_ROTATION_ANGLES));
        let axes = e.mem.u32(d.wrapping_add(DATA_ROTATION_AXES));
        e.mem.set_u32(at(0x10), angles);
        e.mem.set_u32(at(0x14), axes);
        let counter = at(0x58);
        e.mem.set_u32(counter, 0);
        if e.mem.u16(d.wrapping_add(DATA_ACTIVE)) == 0 {
            return;
        }
        loop {
            let i = u32::from(low_u16(e.mem.u32(counter)));
            let info = e
                .mem
                .u32(d.wrapping_add(DATA_INFOS))
                .wrapping_add(i * INFO_SIZE);
            let node = e.mem.u32(d.wrapping_add(DATA_PARTICLE_MESHES));
            let children = e.mem.u32(node.wrapping_add(NODE_CHILDREN));
            let mesh = e.mem.u32(children.wrapping_add(4 * i));
            let position = e
                .mem
                .u32(d.wrapping_add(DATA_VERTICES))
                .wrapping_add(12 * i);
            e.mem.set_u32(at(0x1c), info);
            copy_words(e, mesh.wrapping_add(OBJECT_TRANSLATION), position, 3);
            e.mem.set_u32(at(0x18), mesh);
            let angles = e.mem.u32(at(0x10));
            let axes = e.mem.u32(at(0x14));
            if angles != 0 && axes != 0 {
                let axis = axes.wrapping_add(12 * i);
                let z = x87_quiet_bits(e.mem.u32(axis.wrapping_add(8)));
                let y = x87_quiet_bits(e.mem.u32(axis.wrapping_add(4)));
                let x = x87_quiet_bits(e.mem.u32(axis));
                let angle = x87_quiet_bits(e.mem.u32(angles.wrapping_add(4 * i)));
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_68a0,
                    crate::extra_data::records::rotation_matrix(
                        e,
                        at(0x2c),
                        f32::from_bits(angle),
                        f32::from_bits(x),
                        f32::from_bits(y),
                        f32::from_bits(z)
                    )
                );
                copy_words(e, mesh.wrapping_add(OBJECT_ROTATION), at(0x2c), 9);
            }
            let size = x87_load32(
                e.mem
                    .u32(e.mem.u32(d.wrapping_add(DATA_SIZES)).wrapping_add(4 * i)),
            );
            let radius = x87_m32(
                e.mem
                    .u32(e.mem.u32(d.wrapping_add(DATA_RADII)).wrapping_add(4 * i)),
            );
            e.mem.set_u32(at(0x18), x87_store32(x87_mul(size, radius)));
            let magnitude = x87_store32(x87_load32(e.mem.u32(at(0x18))).abs());
            e.mem.set_u32(at(0x18), magnitude);
            let scale = x87_quiet_bits(e.mem.u32(at(0x18)));
            e.mem.set_u32(mesh.wrapping_add(OBJECT_SCALE), scale);
            let age = x87_quiet_bits(e.mem.u32(info.wrapping_add(INFO_AGE)));
            e.mem.set_u32(at(0x20), age);
            e.mem.set_u8(at(0x24), 1);
            for k in 0..4u32 {
                e.mem.set_u8(at(0x25 + k), 0);
            }
            e.vcall(mesh, AV_OBJECT_UPDATE_SLOT, &args![at(0x20), 0u32]);
            let next = e.mem.u32(counter).wrapping_add(1);
            e.mem.set_u32(counter, next);
            if low_u16(next) >= e.mem.u16(d.wrapping_add(DATA_ACTIVE)) {
                break;
            }
        }
    });
}

// Typed from 00c211c0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let s = stream.addr();
    typed_call!(
        FAMILY,
        0x00c3_1950,
        modifier_base::save_binary(e, Ptr::new(this.addr()), stream)
    );
    let array = meshes(this);
    e.with_stack(8, |e, frame| {
        let local = frame.addr();
        let argument_slot = frame.addr() + 4;
        let count = u32::from(e.get(array, NiTArray::m_usSize));
        e.mem.set_u32(argument_slot, count);
        stream_write(e, s, argument_slot, 4, local);
        let mut i = 0u32;
        while i < e.mem.u32(argument_slot) {
            let mesh = e
                .mem
                .u32(e.get(array, NiTArray::m_pBase).wrapping_add(4 * i));
            e.vcall(s, STREAM_SAVE_LINK_ID, &args![mesh]);
            i += 1;
        }
    });
}

// Typed from 00c21230
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        FAMILY,
        0x00c3_1830,
        modifier_base::is_equal(e, Ptr::new(this.addr()), Ptr::new(other.addr()))
    ) {
        return false;
    }
    let (mine, theirs) = (meshes(this), meshes(other));
    let count = e.get(mine, NiTArray::m_usSize);
    if count != e.get(theirs, NiTArray::m_usSize) {
        return false;
    }
    let mut i = 0u32;
    if count == 0 {
        return true;
    }
    loop {
        let other_count = u32::from(e.get(theirs, NiTArray::m_usSize));
        let a = e
            .mem
            .u32(e.get(mine, NiTArray::m_pBase).wrapping_add(4 * i));
        let b = if i < other_count {
            e.mem
                .u32(e.get(theirs, NiTArray::m_pBase).wrapping_add(4 * i))
        } else {
            0
        };
        if a == 0 {
            if b != 0 {
                return false;
            }
        } else if b == 0 || !e.vcall(a, IS_EQUAL_SLOT, &args![b]).bool() {
            return false;
        }
        i += 1;
        if i >= u32::from(e.get(mine, NiTArray::m_usSize)) {
            return true;
        }
    }
}

// Typed from 00c212b0
pub fn fill_pool(e: &mut Engine, this: Ptr, index: u32, mesh: Ptr) {
    let d = this.addr();
    if index >= u32::from(e.mem.u16(d.wrapping_add(DATA_POOL_COUNT))) {
        return;
    }
    let pool = e.mem.u32(
        e.mem
            .u32(d.wrapping_add(DATA_POOLS))
            .wrapping_add(4 * index),
    );
    if pool == 0 {
        return;
    }
    let mut i = 0u32;
    if e.mem.u16(pool.wrapping_add(8)) == 0 {
        return;
    }
    e.with_stack(4, |e, slot| loop {
        let clone = typed_call!(
            crate::nimain::FAMILY,
            0x00a5_d680,
            crate::nimain::object::clone_default(e, mesh)
        )
        .addr();
        e.mem.set_u32(slot.addr(), clone);
        if clone != 0 {
            add_ref(e, clone);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x004b_0310,
            crate::scene::containers::object_array_set_at(e, Ptr::new(pool), i, slot)
        );
        if clone != 0 {
            release_ref(e, clone);
        }
        i += 1;
        if i >= u32::from(e.mem.u16(pool.wrapping_add(8))) {
            break;
        }
    });
}

// Typed from 00c21340
pub fn remove_from_pool(e: &mut Engine, this: Ptr, index: u32, result: Ptr) {
    let d = this.addr();
    if index >= u32::from(e.mem.u16(d.wrapping_add(DATA_POOL_COUNT))) {
        release_and_clear(e, result.addr());
        return;
    }
    let pool = e.mem.u32(
        e.mem
            .u32(d.wrapping_add(DATA_POOLS))
            .wrapping_add(4 * index),
    );
    if pool == 0 {
        release_and_clear(e, result.addr());
        return;
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), index);
        let removed = typed_call!(FAMILY, 0x00c2_0fd0, array_pop_back(e, Ptr::new(pool), slot));
        typed_call!(
            crate::ai::FAMILY,
            0x006e_5cc0,
            crate::ai::movement::ni_pointer_assign(e, result, removed)
        );
        let temporary = e.mem.u32(slot.addr());
        if temporary != 0 {
            release_ref(e, temporary);
        }
    });
}

// Typed from 00c21400
pub fn initialize(e: &mut Engine, this: Ptr, data: Ptr, index: u32) {
    let d = data.addr();
    let particle = index & 0xffff;
    let info = e
        .mem
        .u32(d.wrapping_add(DATA_INFOS))
        .wrapping_add(particle * INFO_SIZE);
    let mut generation = e.mem.u16(info.wrapping_add(INFO_GENERATION));
    let count = e.get(meshes(this), NiTArray::m_usSize);
    if generation >= count {
        generation = count.wrapping_sub(1);
    }
    let generation = u32::from(generation);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        typed_call!(
            FAMILY,
            0x00c2_1340,
            remove_from_pool(e, data, generation, slot)
        );
        let mut mesh = e.mem.u32(slot.addr());
        if mesh == 0 {
            let source = e.mem.u32(
                e.get(meshes(this), NiTArray::m_pBase)
                    .wrapping_add(4 * generation),
            );
            let clone = typed_call!(
                crate::nimain::FAMILY,
                0x00a5_d680,
                crate::nimain::object::clone_default(e, Ptr::new(source))
            )
            .addr();
            if clone != 0 {
                mesh = clone;
                add_ref(e, clone);
            }
        }
        let flags = e.mem.u32(mesh.wrapping_add(OBJECT_FLAGS));
        e.mem.set_u32(mesh.wrapping_add(OBJECT_FLAGS), flags | 1);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_d390,
            crate::nimain::time_controller::start_animations_at_time(e, Ptr::new(mesh), 0.0f32)
        );
        let node = e.mem.u32(d.wrapping_add(DATA_PARTICLE_MESHES));
        e.vcall(node, MESHES_SET_AT_SLOT, &args![particle, mesh]);
        let system = e.mem.u32(this.addr().wrapping_add(MODIFIER_TARGET));
        e.vcall(
            mesh,
            MESH_TARGET_SLOT,
            &args![system.wrapping_add(SYSTEM_MESH_TARGET)],
        );
        release_ref(e, mesh);
    });
}

// Typed from 00c214c0
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1650,
        modifier_base::link_object(e, Ptr::new(this.addr()), stream)
    );
    let count = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3460,
        crate::nimain::stream::get_number_of_link_ids(e, stream.cast())
    );
    let array = meshes(this);
    typed_call!(
        crate::scripts::FAMILY,
        0x0060_bef0,
        crate::scripts::quest::fn_0060bef0(e, array, count)
    );
    e.with_stack(4, |e, slot| {
        for i in 0..count {
            let object = typed_call!(
                crate::nimain::FAMILY,
                0x00a6_3430,
                crate::nimain::stream::get_object_from_link_id(e, stream.cast())
            );
            e.mem.set_u32(slot.addr(), object);
            if object != 0 {
                add_ref(e, object);
            }
            typed_call!(
                crate::scene::FAMILY,
                0x004b_0310,
                crate::scene::containers::object_array_set_at(e, Ptr::new(array.addr()), i, slot)
            );
            if object != 0 {
                release_ref(e, object);
            }
        }
    });
}

// Typed from 00c21550
pub fn post_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this, stream.addr())
    );
    let system = e.mem.u32(this.addr().wrapping_add(MODIFIER_TARGET));
    let data = e.mem.u32(system.wrapping_add(SYSTEM_MODEL_DATA));
    let array = meshes(this);
    if e.mem.u32(stream.addr().wrapping_add(STREAM_VERSION)) <= VERSION_POOLS {
        let count = u32::from(e.get(array, NiTArray::m_usSize));
        typed_call!(
            FAMILY,
            0x00c3_0f90,
            mesh_data::set_num_generations(e, Ptr::new(data), count)
        );
        return;
    }
    if e.mem.u8(data.wrapping_add(DATA_FILL_POOLS_ON_LOAD)) == 0 {
        return;
    }
    let mut i = 0u32;
    while i < u32::from(e.mem.u16(data.wrapping_add(DATA_POOL_COUNT))) {
        if i < u32::from(e.get(array, NiTArray::m_usMaxSize)) {
            let mesh = e
                .mem
                .u32(e.get(array, NiTArray::m_pBase).wrapping_add(4 * i));
            if mesh != 0 {
                typed_call!(
                    FAMILY,
                    0x00c2_12b0,
                    fill_pool(e, Ptr::new(data), i, Ptr::new(mesh))
                );
            }
        }
        i += 1;
    }
}

// Typed from 00c215d0
pub fn set_mesh_at(e: &mut Engine, this: Ptr, index: u32, mesh: Ptr, result: Ptr) {
    let array = meshes(this);
    let new = mesh.addr();
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), new);
        if index < u32::from(e.get(array, NiTArray::m_usSize)) {
            let old = e
                .mem
                .u32(e.get(array, NiTArray::m_pBase).wrapping_add(4 * index));
            if old != 0 {
                add_ref(e, old);
            }
            if new != 0 {
                add_ref(e, new);
            }
            typed_call!(
                crate::scene::FAMILY,
                0x004b_0310,
                crate::scene::containers::object_array_set_at(
                    e,
                    Ptr::new(array.addr()),
                    index,
                    slot
                )
            );
            if new != 0 {
                release_ref(e, new);
            }
            let current = e.mem.u32(result.addr());
            if current != old {
                if current != 0 {
                    release_ref(e, current);
                }
                e.mem.set_u32(result.addr(), old);
                if old == 0 {
                    return;
                }
                add_ref(e, old);
            }
            if old != 0 {
                release_ref(e, old);
            }
        } else {
            if new != 0 {
                add_ref(e, new);
            }
            if index >= u32::from(e.get(array, NiTArray::m_usMaxSize)) {
                let grow = u32::from(e.get(array, NiTArray::m_usGrowBy));
                typed_call!(
                    crate::scripts::FAMILY,
                    0x0060_bef0,
                    crate::scripts::quest::fn_0060bef0(e, array, grow + index)
                );
            }
            typed_call!(
                crate::scene::FAMILY,
                0x004b_0310,
                crate::scene::containers::object_array_set_at(
                    e,
                    Ptr::new(array.addr()),
                    index,
                    slot
                )
            );
            if new != 0 {
                release_ref(e, new);
            }
            release_and_clear(e, result.addr());
        }
    });
}

// Typed from 00c21730
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let array = meshes(this);
    let elements = e.get(array, NiTArray::m_pBase);
    e.mem.set_u32(array.addr(), ARRAY_VTABLE);
    typed_call!(
        crate::garbage::FAMILY,
        0x004b_0220,
        crate::garbage::collector::fn_004b0220(e, Ptr::new(elements))
    );
    typed_call!(
        FAMILY,
        0x00c3_1750,
        modifier_base::destruct(e, Ptr::new(this.addr()))
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), OBJECT_SIZE);
    }
    this
}

// Typed from 00c21770
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, process: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1780,
        modifier_base::copy_members(e, Ptr::new(this.addr()), Ptr::new(clone.addr()), process)
    );
    let array = meshes(this);
    e.with_stack(4, |e, slot| {
        let mut i = 0u32;
        while i < u32::from(e.get(array, NiTArray::m_usSize)) {
            let mesh = e
                .mem
                .u32(e.get(array, NiTArray::m_pBase).wrapping_add(4 * i));
            if mesh != 0 {
                let copy = e.vcall(mesh, CREATE_CLONE_SLOT, &args![process]).u32();
                e.mem.set_u32(slot.addr(), 0);
                typed_call!(
                    FAMILY,
                    0x00c2_15d0,
                    set_mesh_at(e, clone, i, Ptr::new(copy), slot)
                );
                let replaced = e.mem.u32(slot.addr());
                if replaced != 0 {
                    release_ref(e, replaced);
                }
            }
            i += 1;
        }
    });
}

// Typed from 00c217f0
pub fn factory(e: &mut Engine) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    let this = Ptr::new(block);
    typed_call!(
        FAMILY,
        0x00c3_1720,
        modifier_base::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, VTABLE);
    init_meshes(e, this);
    this
}

// Typed from 00c21890
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    let clone = Ptr::new(block);
    if block != 0 {
        typed_call!(
            FAMILY,
            0x00c3_1720,
            modifier_base::construct(e, Ptr::new(block))
        );
        e.mem.set_u32(block, VTABLE);
        init_meshes(e, clone);
    }
    typed_call!(FAMILY, 0x00c2_1770, copy_members(e, this, clone, process));
    clone
}
