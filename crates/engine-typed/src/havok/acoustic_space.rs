//! `fallout shared/havok/bgsacousticspacelistener`: the acoustic space listener, its removal
//! queue map (`NiTMap<TESObjectREFR *, int>` at +0x18) and the map's base classes. Contact
//! callbacks clear or queue acoustic spaces; `Update` counts queued removals down.
//!
//! `BGSAcousticSpaceListener` (Xbox PDB) is 0x28 bytes; `bBufferRemovalOperations` is the byte at
//! +0x14 and the removal queue map starts at +0x18. The map is a `NiTMapBase`: vtable +0, hash size
//! +4, bucket table +8, count +0xC.
//!
//! **Threads.** Havok's listeners are used on the main thread: `Threads::Main`. **Floats.** None.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{typed_call, Engine};

use super::FAMILY;

/// `bBufferRemovalOperations` (Xbox PDB), a bool at +0x14.
const BUFFER_REMOVAL_OPERATIONS: u32 = 0x14;
/// Offset of `RemovalQueueMap` (`NiTMap<TESObjectREFR *,int>`, Xbox PDB).
const REMOVAL_QUEUE_MAP: u32 = 0x18;
/// `BGSAcousticSpaceListener` vtable (RTTI `.?AVBGSAcousticSpaceListener@@`).
const LISTENER_VTABLE: u32 = 0x0104_d8e8;
/// `NiTMap<TESObjectREFR *,int>` vtable (RTTI).
const REF_MAP_VTABLE: u32 = 0x0104_d948;
/// `NiTMapBase<DFALL<NiTMapItem<TESObjectREFR *,int>>,TESObjectREFR *,int>` vtable (RTTI).
const REF_MAP_BASE_VTABLE: u32 = 0x0104_d968;
/// The player character pointer (`PlayerCharacter *`) these callbacks compare against.
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;

// Typed from 0061f5a0
/// `BGSAcousticSpaceListener::_scalar_deleting_destructor_` (Xbox PDB): the destructor body and,
/// when bit 0 of `flags` is set, the object's free. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0061_f5d0, destructor_body(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0061f5d0
/// `BGSAcousticSpaceListener` destructor body: sets its vtable, destroys the removal queue map
/// and runs the base destructor (`005545f0`). The exception frame's unwind is not modelled.
pub fn destructor_body(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), LISTENER_VTABLE);
    typed_call!(
        FAMILY,
        0x0061_fae0,
        map_destructor_body(e, Ptr::new(this.addr().wrapping_add(REMOVAL_QUEUE_MAP)))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_45f0,
        crate::cell_refs::lifecycle::tesobjectcell_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 0061f630
pub fn entity_removed_callback(e: &mut Engine, _this: Ptr, entity: Ptr) {
    let reference: u32 = e.global(PLAYER_CHARACTER);
    if reference == 0 {
        return;
    }
    if (typed_call!(
        crate::game_update::FAMILY,
        0x004e_af60,
        crate::game_update::readers::third_person(e, crate::word_as(reference))
    ) != 0)
    {
        let removed = typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(entity))
        )
        .addr();
        let reference: u32 = e.global(PLAYER_CHARACTER);
        let holder = typed_call!(FAMILY, 0x0061_f6c0, holder_getter(e, Ptr::new(reference)));
        let own = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b560,
            crate::dispatch::scene::loaded_handle(e, crate::word_as(holder))
        );
        if removed == own {
            engine_core::typed_call!(
                crate::main_unit::FAMILY,
                0x0082_eb70,
                crate::main_unit::resource_management::fallout_audio_clear_acoustic_space(
                    e,
                    crate::word_as(0u32)
                )
            );
        }
    } else {
        let collidable = typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(entity))
        )
        .addr();
        let found = engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_b4e0,
            crate::env::shape::collidable_reference(e, crate::word_as(collidable))
        )
        .addr();
        if found == e.global::<u32>(PLAYER_CHARACTER) {
            engine_core::typed_call!(
                crate::main_unit::FAMILY,
                0x0082_eb70,
                crate::main_unit::resource_management::fallout_audio_clear_acoustic_space(
                    e,
                    crate::word_as(0u32)
                )
            );
        }
    }
}

// Typed from 0061f6c0
/// Reads the pointer held at `this + 0xdec` through `00559450`.
pub fn holder_getter(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr().wrapping_add(0xdec))
    )
}

/// The reference on the other side of a contact with the global reference, as both contact
/// callbacks compute it (0 when the contact is not with it).
fn contact_partner(e: &mut Engine, event: Ptr) -> u32 {
    let reference: u32 = e.global(PLAYER_CHARACTER);
    let mut partner = 0;
    if (typed_call!(
        crate::game_update::FAMILY,
        0x004e_af60,
        crate::game_update::readers::third_person(e, crate::word_as(reference))
    ) != 0)
    {
        let reference: u32 = e.global(PLAYER_CHARACTER);
        let holder = typed_call!(FAMILY, 0x0061_f6c0, holder_getter(e, Ptr::new(reference)));
        let own = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b560,
            crate::dispatch::scene::loaded_handle(e, crate::word_as(holder))
        );
        if e.mem.u32(event.addr().wrapping_add(0x48)) == own {
            let other = e.mem.u32(event.addr().wrapping_add(0x20));
            partner = engine_core::typed_call!(
                crate::env::FAMILY,
                0x0062_b4e0,
                crate::env::shape::collidable_reference(e, crate::word_as(other))
            )
            .addr();
        }
    } else {
        let first = e.mem.u32(event.addr().wrapping_add(0x48));
        let found = engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_b4e0,
            crate::env::shape::collidable_reference(e, crate::word_as(first))
        )
        .addr();
        if found == e.global::<u32>(PLAYER_CHARACTER) {
            let other = e.mem.u32(event.addr().wrapping_add(0x20));
            partner = engine_core::typed_call!(
                crate::env::FAMILY,
                0x0062_b4e0,
                crate::env::shape::collidable_reference(e, crate::word_as(other))
            )
            .addr();
        }
    }
    partner
}

// Typed from 0061f6e0
pub fn contact_point_added_callback(e: &mut Engine, this: Ptr, event: Ptr) -> bool {
    let partner = contact_partner(e, event);
    if partner == 0 {
        return false;
    }
    let cancelled = e
        .mem
        .u8(this.addr().wrapping_add(BUFFER_REMOVAL_OPERATIONS))
        != 0
        && engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0061_f890,
            cancel_removal(e, this, Ptr::new(partner), false)
        ) != 0;
    if !cancelled {
        let key = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, partner));
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0082_eae0,
            crate::main_unit::resource_management::set_audio_space(e, crate::word_as(key))
        );
    }
    true
}

// Typed from 0061f7b0
pub fn contact_point_removed_callback(e: &mut Engine, this: Ptr, event: Ptr) -> bool {
    let partner = contact_partner(e, event);
    if partner != 0 {
        if e.mem
            .u8(this.addr().wrapping_add(BUFFER_REMOVAL_OPERATIONS))
            != 0
        {
            typed_call!(
                FAMILY,
                0x0061_f870,
                queue_removal(e, this, Ptr::new(partner))
            );
        } else {
            let key = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, partner));
            engine_core::typed_call!(
                crate::main_unit::FAMILY,
                0x0082_eb70,
                crate::main_unit::resource_management::fallout_audio_clear_acoustic_space(
                    e,
                    crate::word_as(key)
                )
            );
        }
    }
    false
}

// Typed from 0061f870
/// Queues a reference in the removal map with a count of 5.
pub fn queue_removal(e: &mut Engine, this: Ptr, reference: Ptr) {
    typed_call!(
        crate::save::FAMILY,
        0x0084_4700,
        crate::save::refs::set_at(
            e,
            crate::word_as(this.addr().wrapping_add(REMOVAL_QUEUE_MAP)),
            crate::word_as(reference),
            5u32
        )
    );
}

// Typed from 0061f890
pub fn cancel_removal(e: &mut Engine, this: Ptr, reference: Ptr, clear: bool) -> u8 {
    let removed = u8::from(typed_call!(
        crate::ai::FAMILY,
        0x0040_5430,
        crate::ai::combat_threat_map::remove_at(
            e,
            crate::word_as(this.addr().wrapping_add(REMOVAL_QUEUE_MAP)),
            crate::word_as(reference)
        )
    ));
    if removed != 0 && clear {
        let key = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0082_eb70,
            crate::main_unit::resource_management::fallout_audio_clear_acoustic_space(
                e,
                crate::word_as(key)
            )
        );
    }
    removed
}

// Typed from 0061f8e0
pub fn flush_removals(e: &mut Engine, this: Ptr, _unused: u32) {
    let map = this.addr().wrapping_add(REMOVAL_QUEUE_MAP);
    e.with_stack(12, |e, locals| {
        let position = locals.addr();
        let key = position.wrapping_add(4);
        let value = position.wrapping_add(8);
        let first = typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(map))
        );
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            typed_call!(
                crate::pathing::FAMILY,
                0x006b_7f20,
                crate::pathing::navmesh_info_map::map_step(
                    e,
                    crate::word_as(map),
                    crate::word_as(position),
                    crate::word_as(key),
                    crate::word_as(value)
                )
            );
            let audio_key = typed_call!(
                leaf::FAMILY,
                0x007a_f430,
                leaf::word_at_20(e, e.mem.u32(key))
            );
            engine_core::typed_call!(
                crate::main_unit::FAMILY,
                0x0082_eb70,
                crate::main_unit::resource_management::fallout_audio_clear_acoustic_space(
                    e,
                    crate::word_as(audio_key)
                )
            );
        }
    });
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(map))
    );
}

// Typed from 0061f940
pub fn update(e: &mut Engine, this: Ptr, _unused: u32) {
    let map = this.addr().wrapping_add(REMOVAL_QUEUE_MAP);
    e.with_stack(24, |e, locals| {
        let position = locals.addr();
        let key = position.wrapping_add(4);
        let value = position.wrapping_add(8);
        let first = typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(map))
        );
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            typed_call!(
                crate::pathing::FAMILY,
                0x006b_7f20,
                crate::pathing::navmesh_info_map::map_step(
                    e,
                    crate::word_as(map),
                    crate::word_as(position),
                    crate::word_as(key),
                    crate::word_as(value)
                )
            );
            let count = e.mem.u32(value).wrapping_sub(1);
            e.mem.set_u32(value, count);
            typed_call!(
                crate::save::FAMILY,
                0x0084_4700,
                crate::save::refs::set_at(
                    e,
                    crate::word_as(map),
                    crate::word_as(e.mem.u32(key)),
                    crate::word_as(count)
                )
            );
        }
        let scan = position.wrapping_add(12);
        let scan_key = position.wrapping_add(16);
        let scan_value = position.wrapping_add(20);
        let mut again = true;
        while again {
            again = false;
            let first = typed_call!(
                crate::scene::FAMILY,
                0x004b_9ba0,
                crate::scene::maths::map_first(e, crate::word_as(map))
            );
            e.mem.set_u32(scan, first);
            while e.mem.u32(scan) != 0 {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006b_7f20,
                    crate::pathing::navmesh_info_map::map_step(
                        e,
                        crate::word_as(map),
                        crate::word_as(scan),
                        crate::word_as(scan_key),
                        crate::word_as(scan_value)
                    )
                );
                if e.mem.u32(scan_value) == 0 {
                    let reference = e.mem.u32(scan_key);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0040_5430,
                        crate::ai::combat_threat_map::remove_at(
                            e,
                            crate::word_as(map),
                            crate::word_as(reference)
                        )
                    );
                    let reference = e.mem.u32(scan_key);
                    let audio_key =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                    engine_core::typed_call!(
                        crate::main_unit::FAMILY,
                        0x0082_eb70,
                        crate::main_unit::resource_management::fallout_audio_clear_acoustic_space(
                            e,
                            crate::word_as(audio_key)
                        )
                    );
                    again = true;
                    break;
                }
            }
        }
    });
}

// Typed from 0061fa10
pub fn map_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    typed_call!(FAMILY, 0x0061_fa70, map_base_construct(e, this, hash_size));
    e.mem.set_u32(this.addr(), REF_MAP_VTABLE);
    this
}

// Typed from 0061fa40
/// `NiTMap<TESObjectREFR *,int>::_scalar_deleting_destructor_` (Xbox PDB): the map's destructor
/// body and, when bit 0 of `flags` is set, the object's free. Answers `this`.
pub fn map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0061_fae0, map_destructor_body(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0061fa70
pub fn map_base_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    e.mem.set_u32(this.addr(), REF_MAP_BASE_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(4), hash_size);
    e.mem.set_u32(this.addr().wrapping_add(0xc), 0);
    let bytes = e.mem.u32(this.addr().wrapping_add(4)) << 2;
    let table = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(bytes))
    ))
    .u32();
    e.mem.set_u32(this.addr().wrapping_add(8), table);
    // The size and the table are both reloaded after the allocation.
    let clear_bytes = e.mem.u32(this.addr().wrapping_add(4)) << 2;
    let table = e.mem.u32(this.addr().wrapping_add(8));
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(table),
            crate::word_as(0u32),
            crate::word_as(clear_bytes)
        )
    );
    this
}

// Typed from 0061fae0
/// `NiTMap<TESObjectREFR *,int>` destructor body: `RemoveAll`, then the base destructor. The
/// exception frame's unwind is not modelled.
pub fn map_destructor_body(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), REF_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    typed_call!(FAMILY, 0x0061_fb40, map_base_destructor_body(e, this));
}

// Typed from 0061fb40
pub fn map_base_destructor_body(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), REF_MAP_BASE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(
            e,
            crate::word_as(e.mem.u32(this.addr().wrapping_add(8)))
        )
    );
}

// Typed from 0061fb70
/// `NiTMapBase<DFALL<NiTMapItem<TESObjectREFR *,int>>,TESObjectREFR *,int>::_scalar_deleting_destructor_`
/// (Xbox PDB): the base destructor body and, when bit 0 of `flags` is set, the object's free.
/// Answers `this`.
pub fn map_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0061_fb40, map_base_destructor_body(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}
