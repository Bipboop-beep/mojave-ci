//! `NiPSysColliderManager` methods: lifecycle, update loop, cloning, streaming, equality and
//! viewer strings (`gamebryo-042`: 13 functions).

use super::shared::{push_viewer_class_name, same_optional_object};
use super::{modifier_base, FAMILY};
use crate::nimain::helpers::{assign_ref_counted, ni_new, ni_sized_delete, release_ref};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `NiPSysColliderManager` vtable, size, RTTI record and field offsets.
const VTABLE: u32 = 0x010c_008c;
const OBJECT_SIZE: u32 = 0x1c;
const RTTI: u32 = 0x0120_2780;
const TARGET: u32 = 0x10;
const COLLIDERS: u32 = 0x18;

/// `NiParticleSystem` and `NiPSysData` offsets.
const SYSTEM_START_TIME: u32 = 0xd4;
const DATA_ACTIVE: u32 = 0x50;
const DATA_INFOS: u32 = 0x70;
const INFO_SIZE: u32 = 0x1c;
const INFO_LAST_UPDATE: u32 = 0x14;

/// Vtable slots.
const STREAM_SAVE_LINK_ID_SLOT: u32 = 0x30;
const CREATE_CLONE_SLOT: u32 = 0x48;
const REGISTER_STREAMABLES_SLOT: u32 = 0x54;
const GET_VIEWER_STRINGS_SLOT: u32 = 0x60;
const PROCESS_CLONE_SLOT: u32 = 0x68;
const COLLIDER_RESOLVE_SLOT: u32 = 0x8c;
const COLLIDER_UPDATE_SLOT: u32 = 0x90;
const COLLIDER_SET_RESOLVE_CONSTANTS_SLOT: u32 = 0x94;

fn construct_collider_manager(e: &mut Engine, block: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x00c3_1720,
        modifier_base::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, VTABLE);
    e.mem.set_u32(block.wrapping_add(COLLIDERS), 0);
    Ptr::new(block)
}

// Typed from 00c2d540
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c2cf90
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_18b0,
        modifier_base::load_binary(e, this.cast(), stream)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_45b0,
        crate::nimain::stream::read_link_id(e, stream.cast())
    );
}

// Typed from 00c2d300
pub fn update(e: &mut Engine, this: Ptr, time: f32, data: Ptr) {
    let base = this.addr();
    let data_addr = data.addr();
    let colliders = e.mem.u32(base.wrapping_add(COLLIDERS));
    if colliders != 0 && e.mem.u16(data_addr.wrapping_add(DATA_ACTIVE)) != 0 {
        e.vcall(colliders, COLLIDER_SET_RESOLVE_CONSTANTS_SLOT, &args![]);
    }
    let time = x87_quiet_bits(time.to_bits());
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let mut index: u16 = 0;
        while index < e.mem.u16(data_addr.wrapping_add(DATA_ACTIVE)) {
            let system = e.mem.u32(base.wrapping_add(TARGET));
            let start = x87_quiet_bits(e.mem.u32(system.wrapping_add(SYSTEM_START_TIME)));
            let colliders = e.mem.u32(base.wrapping_add(COLLIDERS));
            e.mem.set_u32(slot, time);
            let mut hit = 0;
            if colliders != 0 {
                hit = e
                    .vcall(
                        colliders,
                        COLLIDER_RESOLVE_SLOT,
                        &args![start, slot, data_addr, u32::from(index)],
                    )
                    .u32();
                if hit != 0 {
                    e.vcall(
                        hit,
                        COLLIDER_UPDATE_SLOT,
                        &args![time, data_addr, u32::from(index)],
                    );
                }
            }
            if hit == 0 {
                e.mem.set_u32(slot, start);
            }
            let info = e
                .mem
                .u32(data_addr.wrapping_add(DATA_INFOS))
                .wrapping_add(u32::from(index) * INFO_SIZE);
            let collision = x87_quiet_bits(e.mem.u32(slot));
            e.mem
                .set_u32(info.wrapping_add(INFO_LAST_UPDATE), collision);
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 00c2d3b0
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, process: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1780,
        modifier_base::copy_members(e, this.cast(), clone.cast(), process)
    );
    let colliders = e.mem.u32(this.addr().wrapping_add(COLLIDERS));
    if colliders == 0 {
        return;
    }
    let copy = e.vcall(colliders, CREATE_CLONE_SLOT, &args![process]).u32();
    assign_ref_counted(e, clone.addr().wrapping_add(COLLIDERS), copy);
}

// Typed from 00c2d410
pub fn process_clone(e: &mut Engine, this: Ptr, process: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_17e0,
        modifier_base::process_clone(e, this.cast(), process)
    );
    let colliders = e.mem.u32(this.addr().wrapping_add(COLLIDERS));
    if colliders != 0 {
        e.vcall(colliders, PROCESS_CLONE_SLOT, &args![process]);
    }
}

// Typed from 00c2d440
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1650,
        modifier_base::link_object(e, this.cast(), stream)
    );
    let object = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3430,
        crate::nimain::stream::get_object_from_link_id(e, stream.cast())
    );
    assign_ref_counted(e, this.addr().wrapping_add(COLLIDERS), object);
}

// Typed from 00c2d4a0
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !typed_call!(
        FAMILY,
        0x00c3_1670,
        modifier_base::register_streamables(e, this.cast(), stream)
    ) {
        return false;
    }
    let colliders = e.mem.u32(this.addr().wrapping_add(COLLIDERS));
    if colliders != 0 {
        e.vcall(colliders, REGISTER_STREAMABLES_SLOT, &args![stream]);
    }
    true
}

// Typed from 00c2d4d0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1950,
        modifier_base::save_binary(e, this.cast(), stream)
    );
    let colliders = e.mem.u32(this.addr().wrapping_add(COLLIDERS));
    e.vcall(stream.addr(), STREAM_SAVE_LINK_ID_SLOT, &args![colliders]);
}

// Typed from 00c2d4f0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        FAMILY,
        0x00c3_1830,
        modifier_base::is_equal(e, this.cast(), other.cast())
    ) {
        return false;
    }
    same_optional_object(
        e,
        e.mem.u32(this.addr().wrapping_add(COLLIDERS)),
        e.mem.u32(other.addr().wrapping_add(COLLIDERS)),
    )
}

// Typed from 00c2d550
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    let clone = if block == 0 {
        Ptr::NULL
    } else {
        construct_collider_manager(e, block)
    };
    typed_call!(FAMILY, 0x00c2_d3b0, copy_members(e, this, clone, process));
    clone
}

// Typed from 00c2d5b0
pub fn factory(e: &mut Engine) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    construct_collider_manager(e, block)
}

// Typed from 00c2d5e0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let colliders = e.mem.u32(this.addr().wrapping_add(COLLIDERS));
    if colliders != 0 {
        release_ref(e, colliders);
    }
    typed_call!(FAMILY, 0x00c3_1750, modifier_base::destruct(e, this.cast()));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), OBJECT_SIZE);
    }
    this
}

// Typed from 00c2d630
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_19e0,
        modifier_base::get_viewer_strings(e, this.cast(), strings)
    );
    push_viewer_class_name(e, strings, RTTI);
    let colliders = e.mem.u32(this.addr().wrapping_add(COLLIDERS));
    e.vcall(colliders, GET_VIEWER_STRINGS_SLOT, &args![strings]);
}
