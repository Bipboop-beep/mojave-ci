//! `BGSSaveLoadChangesMap` (`fallout_misc/bgssaveloadchangesmap.rs`): the changed-form map a
//! save walks - its destructor chain, the record it stores per form, and the pointer-map base it
//! derives from.
//!
//! Each function keeps the translation's body and call structure: a callee the translation calls
//! plainly is called plainly here too, the rest by address with `e.call`, and the leaf family's
//! short helpers with `typed_call!`. Integer and pointer work only: every function is exact.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{typed_call, Engine};

// Typed from 00845580
/// `BGSSaveLoadChangesMap::_scalar_deleting_destructor_` (Xbox PDB): the destructor `008455b0`,
/// then `operator delete` on `this` when bit 0 of `flags` is set. Answers `this`.
pub fn changes_map_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(crate::save::FAMILY, 0x0084_55b0, fn_008455b0(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 008455b0
/// Changes-map destructor; the decompiler's MFC name is a false library match. Installs its
/// vtable, deletes the records and destroys the base map.
pub fn fn_008455b0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0107_ed68);
    engine_core::typed_call!(crate::save::FAMILY, 0x0084_5610, fn_00845610(e, this));
    engine_core::typed_call!(crate::save::FAMILY, 0x0084_5c00, fn_00845c00(e, this));
}

// Typed from 00845610
/// Delete each nonnull change record before clearing the map's nodes.
pub fn fn_00845610(e: &mut Engine, this: Ptr) {
    e.with_stack(12, |e, temporary| {
        let cursor = typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(this))
        );
        e.mem.set_u32(temporary.addr(), cursor);
        while e.mem.u32(temporary.addr()) != 0 {
            e.mem.set_u32(temporary.addr() + 4, 0);
            e.mem.set_u32(temporary.addr() + 8, 0);
            typed_call!(
                crate::pathing::FAMILY,
                0x006b_7f20,
                crate::pathing::navmesh_info_map::map_step(
                    e,
                    crate::word_as(this),
                    crate::word_as(temporary),
                    crate::word_as(temporary.addr() + 4),
                    crate::word_as(temporary.addr() + 8)
                )
            );
            let record = e.mem.u32(temporary.addr() + 8);
            if record != 0 {
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0084_5690,
                    fn_00845690(e, Ptr::new(record), 1)
                );
            }
        }
    });
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
}

// Typed from 00845690
/// Delete the eight-byte change record, optionally releasing its storage.
pub fn fn_00845690(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(crate::save::FAMILY, 0x0084_56c0, fn_008456c0(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 008456c0
/// Destroy `BGSFormChanges::UnloadedFormBuffer` (Xbox PDB).
pub fn fn_008456c0(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::interface::FAMILY,
        0x0070_2220,
        crate::interface::interface_ranges::fn_00702220(
            e,
            crate::word_as(this.addr().wrapping_add(4))
        )
    );
}

// Typed from 008456e0
/// Copy the record's change flags into the caller-provided result word.
pub fn fn_008456e0(e: &mut Engine, this: Ptr, result: Ptr, key: u32) -> Ptr {
    let record = typed_call!(
        crate::ai::FAMILY,
        0x009a_4250,
        crate::ai::movement::target_attacker_array(e, crate::word_as(this), crate::word_as(key))
    );
    if record == 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(e, crate::word_as(result), 0u32)
        );
    } else {
        let value = e.mem.u32(record);
        e.mem.set_u32(result.addr(), value);
    }
    result
}

// Typed from 00845720
/// Test the supplied flags against a found change record; returns AL.
pub fn fn_00845720(e: &mut Engine, this: Ptr, key: u32, flags: u32) -> u8 {
    let record = typed_call!(
        crate::ai::FAMILY,
        0x009a_4250,
        crate::ai::movement::target_attacker_array(e, crate::word_as(this), crate::word_as(key))
    );
    if record == 0 {
        return 0;
    }
    e.with_stack(4, |e, argument| {
        e.mem.set_u32(argument.addr(), flags);
        let value = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, argument));
        crate::crt::low_byte(u32::from(typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(e, crate::word_as(record), crate::word_as(value))
        )))
    })
}

// Typed from 00845760
/// Copy the record's unloaded-buffer word into the explicit result.
pub fn fn_00845760(e: &mut Engine, this: Ptr, result: Ptr, key: u32) -> Ptr {
    let record = typed_call!(
        crate::ai::FAMILY,
        0x009a_4250,
        crate::ai::movement::target_attacker_array(e, crate::word_as(this), crate::word_as(key))
    );
    if record == 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(e, crate::word_as(result), 0u32)
        );
    } else {
        let value = e.mem.u32(record.wrapping_add(4));
        e.mem.set_u32(result.addr(), value);
    }
    result
}

/// Allocates an eight-byte change record (`00401000`, then `00845880`), and enters it in the map
/// under `key` (`00844700`).
fn new_change_record(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let allocation = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 8u32)
    )
    .addr();
    let record = if allocation == 0 {
        0
    } else {
        typed_call!(
            crate::save::FAMILY,
            0x0084_5880,
            crate::save::changes_map::fn_00845880(e, crate::word_as(allocation))
        )
        .addr()
    };
    typed_call!(
        crate::save::FAMILY,
        0x0084_4700,
        crate::save::refs::set_at(
            e,
            crate::word_as(this),
            crate::word_as(key),
            crate::word_as(record)
        )
    );
    record
}

// Typed from 008458b0
/// Replace a record's flags, creating a record when absent.
pub fn fn_008458b0(e: &mut Engine, this: Ptr, key: u32, flags: u32) {
    let mut record = typed_call!(
        crate::ai::FAMILY,
        0x009a_4250,
        crate::ai::movement::target_attacker_array(e, crate::word_as(this), crate::word_as(key))
    );
    if record == 0 {
        record = new_change_record(e, this, key);
    }
    e.with_stack(4, |e, argument| {
        e.mem.set_u32(argument.addr(), flags);
        let value = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, argument));
        typed_call!(
            crate::save::FAMILY,
            0x0053_7e90,
            crate::save::unloaded_form_buffer::bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(
                e,
                crate::word_as(record),
                crate::word_as(value)
            )
        );
    });
}

// Typed from 00845960
pub fn fn_00845960(e: &mut Engine, this: Ptr, key: u32, flags: u32, buffer: u32) {
    let mut record = typed_call!(
        crate::ai::FAMILY,
        0x009a_4250,
        crate::ai::movement::target_attacker_array(e, crate::word_as(this), crate::word_as(key))
    );
    if record == 0 {
        record = new_change_record(e, this, key);
    }
    e.with_stack(4, |e, argument| {
        e.mem.set_u32(argument.addr(), flags);
        let value = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, argument));
        typed_call!(
            crate::save::FAMILY,
            0x0053_7e90,
            crate::save::unloaded_form_buffer::bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(
                e,
                crate::word_as(record),
                crate::word_as(value)
            )
        );
    });
    e.mem.set_u32(record.wrapping_add(4), buffer);
}

// Typed from 00845880
/// Construct the two embedded words of `BGSFormChanges` (Xbox PDB).
pub fn fn_00845880(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::forms::FAMILY,
        0x0044_dee0,
        crate::forms::fields::construct_zero_word(e, crate::word_as(this))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0044_dee0,
        crate::forms::fields::construct_zero_word(e, crate::word_as(this.addr().wrapping_add(4)))
    );
    this
}

// Typed from 00845a20
/// `BGSSaveLoadChangesMap::RemoveChanges` (Xbox PDB): deletes the record when present and removes
/// its key, answering whether it was there.
pub fn remove_changes(e: &mut Engine, this: Ptr, key: u32) -> bool {
    let record = typed_call!(
        crate::ai::FAMILY,
        0x009a_4250,
        crate::ai::movement::target_attacker_array(e, crate::word_as(this), crate::word_as(key))
    );
    if record == 0 {
        return false;
    }
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_5690,
        fn_00845690(e, Ptr::new(record), 1)
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0040_5430,
        crate::ai::combat_threat_map::remove_at(e, crate::word_as(this), crate::word_as(key))
    );
    true
}

// Typed from 00845a80
pub fn fn_00845a80(e: &mut Engine, this: Ptr, key: u32, flags: u32) -> bool {
    let record = typed_call!(
        crate::ai::FAMILY,
        0x009a_4250,
        crate::ai::movement::target_attacker_array(e, crate::word_as(this), crate::word_as(key))
    );
    if record != 0
        && typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, record.wrapping_add(4))
        ) == 0
    {
        e.with_stack(4, |e, argument| {
            e.mem.set_u32(argument.addr(), flags);
            let value = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, argument));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_2210,
                crate::cell_refs::methods::bgs_change_flags_clear(
                    e,
                    crate::word_as(record),
                    crate::word_as(value)
                )
            );
        });
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, record)) != 0 {
            return false;
        }
        let manager = e.mem.u32(0x011c_3f2c);
        if typed_call!(
            crate::save::FAMILY,
            0x0046_9860,
            crate::save::refs::is_created_id(e, crate::word_as(manager), crate::word_as(key))
        ) {
            return false;
        }
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_5690,
            fn_00845690(e, Ptr::new(record), 1)
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0040_5430,
            crate::ai::combat_threat_map::remove_at(e, crate::word_as(this), crate::word_as(key))
        );
    }
    true
}

// Typed from 00845550
pub fn construct_changes_map(e: &mut Engine, this: Ptr) -> Ptr {
    use engine_core::extend::jip_patches;
    const BUCKETS: u32 = 0x13af;
    const BUCKET_OVERRIDE: u32 = 0x0084_5558;
    const VTABLE: u32 = 0x0107_ed68;
    let buckets = if e.jip_patches() & jip_patches::FIXES != 0 {
        e.site(BUCKET_OVERRIDE, &[]).unwrap_or(BUCKETS)
    } else {
        BUCKETS
    };
    typed_call!(super::FAMILY, 0x0084_5b30, fn_00845b30(e, this, buckets));
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 00845b30
/// Construct the pointer-map specialization and install its vtable.
pub fn fn_00845b30(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_5b90,
        fn_00845b90(e, this, buckets)
    );
    e.mem.set_u32(this.addr(), 0x0107_ed88);
    this
}

// Typed from 00845b60
pub fn pointer_map_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(crate::save::FAMILY, 0x0084_5c00, fn_00845c00(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00845b90
/// Initialize the map base and zero the freshly allocated bucket array.
pub fn fn_00845b90(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, 0x0107_eda8);
    e.mem.set_u32(t.wrapping_add(4), buckets);
    e.mem.set_u32(t.wrapping_add(0xc), 0);
    let size = e.mem.u32(t.wrapping_add(4)).wrapping_shl(2);
    let table = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(size))
    ))
    .u32();
    e.mem.set_u32(t.wrapping_add(8), table);
    let size = e.mem.u32(t.wrapping_add(4)).wrapping_shl(2);
    let table = e.mem.u32(t.wrapping_add(8));
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(table),
            crate::word_as(0u32),
            crate::word_as(size)
        )
    );
    this
}

// Typed from 00845c00
/// Pointer-map destructor, including both normal-path clear calls.
pub fn fn_00845c00(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0107_ed88);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(crate::save::FAMILY, 0x0084_5c60, fn_00845c60(e, this));
}

// Typed from 00845c60
pub fn fn_00845c60(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0107_eda8);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let table = e.mem.u32(this.addr().wrapping_add(8));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(table))
    );
}

// Typed from 00845c90
/// `NiTMapBase<NiTPointerAllocator<unsigned int>, unsigned int, BGSFormChanges*>::_scalar_deleting_destructor_`
/// (Xbox PDB): the base destructor, then `operator delete` on `this` when bit 0 of `flags` is set.
pub fn map_base_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(crate::save::FAMILY, 0x0084_5c60, fn_00845c60(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}
