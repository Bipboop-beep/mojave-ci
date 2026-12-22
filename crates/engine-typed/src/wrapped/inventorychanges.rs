use engine_core::prelude::*;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The item of a `BSSimpleList` node (`006815c0` returns the node's own
/// address, the item is the word there).
pub(crate) fn list_item(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(slot)
}

/// The next node of a `BSSimpleList` node (`00726070`).
pub(crate) fn list_next(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

layout! {
    /// `ItemChange` (Xbox PDB), 0xC bytes: one stack of an item in an
    /// inventory.
    pub struct ItemChange: 0x0C {
        /// `pExtraObjectList` (Xbox PDB): `BSSimpleList<ExtraDataList *>*`.
        0x00 pExtraObjectList: Ptr,
        /// `iNumber` (Xbox PDB).
        0x04 iNumber: i32,
        /// `pContainerObj` (Xbox PDB): `TESBoundObject*`.
        0x08 pContainerObj: Ptr,
    }
}

layout! {
    /// `InventoryChanges` (Xbox PDB), 0x14 bytes: the changes of one
    /// container's inventory.
    pub struct InventoryChanges: 0x14 {
        /// `pListofChanges` (Xbox PDB): `BSSimpleList<ItemChange *>*`.
        0x00 pListofChanges: Ptr,
        /// `pRef` (Xbox PDB): the owning `TESObjectREFR*`.
        0x04 pRef: Ptr,
        /// `fcontainerweight` (Xbox PDB).
        0x08 fcontainerweight: f32,
        /// `fpreviousContainerWeight` (Xbox PDB).
        0x0C fpreviousContainerWeight: f32,
        /// `bcountdirty` (Xbox PDB).
        0x10 bcountdirty: bool,
    }
}
pub(crate) const WEAPON_MOD_OBJECT: u32 = 0x350;

/// The source path string the game's logging passes.
pub(crate) const SOURCE_FILE_NAME: u32 = 0x0102_0778;

/// Runs `body` between the scope guard `00404eb0(guard, 0x36, 1, file,
/// line)` and `00404ee0(guard)` (the guard is a 4-byte local of the game).
fn with_scope_guard<R>(e: &mut Engine, line: u32, body: impl FnOnce(&mut Engine) -> R) -> R {
    e.with_stack(4, |e, guard| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                crate::word_as(0x36u32),
                crate::word_as(1u32),
                crate::word_as(SOURCE_FILE_NAME),
                crate::word_as(line)
            )
        );
        let result = body(e);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
        result
    })
}

/// The head node of the extra list list of `this`.
fn list_head(e: &mut Engine, this: Ptr<ItemChange>) -> u32 {
    e.get(this, ItemChange::pExtraObjectList).addr()
}

/// The item's form (`pContainerObj`).
fn container_object(e: &mut Engine, this: Ptr<ItemChange>) -> u32 {
    e.get(this, ItemChange::pContainerObj).addr()
}

/// The first extra data list of `this`, or 0: the head node is nonnull and its
/// item word is set (the check every accessor of the unit starts with).
fn first_item(e: &mut Engine, this: Ptr<ItemChange>) -> u32 {
    let node = list_head(e, this);
    if node == 0 {
        return 0;
    }
    list_item(e, node)
}

// Typed from 004bd570
/// The weapon's mod for slot bit 1, 2 or 4, else 0.
pub fn fn_004bd570(e: &mut Engine, this: Ptr, slot_bit: u32) -> u32 {
    let index = match slot_bit {
        1 => 0,
        2 => 1,
        4 => 2,
        _ => return 0,
    };
    e.mem.u32(this.addr() + WEAPON_MOD_OBJECT + 4 * index)
}

// Typed from 004bd820
/// `ItemChange::GetModSlots`: the slot bits of the mods fitted to the weapon.
pub fn item_change_get_mod_slots(e: &mut Engine, this: Ptr<ItemChange>) -> u8 {
    // JIP LN NVSE's mod flags fix (step 3.9 GH1, G79: `GetEntryDataModFlagsHook`). One load while off.
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        if let Some(flags) = e.site(0x004b_d820, &[this.addr()]) {
            return crate::crt::low_byte(flags);
        }
    }
    let extra = first_item(e, this);
    if extra != 0
        && typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8ba0,
            crate::extra_data::access::has_weapon_mods(e, crate::word_as(extra))
        )
        .into_ret()
        .bool()
    {
        return typed_call!(
            crate::extra_data::FAMILY,
            0x0042_e560,
            crate::extra_data::more_setters::weapon_mod_flags(e, crate::word_as(extra))
        )
        .into_ret()
        .u8();
    }
    0
}

// Typed from 004bda70
/// `ItemChange::HasModEffectActive`, for a caller that does not want the effect's value.
pub fn item_change_has_mod_effect_active_ov2(
    e: &mut Engine,
    this: Ptr<ItemChange>,
    effect: u8,
) -> bool {
    // JIP LN NVSE's mod flags fix (step 3.9 GH1, G79: `GetEntryDataHasModHook`). One load while off.
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        if let Some(found) = e.site(0x004b_da70, &[this.addr(), u32::from(effect)]) {
            return found != 0;
        }
    }
    let extra = first_item(e, this);
    if extra == 0 {
        return false;
    }
    let weapon = container_object(e, this);
    for slot_bit in [1u32, 2, 4] {
        if typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8c00,
            crate::extra_data::access::weapon_mod_slot_active(
                e,
                crate::word_as(extra),
                crate::word_as(slot_bit)
            )
        )
        .into_ret()
        .bool()
            && typed_call!(
                crate::forms::FAMILY,
                0x004b_d880,
                crate::forms::inventory_stacks::find_mod_object(
                    e,
                    crate::word_as(weapon),
                    crate::word_as(slot_bit)
                )
            )
            .into_ret()
            .u32()
                == effect as u32
        {
            return true;
        }
    }
    false
}

// Typed from 004bf630
/// The deleting destructor of the inventory iterator.
pub fn oei_fast_inventory_iterator_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    // JIP LN NVSE's invisible stack fix (step 3.9 GH1, G46:
    // the iterator is JIP's own). One load while off.
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        if let Some(answer) = e.site(0x004b_f630, &[this, flags]) {
            return answer;
        }
    }
    typed_call!(
        crate::forms::FAMILY,
        0x004c_a1a0,
        crate::forms::inventory_stacks::clear_fast_iterator(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

/// An entry's number, by the getter the searches call (`00726070`).
fn called_entry_number(e: &mut Engine, entry: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry))
}

/// The entry's number and the count of the container's object at `node`.
fn total_number(e: &mut Engine, entry: u32, node: u32) -> u32 {
    let number = called_entry_number(e, entry);
    let object = list_item(e, node);
    number.wrapping_add(e.mem.u32(object))
}

/// The search both `GetObjectbyPackObjType` and `fn_004c6ba0` run: `matches`
/// tells whether a form is of the wanted kind.
///
/// First the container's own objects (the list `00717e50` gives for the
/// container of the owner, items of two words: count, form) are searched
/// for a matching form; for the first one the count is stored in `*count`
/// (the entry's number added when the changes have the form; nothing
/// stored when that total is 0). Then, when none was found, the changes
/// themselves are searched (the entry's form, at +8): a matching form that
/// is not in the container's objects (`00481eb0`) gives its number as
/// `*count` when above 0. Returns the form or 0. With `ends_at_empty_item`
/// a node without an item ends either search.
pub(crate) fn find_object_by_kind(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    count: u32,
    ends_at_empty_item: bool,
    matches: &mut dyn FnMut(&mut Engine, u32) -> bool,
) -> u32 {
    let container = typed_call!(
        crate::dispatch::FAMILY,
        0x004b_ffb0,
        crate::dispatch::refs::container_of(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let mut node = typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, container)
    );
    let mut found = 0u32;
    while node != 0 && found == 0 && (!ends_at_empty_item || list_item(e, node) != 0) {
        let object = list_item(e, node);
        found = e.mem.u32(object + 4);
        if found != 0 && matches(e, found) {
            let entry = typed_call!(
                crate::dispatch::FAMILY,
                0x004b_fba0,
                crate::dispatch::refs::entry_for(
                    e,
                    crate::word_as(this),
                    crate::word_as(found),
                    crate::word_as(1),
                    crate::word_as(0)
                )
            )
            .into_ret()
            .u32();
            if entry == 0 {
                let object = list_item(e, node);
                let object_count = e.mem.u32(object);
                e.mem.set_u32(count, object_count);
            } else if total_number(e, entry, node) != 0 {
                let total = total_number(e, entry, node);
                e.mem.set_u32(count, total);
            }
        } else {
            found = 0;
        }
        node = list_next(e, node);
    }
    let mut node = e.get(this, InventoryChanges::pListofChanges).addr();
    while node != 0 && found == 0 && (!ends_at_empty_item || list_item(e, node) != 0) {
        let item = list_item(e, node);
        found = e.mem.u32(item + 8);
        if found != 0 && matches(e, found) {
            let container = typed_call!(
                crate::dispatch::FAMILY,
                0x004b_ffb0,
                crate::dispatch::refs::container_of(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            if !typed_call!(
                crate::forms::FAMILY,
                0x0048_1eb0,
                crate::forms::record_values::tescontainer_test_offset(
                    e,
                    crate::word_as(container),
                    crate::word_as(found)
                )
            )
            .into_ret()
            .bool()
            {
                let item = list_item(e, node);
                if crate::crt::signed(called_entry_number(e, item)) > 0 {
                    let item = list_item(e, node);
                    let number = called_entry_number(e, item);
                    e.mem.set_u32(count, number);
                }
            }
        } else {
            found = 0;
        }
        node = list_next(e, node);
    }
    found
}

// Typed from 004c6a10
/// `InventoryChanges::GetObjectbyPackObjType`: the first form of this kind in the inventory. Its count goes to
/// `*count`.
pub fn inventory_changes_get_objectby_pack_obj_type(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    object_type: u32,
    count: u32,
) -> u32 {
    find_object_by_kind(e, this, count, false, &mut |e, form| {
        typed_call!(
            crate::forms::FAMILY,
            0x0067_9ba0,
            crate::forms::package::object_type_from_form(e, crate::word_as(form))
        )
        .into_ret()
        .u32()
            == object_type
    })
}

// Typed from 004ca200
/// `InventoryChanges::StartOEIFastInventoryIteration`: a new iterator, over the container's list first and the changes
/// after it.
pub fn inventory_changes_start_oei_fast_inventory_iteration(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
) -> u32 {
    // JIP LN NVSE's invisible stack fix (step 3.9 GH1, G46: `CreateInventoryIteratorHook`): JIP's one iterator. One load while off.
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        if let Some(iterator) = e.site(0x004c_a200, &[this.addr()]) {
            return iterator;
        }
    }
    with_scope_guard(e, 0x19b2, |e| {
        let memory = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0x28u32))
        )
        .into_ret()
        .u32();
        let iterator = if memory == 0 {
            0
        } else {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, memory))
        };
        e.mem.set_u32(iterator, 0);
        e.mem.set_u32(iterator + 4, 0);
        if typed_call!(
            crate::dispatch::FAMILY,
            0x004b_ffb0,
            crate::dispatch::refs::container_of(e, crate::word_as(this))
        )
        .into_ret()
        .u32()
            != 0
        {
            let container = typed_call!(
                crate::dispatch::FAMILY,
                0x004b_ffb0,
                crate::dispatch::refs::container_of(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            let copy = typed_call!(
                crate::forms::FAMILY,
                0x0048_2b00,
                crate::forms::component_members::unique_items(e, crate::word_as(container))
            )
            .into_ret()
            .u32();
            e.mem.set_u32(iterator, copy);
        }
        e.mem.set_u32(iterator + 8, 0);
        e.mem.set_u32(iterator + 0xc, 0);
        let container = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_ffb0,
            crate::dispatch::refs::container_of(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(iterator + 0x10, container);
        let first = e.mem.u32(iterator);
        e.mem.set_u32(iterator + 4, first);
        e.mem.set_u32(iterator + 0x18, 0);
        e.mem.set_u32(iterator + 0x1c, 0);
        e.mem.set_u32(iterator + 0x24, 0);
        e.mem.set_u32(iterator + 0x20, 0);
        iterator
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004b_d570, fn_004bd570(Ptr, u32) -> u32),
        entry!(
            0x004b_d820,
            item_change_get_mod_slots(Ptr<ItemChange>) -> u8
        ),
        entry!(
            0x004b_da70,
            item_change_has_mod_effect_active_ov2(Ptr<ItemChange>, u8) -> bool
        ),
        entry!(0x004b_f630, oei_fast_inventory_iterator_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(
            0x004c_6a10,
            inventory_changes_get_objectby_pack_obj_type(Ptr<InventoryChanges>, u32, u32) -> u32
        ),
        entry!(
            0x004c_a200,
            inventory_changes_start_oei_fast_inventory_iteration(Ptr<InventoryChanges>) -> u32
        ),
    ]
}
