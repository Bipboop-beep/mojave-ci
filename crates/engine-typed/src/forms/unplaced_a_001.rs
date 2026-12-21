//! Native conversions for batch `unplaced-a-001` (`run_004019b0`): the hardcore need stage forms
//! (`BGSHungerStage` and `BGSSleepDeprevationStage`), their global sorted stage arrays, and the
//! `AlchemyItem` constructor and flag helpers.
//!
//! **Threads and floats.** Part of the `forms` family (`Threads::Both`). Only `00402030` and
//! `00402760` touch the x87 stack, loading an unsigned 32-bit threshold via `FILD qword` and a
//! single-precision argument via `FLD dword` for a single `FCOMPP` comparison; both conversions are
//! exact in `f64` under every x87 precision and rounding mode.

use super::{
    component_parts, components, lifecycle, object, operations, plugin_loading, records, tesform,
    FAMILY,
};
use crate::{ai, crt, dispatch, magic, main_unit, pathing, scripts};
use engine_core::x87::x87_load32;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// Global count and heap array pair backing a sorted hardcore stage table.
#[derive(Clone, Copy)]
struct StageTable {
    count: u32,
    array: u32,
}

const HUNGER_TABLE: StageTable = StageTable {
    count: 0x011c_3198,
    array: 0x011c_319c,
};
const SLEEP_TABLE: StageTable = StageTable {
    count: 0x011c_31b0,
    array: 0x011c_31b4,
};

const SET_FORM_TYPE: u32 = 0x004f_15a0;

const RTTI_TES_FORM: u32 = 0x0118_3028;
const RTTI_SPELL_ITEM: u32 = 0x0118_3060;
const RTTI_HUNGER_STAGE: u32 = 0x0118_307c;
const RTTI_SLEEP_STAGE: u32 = 0x0118_30a0;

const VTABLE_HUNGER_STAGE: u32 = 0x0101_15b4;
const VTABLE_SLEEP_STAGE: u32 = 0x0101_16fc;

const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_OBND: u32 = 0x444e_424f;

// Typed from 004019f0
/// Initializes the embedded two-word stage payload (`thiscall`) by zeroing both words via
/// `00843170`, returning `this`.
pub fn stage_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        main_unit::FAMILY,
        0x0084_3170,
        main_unit::lifecycle::bgsreconstructformsinallfilesmap_clear_field_4(e, this)
    );
    this
}

// Typed from 00401a10
/// Constructs a `BGSHungerStage` form (`thiscall`): base `TESForm`, vtable `010115b4`, stage data
/// at `+0x18`, form type `0x77`, and initial data reset.
pub fn hunger_stage_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x0048_3370, tesform::construct(e, base));
    e.mem.set_u32(base, VTABLE_HUNGER_STAGE);
    typed_call!(
        FAMILY,
        0x0040_19f0,
        stage_data_construct(e, Ptr::new(base.wrapping_add(0x18)))
    );
    e.call(SET_FORM_TYPE, &args![this, 0x77u32]);
    typed_call!(FAMILY, 0x0040_1b20, stage_initialize_data(e, this));
    this
}

// Typed from 00401a90
/// Scalar deleting destructor for `BGSHungerStage` (`thiscall`): runs `00401ac0`, then frees
/// `this` through `operator delete` when bit 0 of `flags` is set.
pub fn hunger_stage_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0040_1ac0, hunger_stage_destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00401ac0
/// Destroys a `BGSHungerStage` (`thiscall`): restores vtable `010115b4`, unregisters it via
/// `00401b40`, and runs `TESForm::~TESForm`.
pub fn hunger_stage_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_HUNGER_STAGE);
    typed_call!(FAMILY, 0x0040_1b40, hunger_stage_clear_data(e, this));
    typed_call!(FAMILY, 0x0048_3630, tesform::destructor(e, this.addr()));
}

// Typed from 00401b20
/// `InitializeData` virtual slot shared by hunger and sleep stages (`thiscall`): fetches the
/// embedded stage data at `+0x18` (`00500940`) and zeroes both words (`00843170`).
pub fn stage_initialize_data(e: &mut Engine, this: Ptr) {
    let data = typed_call!(scripts::FAMILY, 0x0050_0940, scripts::run::plus_18(e, this));
    typed_call!(
        main_unit::FAMILY,
        0x0084_3170,
        main_unit::lifecycle::bgsreconstructformsinallfilesmap_clear_field_4(e, Ptr::new(data))
    );
}

// Typed from 00401b40
/// `BGSHungerStage::ClearData` (`thiscall`): removes `this` from the global hunger stage array.
pub fn hunger_stage_clear_data(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0040_1f20, hunger_stage_remove(e, this));
}

/// Shared `InitItem` implementation for hunger and sleep stages: resolves the spell form id at
/// `+0x1c` through the owning file and `SpellItem` dynamic cast, marks form flag 8, and inserts
/// the stage into its global table.
fn stage_init_item(e: &mut Engine, this: Ptr, insert_addr: u32) {
    if typed_call!(
        dispatch::FAMILY,
        0x0040_13e0,
        dispatch::form_words::flag_8(e, this)
    ) {
        return;
    }
    e.with_stack(4, |e, id_slot| {
        let id = typed_call!(
            pathing::FAMILY,
            0x0044_1110,
            pathing::location::world_space(e, crate::word_as(this))
        );
        e.mem.set_u32(id_slot.addr(), id);
        if id != 0 {
            let file = typed_call!(FAMILY, 0x0048_4e60, tesform::get_file(e, this.addr(), -1));
            typed_call!(
                FAMILY,
                0x0048_5d50,
                tesform::add_compile_index(e, id_slot.addr(), file)
            );
            let resolved_id = e.mem.u32(id_slot.addr());
            let form = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, resolved_id));
            let spell = typed_call!(
                crt::FAMILY,
                0x00ec_43fb,
                crt::rtti::rt_dyn_cast(e, form, 0u32, RTTI_TES_FORM, RTTI_SPELL_ITEM, 0u32)
            );
            typed_call!(
                FAMILY,
                0x0050_f9a0,
                object::set_previous(e, this.addr(), spell)
            );
        }
    });
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        tesform::set_flag_8(e, this.addr(), true)
    );
    if insert_addr == 0x0040_1e20 {
        typed_call!(FAMILY, 0x0040_1e20, hunger_stage_insert(e, this));
    } else {
        typed_call!(FAMILY, 0x0040_2550, sleep_stage_insert(e, this));
    }
}

// Typed from 00401b60
/// `BGSHungerStage::InitItem` (`thiscall`): resolves the stage's spell pointer on first init,
/// sets form flag 8, and inserts `this` into the global hunger table.
pub fn hunger_stage_init_item(e: &mut Engine, this: Ptr) {
    stage_init_item(e, this, 0x0040_1e20);
}

/// Shared `Copy` body for hunger and sleep stages.
fn stage_copy(e: &mut Engine, this: Ptr, source: Ptr, target_rtti: u32) {
    let other = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, source.addr(), 0u32, RTTI_TES_FORM, target_rtti, 0u32)
    );
    if other == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, this.addr(), other)
    );
    let src_data = typed_call!(
        scripts::FAMILY,
        0x0050_0940,
        scripts::run::plus_18(e, Ptr::new(other))
    );
    let dst_data = typed_call!(scripts::FAMILY, 0x0050_0940, scripts::run::plus_18(e, this));
    typed_call!(
        crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(e, Ptr::new(dst_data), Ptr::new(src_data), 8u32)
    );
}

// Typed from 00401bf0
/// `BGSHungerStage::Copy` (`thiscall`): dynamic-casts `source` to `BGSHungerStage` and copies
/// base components plus the 8-byte stage payload.
pub fn hunger_stage_copy(e: &mut Engine, this: Ptr, source: Ptr) {
    stage_copy(e, this, source, RTTI_HUNGER_STAGE);
}

/// Shared `Compare` body for hunger and sleep stages (returns `true` when different).
fn stage_compare(e: &mut Engine, this: Ptr, other: Ptr, target_rtti: u32) -> bool {
    let casted = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, other.addr(), 0u32, RTTI_TES_FORM, target_rtti, 0u32)
    );
    if casted == 0 {
        return true;
    }
    if typed_call!(
        FAMILY,
        0x0048_5270,
        tesform::compare_all_components(e, this.addr(), casted)
    ) != 0
    {
        return true;
    }
    let rhs = typed_call!(
        scripts::FAMILY,
        0x0050_0940,
        scripts::run::plus_18(e, Ptr::new(casted))
    );
    let lhs = typed_call!(scripts::FAMILY, 0x0050_0940, scripts::run::plus_18(e, this));
    typed_call!(
        crt::FAMILY,
        0x00ec_4835,
        crt::mem::memcmp(e, lhs, rhs, 8u32)
    ) != 0
}

// Typed from 00401c50
/// `BGSHungerStage::Compare` (`thiscall`): returns `true` if `other` is not a `BGSHungerStage`,
/// its components differ, or its 8-byte stage payload differs.
pub fn hunger_stage_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    stage_compare(e, this, other, RTTI_HUNGER_STAGE)
}

/// Shared `Load` body for hunger (`0x77`) and sleep (`0x78`) stages.
fn stage_load(e: &mut Engine, this: Ptr, file: Ptr, expected_type: u8) -> bool {
    let form_type = typed_call!(
        FAMILY,
        0x0047_2660,
        operations::tes_file_get_tes_form(e, file)
    );
    if form_type.to_le_bytes()[0] != expected_type {
        return false;
    }
    let base = this.addr();
    e.vcall(base, 0x18, &args![]);
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, base, file.addr())
    );
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, base, false));
    loop {
        let chunk = typed_call!(
            FAMILY,
            0x0047_26b0,
            operations::tes_file_get_tes_chunk(e, file)
        );
        if chunk == 0 {
            break;
        }
        match chunk {
            CHUNK_DATA => {
                let data =
                    typed_call!(scripts::FAMILY, 0x0050_0940, scripts::run::plus_18(e, this));
                typed_call!(
                    FAMILY,
                    0x0048_61f0,
                    tesform::load_data(e, base, file.addr(), data, 8u16)
                );
            }
            CHUNK_EDID => {
                let size = typed_call!(
                    FAMILY,
                    0x0040_1660,
                    records::get_tes_file_m_actual_chunk_size(e, file)
                );
                e.with_stack(size, |e, buf| {
                    typed_call!(
                        FAMILY,
                        0x0047_2890,
                        plugin_loading::read_sized_chunk(e, crate::word_as(file), buf, 0x200u32)
                    );
                    e.vcall(base, 0x134, &args![buf]);
                });
            }
            CHUNK_OBND => {
                e.vcall(base, 0xe0, &args![file]);
            }
            _ => {}
        }
        if chunk == CHUNK_DATA
            && typed_call!(
                FAMILY,
                0x0040_1680,
                lifecycle::tes_file_get_b_must_endian_convert(e, file)
            ) != 0
        {
            typed_call!(
                FAMILY,
                0x0046_2230,
                lifecycle::tesdatahandler_invoke_swap_word(e, Ptr::new(base.wrapping_add(0x18)))
            );
        }
        if !typed_call!(
            FAMILY,
            0x0047_26f0,
            components::tes_file_next_chunk(e, file)
        ) {
            break;
        }
    }
    true
}

// Typed from 00401cd0
/// `BGSHungerStage::Load` (`thiscall`): verifies form type `0x77`, clears existing data, loads
/// form header and `DATA`/`EDID`/`OBND` subrecords, and byte-swaps `DATA` when needed.
pub fn hunger_stage_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    stage_load(e, this, file, 0x77)
}

/// Inserts `stage` into `table` in descending unsigned order of its payload threshold word,
/// allocating a new array sized by `(count + 1) as u8` and freeing the previous array.
fn stage_insert(e: &mut Engine, table: StageTable, stage: Ptr) {
    let new_count = e.global::<u32>(table.count).wrapping_add(1).to_le_bytes()[0];
    let new_array = typed_call!(
        FAMILY,
        0x0040_24e0,
        alloc_zeroed_word_array(e, u32::from(new_count))
    );
    let mut dst_index = 0u32;
    let mut inserted = false;
    let mut src_index = 0u32;
    while src_index < e.global::<u32>(table.count) {
        let stage_data = typed_call!(
            scripts::FAMILY,
            0x0050_0940,
            scripts::run::plus_18(e, stage)
        );
        let cur_entry = e.mem.u32(
            e.global::<u32>(table.array)
                .wrapping_add(src_index.wrapping_mul(4)),
        );
        let entry_data = typed_call!(
            scripts::FAMILY,
            0x0050_0940,
            scripts::run::plus_18(e, Ptr::new(cur_entry))
        );
        if e.mem.u32(stage_data) > e.mem.u32(entry_data) && !inserted {
            e.mem.set_u32(
                new_array.wrapping_add(dst_index.wrapping_mul(4)),
                stage.addr(),
            );
            dst_index = dst_index.wrapping_add(1);
            inserted = true;
        }
        let reloaded = e.mem.u32(
            e.global::<u32>(table.array)
                .wrapping_add(src_index.wrapping_mul(4)),
        );
        e.mem
            .set_u32(new_array.wrapping_add(dst_index.wrapping_mul(4)), reloaded);
        dst_index = dst_index.wrapping_add(1);
        src_index = src_index.wrapping_add(1);
    }
    if !inserted {
        e.mem.set_u32(
            new_array.wrapping_add(dst_index.wrapping_mul(4)),
            stage.addr(),
        );
    }
    let old_array = e.global::<u32>(table.array);
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, Ptr::new(old_array))
    );
    e.set_global::<u32>(table.count, u32::from(new_count));
    e.set_global::<u32>(table.array, new_array);
}

// Typed from 00401e20
/// Inserts a `BGSHungerStage` into the global hunger stage array in descending threshold order
/// (`cdecl`).
pub fn hunger_stage_insert(e: &mut Engine, stage: Ptr) {
    stage_insert(e, HUNGER_TABLE, stage);
}

/// Removes `stage` from `table` if present, rebuilding the array one slot shorter and deleting
/// the old allocation.
fn stage_remove(e: &mut Engine, table: StageTable, stage: Ptr) {
    if e.global::<u32>(table.count) == 0 {
        return;
    }
    let mut found = false;
    let mut index = 0u32;
    while !found && index < e.global::<u32>(table.count) {
        let entry = e.mem.u32(
            e.global::<u32>(table.array)
                .wrapping_add(index.wrapping_mul(4)),
        );
        if entry == stage.addr() {
            found = true;
        }
        index = index.wrapping_add(1);
    }
    if !found {
        return;
    }
    let new_count = e.global::<u32>(table.count).wrapping_sub(1);
    let new_array = typed_call!(FAMILY, 0x0040_24e0, alloc_zeroed_word_array(e, new_count));
    if new_array != 0 {
        let mut dst_index = 0u32;
        let mut src_index = 0u32;
        while src_index < e.global::<u32>(table.count) {
            let entry = e.mem.u32(
                e.global::<u32>(table.array)
                    .wrapping_add(src_index.wrapping_mul(4)),
            );
            if entry != stage.addr() {
                let reloaded = e.mem.u32(
                    e.global::<u32>(table.array)
                        .wrapping_add(src_index.wrapping_mul(4)),
                );
                e.mem
                    .set_u32(new_array.wrapping_add(dst_index.wrapping_mul(4)), reloaded);
                dst_index = dst_index.wrapping_add(1);
            }
            src_index = src_index.wrapping_add(1);
        }
    }
    let old_array = e.global::<u32>(table.array);
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, Ptr::new(old_array))
    );
    e.set_global::<u32>(table.count, new_count);
    e.set_global::<u32>(table.array, new_array);
}

// Typed from 00401f20
/// Removes a `BGSHungerStage` from the global hunger stage array (`cdecl`).
pub fn hunger_stage_remove(e: &mut Engine, stage: Ptr) {
    stage_remove(e, HUNGER_TABLE, stage);
}

/// Scans `table` for the first non-null stage whose unsigned threshold (`009611e0`) is `<= value`.
/// Returns 0 when none matches or when `value` is NaN.
fn stage_for_value(e: &mut Engine, table: StageTable, getter_addr: u32, value_bits: u32) -> u32 {
    let mut found = 0u32;
    let mut index = 0u32;
    while index < e.global::<u32>(table.count) && found == 0 {
        let stage = if getter_addr == 0x0040_20b0 {
            typed_call!(FAMILY, 0x0040_20b0, hunger_stage_at(e, index))
        } else {
            typed_call!(FAMILY, 0x0040_27e0, sleep_stage_at(e, index))
        };
        if stage != 0 {
            let threshold = typed_call!(
                ai::FAMILY,
                0x0096_11e0,
                ai::actor_frame::word_at_18(e, Ptr::new(stage))
            );
            if x87_load32(value_bits) >= f64::from(threshold) {
                found = stage;
            }
        }
        index = index.wrapping_add(1);
    }
    found
}

// Typed from 00402030
/// Returns the first hunger stage whose unsigned threshold is not greater than `value_bits`
/// (`cdecl`), or null if none matches.
pub fn hunger_stage_for_value(e: &mut Engine, value_bits: u32) -> u32 {
    stage_for_value(e, HUNGER_TABLE, 0x0040_20b0, value_bits)
}

/// Indexed lookup into a global stage array; returns 0 when `index` is out of bounds.
fn stage_at(e: &mut Engine, table: StageTable, index: u32) -> u32 {
    if index < e.global::<u32>(table.count) {
        let array = e.global::<u32>(table.array);
        e.mem.u32(array.wrapping_add(index.wrapping_mul(4)))
    } else {
        0
    }
}

// Typed from 004020b0
/// Returns the `BGSHungerStage` pointer at `index`, or null when `index >= count` (`cdecl`).
pub fn hunger_stage_at(e: &mut Engine, index: u32) -> u32 {
    stage_at(e, HUNGER_TABLE, index)
}

// Typed from 004020f0
/// Constructs a `BGSSleepDeprevationStage` form (`thiscall`): base `TESForm`, vtable `010116fc`,
/// stage data at `+0x18`, form type `0x78`, and initial data reset.
pub fn sleep_stage_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x0048_3370, tesform::construct(e, base));
    e.mem.set_u32(base, VTABLE_SLEEP_STAGE);
    typed_call!(
        FAMILY,
        0x0040_19f0,
        stage_data_construct(e, Ptr::new(base.wrapping_add(0x18)))
    );
    e.call(SET_FORM_TYPE, &args![this, 0x78u32]);
    typed_call!(FAMILY, 0x0040_1b20, stage_initialize_data(e, this));
    this
}

// Typed from 00402170
/// Scalar deleting destructor for `BGSSleepDeprevationStage` (`thiscall`): runs `004021a0`, then
/// frees `this` through `operator delete` when bit 0 of `flags` is set.
pub fn sleep_stage_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0040_21a0, sleep_stage_destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 004021a0
/// Destroys a `BGSSleepDeprevationStage` (`thiscall`): restores vtable `010116fc`, unregisters it
/// via `00402200`, and runs `TESForm::~TESForm`.
pub fn sleep_stage_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_SLEEP_STAGE);
    typed_call!(FAMILY, 0x0040_2200, sleep_stage_clear_data(e, this));
    typed_call!(FAMILY, 0x0048_3630, tesform::destructor(e, this.addr()));
}

// Typed from 00402200
/// `BGSSleepDeprevationStage::ClearData` (`thiscall`): removes `this` from the global sleep stage
/// array.
pub fn sleep_stage_clear_data(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0040_2650, sleep_stage_remove(e, this));
}

// Typed from 00402220
/// `BGSSleepDeprevationStage::InitItem` (`thiscall`): resolves the stage's spell pointer on first
/// init, sets form flag 8, and inserts `this` into the global sleep table.
pub fn sleep_stage_init_item(e: &mut Engine, this: Ptr) {
    stage_init_item(e, this, 0x0040_2550);
}

// Typed from 004022b0
/// `BGSSleepDeprevationStage::Copy` (`thiscall`): dynamic-casts `source` to
/// `BGSSleepDeprevationStage` and copies base components plus the 8-byte stage payload.
pub fn sleep_stage_copy(e: &mut Engine, this: Ptr, source: Ptr) {
    stage_copy(e, this, source, RTTI_SLEEP_STAGE);
}

// Typed from 00402310
/// `BGSSleepDeprevationStage::Compare` (`thiscall`): returns `true` if `other` is not a
/// `BGSSleepDeprevationStage`, its components differ, or its 8-byte stage payload differs.
pub fn sleep_stage_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    stage_compare(e, this, other, RTTI_SLEEP_STAGE)
}

// Typed from 00402390
/// `BGSSleepDeprevationStage::Load` (`thiscall`): verifies form type `0x78`, clears existing data,
/// loads form header and `DATA`/`EDID`/`OBND` subrecords, and byte-swaps `DATA` when needed.
pub fn sleep_stage_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    stage_load(e, this, file, 0x78)
}

// Typed from 004024e0
/// Allocates and zero-fills a heap array of `count` 32-bit pointers (`cdecl`), saturating
/// `count * 4` to `u32::MAX` on overflow and returning null when `count == 0`.
pub fn alloc_zeroed_word_array(e: &mut Engine, count: u32) -> u32 {
    if count == 0 {
        return 0;
    }
    let bytes = count.checked_mul(4).unwrap_or(u32::MAX);
    let array = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, bytes)).addr();
    for i in 0..count {
        e.mem.set_u32(array.wrapping_add(i.wrapping_mul(4)), 0);
    }
    array
}

// Typed from 00402550
/// Inserts a `BGSSleepDeprevationStage` into the global sleep stage array in descending threshold
/// order (`cdecl`).
pub fn sleep_stage_insert(e: &mut Engine, stage: Ptr) {
    stage_insert(e, SLEEP_TABLE, stage);
}

// Typed from 00402650
/// Removes a `BGSSleepDeprevationStage` from the global sleep stage array (`cdecl`).
pub fn sleep_stage_remove(e: &mut Engine, stage: Ptr) {
    stage_remove(e, SLEEP_TABLE, stage);
}

// Typed from 00402760
/// Returns the first sleep stage whose unsigned threshold is not greater than `value_bits`
/// (`cdecl`), or null if none matches.
pub fn sleep_stage_for_value(e: &mut Engine, value_bits: u32) -> u32 {
    stage_for_value(e, SLEEP_TABLE, 0x0040_27e0, value_bits)
}

// Typed from 004027e0
/// Returns the `BGSSleepDeprevationStage` pointer at `index`, or null when `index >= count`
/// (`cdecl`).
pub fn sleep_stage_at(e: &mut Engine, index: u32) -> u32 {
    stage_at(e, SLEEP_TABLE, index)
}

// Typed from 00402820
/// Constructs an `AlchemyItem` (`thiscall`): initializes `MagicItemObject` and all embedded form
/// components, writes the 11 interface vtables, constructs the icon at `+0xcc`, sets form type
/// `0x2f`, and calls `00402ea0`.
pub fn alchemy_item_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        magic::FAMILY,
        0x0040_2b40,
        magic::alchemy_item::new(e, base)
    );
    typed_call!(
        FAMILY,
        0x0048_a3d0,
        component_parts::texture_swap_construct(e, base.wrapping_add(0x4c))
    );
    typed_call!(
        magic::FAMILY,
        0x0040_2c20,
        magic::lifecycle::tes_icon_construct(e, Ptr::new(base.wrapping_add(0x6c)))
    );
    typed_call!(
        FAMILY,
        0x0047_a130,
        lifecycle::bgs_message_icon_construct(e, Ptr::new(base.wrapping_add(0x78)))
    );
    typed_call!(
        FAMILY,
        0x0048_cc50,
        component_parts::scriptable_form_construct(e, base.wrapping_add(0x88))
    );
    typed_call!(
        FAMILY,
        0x0048_eac0,
        component_parts::weight_form_construct(e, base.wrapping_add(0x94))
    );
    typed_call!(
        FAMILY,
        0x0047_9320,
        lifecycle::bgs_equip_type_construct(e, Ptr::new(base.wrapping_add(0x9c)))
    );
    typed_call!(
        FAMILY,
        0x0047_5350,
        lifecycle::bgs_destructible_object_form_construct(e, Ptr::new(base.wrapping_add(0xa4)))
    );
    typed_call!(
        FAMILY,
        0x0047_b4f0,
        lifecycle::bgs_pickup_putdown_sounds_construct(e, Ptr::new(base.wrapping_add(0xac)))
    );
    e.mem.set_u32(base, 0x0101_1964);
    e.mem.set_u32(base.wrapping_add(0x30), 0x0101_191c);
    e.mem.set_u32(base.wrapping_add(0x3c), 0x0101_1900);
    e.mem.set_u32(base.wrapping_add(0x4c), 0x0101_18dc);
    e.mem.set_u32(base.wrapping_add(0x6c), 0x0101_18bc);
    e.mem.set_u32(base.wrapping_add(0x78), 0x0101_18a8);
    e.mem.set_u32(base.wrapping_add(0x88), 0x0101_1894);
    e.mem.set_u32(base.wrapping_add(0x94), 0x0101_1880);
    e.mem.set_u32(base.wrapping_add(0x9c), 0x0101_186c);
    e.mem.set_u32(base.wrapping_add(0xa4), 0x0101_1858);
    e.mem.set_u32(base.wrapping_add(0xac), 0x0101_1844);
    typed_call!(
        magic::FAMILY,
        0x0040_2c20,
        magic::lifecycle::tes_icon_construct(e, Ptr::new(base.wrapping_add(0xcc)))
    );
    e.call(SET_FORM_TYPE, &args![this, 0x2fu32]);
    typed_call!(
        magic::FAMILY,
        0x0040_2ea0,
        magic::lifecycle::update(e, this)
    );
    this
}

// Typed from 00402990
/// Forwards `on` to `TESForm::SetListedFlag` (`00484730`, form flag bit 2) (`thiscall`).
pub fn form_set_listed_flag_wrapper(e: &mut Engine, this: Ptr, on: u8) {
    typed_call!(
        FAMILY,
        0x0048_4730,
        tesform::set_listed_flag(e, this.addr(), on)
    );
}

// Typed from 004029b0
/// `AlchemyItem` auto-calc query (`thiscall`): returns 1 when bit 0 of the flags byte at `+0xbc`
/// is clear, or 0 when it is set.
pub fn alchemy_item_is_auto_calc(e: &mut Engine, this: Ptr) -> u32 {
    let flag_set = typed_call!(FAMILY, 0x0040_29d0, alchemy_item_has_flag(e, this, 1u32));
    u32::from(flag_set.to_le_bytes()[0] == 0)
}

// Typed from 004029d0
/// Tests whether the `AlchemyItem` flags byte at `+0xbc` shares any bit with `mask` (`thiscall`),
/// returning 1 or 0.
pub fn alchemy_item_has_flag(e: &mut Engine, this: Ptr, mask: u32) -> u32 {
    u32::from(u32::from(e.mem.u8(this.addr().wrapping_add(0xbc))) & mask != 0)
}

// Typed from 004029f0
/// Sets `AlchemyItem` auto-calc (`thiscall`): sets flag bit 0 when `auto_calc == 0` and clears it
/// when `auto_calc != 0`.
pub fn alchemy_item_set_auto_calc(e: &mut Engine, this: Ptr, auto_calc: u8) {
    let manual = u8::from(auto_calc == 0);
    typed_call!(
        FAMILY,
        0x0040_2a20,
        alchemy_item_set_flag(e, this, 1u32, manual)
    );
}

// Typed from 00402a20
/// Sets or clears `mask` in the `AlchemyItem` flags byte at `+0xbc` (`thiscall`).
pub fn alchemy_item_set_flag(e: &mut Engine, this: Ptr, mask: u32, set: u8) {
    let addr = this.addr().wrapping_add(0xbc);
    let current = u32::from(e.mem.u8(addr));
    let updated = if set != 0 {
        current | mask
    } else {
        current & !mask
    };
    e.mem.set_u8(addr, updated.to_le_bytes()[0]);
}

// Typed from 00402a90
/// `AlchemyItem` food query through its `EffectItemList` subobject at `+0x3c` (`thiscall`):
/// true when flag bit 1 (`2`) is set on the owning item and `EffectItemList::CanBePoison` is
/// false.
pub fn alchemy_item_is_food(e: &mut Engine, this: Ptr) -> bool {
    let owner = Ptr::new(this.addr().wrapping_sub(0x3c));
    let has_food_flag = typed_call!(FAMILY, 0x0040_29d0, alchemy_item_has_flag(e, owner, 2u32));
    if has_food_flag.to_le_bytes()[0] == 0 {
        return false;
    }
    !typed_call!(
        magic::FAMILY,
        0x0040_5da0,
        magic::effect_item_list::can_be_poison(e, crate::word_as(this))
    )
}

// Typed from 00402ae0
/// `AlchemyItem` medicine query through its `EffectItemList` subobject at `+0x3c` (`thiscall`):
/// returns 1 when flag bit 2 (`4`) is set on the owning item, else 0.
pub fn alchemy_item_is_medicine(e: &mut Engine, this: Ptr) -> u32 {
    let owner = Ptr::new(this.addr().wrapping_sub(0x3c));
    typed_call!(FAMILY, 0x0040_29d0, alchemy_item_has_flag(e, owner, 4u32))
}

/// Native entries for batch `unplaced-a-001`.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_19f0, stage_data_construct(Ptr) -> Ptr),
        entry!(0x0040_1a10, hunger_stage_construct(Ptr) -> Ptr),
        entry!(0x0040_1a90, hunger_stage_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0040_1ac0, hunger_stage_destruct(Ptr)),
        entry!(0x0040_1b20, stage_initialize_data(Ptr)),
        entry!(0x0040_1b40, hunger_stage_clear_data(Ptr)),
        entry!(0x0040_1b60, hunger_stage_init_item(Ptr)),
        entry!(0x0040_1bf0, hunger_stage_copy(Ptr, Ptr)),
        entry!(0x0040_1c50, hunger_stage_compare(Ptr, Ptr) -> bool),
        entry!(0x0040_1cd0, hunger_stage_load(Ptr, Ptr) -> bool),
        entry!(0x0040_1e20, hunger_stage_insert(Ptr)),
        entry!(0x0040_1f20, hunger_stage_remove(Ptr)),
        entry!(0x0040_2030, hunger_stage_for_value(u32) -> u32),
        entry!(0x0040_20b0, hunger_stage_at(u32) -> u32),
        entry!(0x0040_20f0, sleep_stage_construct(Ptr) -> Ptr),
        entry!(0x0040_2170, sleep_stage_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0040_21a0, sleep_stage_destruct(Ptr)),
        entry!(0x0040_2200, sleep_stage_clear_data(Ptr)),
        entry!(0x0040_2220, sleep_stage_init_item(Ptr)),
        entry!(0x0040_22b0, sleep_stage_copy(Ptr, Ptr)),
        entry!(0x0040_2310, sleep_stage_compare(Ptr, Ptr) -> bool),
        entry!(0x0040_2390, sleep_stage_load(Ptr, Ptr) -> bool),
        entry!(0x0040_24e0, alloc_zeroed_word_array(u32) -> u32),
        entry!(0x0040_2550, sleep_stage_insert(Ptr)),
        entry!(0x0040_2650, sleep_stage_remove(Ptr)),
        entry!(0x0040_2760, sleep_stage_for_value(u32) -> u32),
        entry!(0x0040_27e0, sleep_stage_at(u32) -> u32),
        entry!(0x0040_2820, alchemy_item_construct(Ptr) -> Ptr),
        entry!(0x0040_2990, form_set_listed_flag_wrapper(Ptr, u8)),
        entry!(0x0040_29b0, alchemy_item_is_auto_calc(Ptr) -> u32),
        entry!(0x0040_29d0, alchemy_item_has_flag(Ptr, u32) -> u32),
        entry!(0x0040_29f0, alchemy_item_set_auto_calc(Ptr, u8)),
        entry!(0x0040_2a20, alchemy_item_set_flag(Ptr, u32, u8)),
        entry!(0x0040_2a90, alchemy_item_is_food(Ptr) -> bool),
        entry!(0x0040_2ae0, alchemy_item_is_medicine(Ptr) -> u32),
    ]
}
