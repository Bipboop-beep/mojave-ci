use super::inventory_changes::{list_item, list_next};
use engine_core::prelude::*;
use engine_core::types::NiTMap;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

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

/// `operator new(size)` (`platform`).
pub(crate) const OPERATOR_NEW: u32 = 0x0040_1000;
/// `__RTDynamicCast(object, vfDelta, srcType, targetType, isReference)`.
pub(crate) const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The byte at +4 of a form (`00401170`): its form type.
pub(crate) const FORM_TYPE: u32 = 0x0040_1170;
/// `BSSimpleList<T>::AddHead/Append(&item)` (`005ae3d0`): stores `*item` in
/// the head node when it is empty, else in a new node after the head.
pub(crate) const LIST_ADD: u32 = 0x005a_e3d0;
/// `BSSimpleList` clear (`00470470`) and the deleting destructor
/// (`004702f0(list, flags)`).
pub(crate) const LIST_CLEAR: u32 = 0x0047_0470;
pub(crate) const LIST_DESTROY: u32 = 0x0047_02f0;
/// `ExtraDataList::ExtraDataList` (Xbox PDB).
pub(crate) const EXTRA_DATA_LIST_CONSTRUCT: u32 = 0x0041_0360;
/// `BaseExtraList::ItemsInList` (Xbox PDB).
pub(crate) const EXTRA_ITEMS_IN_LIST: u32 = 0x0040_fe20;
pub(crate) const EXTRA_GET_COUNT: u32 = 0x0041_8770;
/// `00418660` (the "ownership" extra), `004187a0` (a float extra, `-1.0`
/// when absent), `004187d0` (`ExtraDataList::GetPoison`), `0041af30` (removes
/// it), `00419d10` (`ExtraDataList::SetRank`), `00419700` (copies another
/// list's extras into this one).
pub(crate) const EXTRA_GET_OWNERSHIP: u32 = 0x0041_8660;
/// `ExtraDataList::HasWeaponMods`, `GetWeaponModFlags`,
/// `GetWeaponModSlotActive(slot)`, `SetIsModding(bool)`, `RemoveIsModding`.
pub(crate) const EXTRA_HAS_WEAPON_MODS: u32 = 0x0041_8ba0;
pub(crate) const EXTRA_GET_WEAPON_MOD_SLOT_ACTIVE: u32 = 0x0041_8c00;
pub(crate) const GET_FORM_VALUE: u32 = 0x0048_e8a0;

/// RTTI type descriptors the casts use (names from the `.?AV...@@` strings).
pub(crate) const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
/// `-1.0` as a double (the comparison constant).
pub(crate) const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
/// The player character pointer: the global the game compares actors with
/// and whose `+0xe3c` holds the hot key table.
pub(crate) const PLAYER_GLOBAL: u32 = 0x011d_ea3c;
/// `0.0` as a double (the comparison constant of `fn_004be0b0`).
pub(crate) const ZERO_DOUBLE: u32 = 0x0101_2060;
/// `delete item` of an `ItemChange` (`004459e0(item, flags)`, a scalar
/// deleting destructor).
pub(crate) const ITEM_CHANGE_DELETE: u32 = 0x0044_59e0;
/// `005f65d0(list, &item)` (`__thiscall`): true when the list holds the item.
pub(crate) const LIST_CONTAINS: u32 = 0x005f_65d0;
pub(crate) const EXTRA_SET_COUNT: u32 = 0x0041_9ad0;
/// Callees of `004bffe0` and the other equip/hot key functions.
pub(crate) const GET_FORM_AS_BIPED_MODEL: u32 = 0x0048_0db0;
pub(crate) const CONTAINER_COUNT: u32 = 0x0048_2a90;
pub(crate) const REFR_EXTRA_LIST: u32 = 0x005d_43c0;
pub(crate) const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
pub(crate) const STRING_OBJECT_TO_CHARS: u32 = 0x0040_3df0;
pub(crate) const EXTRA_REMOVE_OWNERSHIP: u32 = 0x0041_aed0;
/// `InventoryChanges` item-number setter (`006ecd40`, stores the argument at
/// +4), the number of non-null items of a `BSSimpleList` (`005ae380`, the
/// map names it `VATS::GetCount`) and two key state tests (`00705020` and
/// `00705000`, each asks `00a09030` about one key).
pub(crate) const ITEM_SET_NUMBER: u32 = 0x006e_cd40;
pub(crate) const LIST_COUNT_NONNULL: u32 = 0x005a_e380;
pub(crate) const EXTRA_SET_OWNER: u32 = 0x0041_9700;
/// `ExtraDataList::GetLevCreaOriginalBase` (Xbox PDB), `TESObjectREFR::GetOwner`
/// (Xbox PDB), `TESContainer::IsGold` (Xbox PDB, `__cdecl`).
pub(crate) const EXTRA_GET_ORIGINAL_BASE: u32 = 0x0042_16f0;
pub(crate) const REFERENCE_GET_OWNER: u32 = 0x0056_7790;
pub(crate) const IS_GOLD: u32 = 0x0048_1f10;
pub(crate) const MESSAGE_DURATION: u32 = 0x0101_62c0;
pub(crate) const SHOW_MESSAGE: u32 = 0x0070_52f0;
/// The container's own object list (`00717e50`, the address +4 of the
/// container), `TESContainer` form test (`00481eb0`, true when the container
/// lists the form), and `TESPackage::GetObjectTypeFromForm` (Xbox PDB,
/// `__cdecl`).
pub(crate) const CONTAINER_OBJECT_LIST: u32 = 0x0071_7e50;
pub(crate) const CONTAINER_HAS_FORM: u32 = 0x0048_1eb0;
pub(crate) const PACKAGE_OBJECT_TYPE_FROM_FORM: u32 = 0x0067_9ba0;
pub(crate) const FORM_LIST_HEAD: u32 = 0x0050_0940;

/// An entry's number (`ItemChange::iNumber`).
fn entry_number(e: &mut Engine, entry: u32) -> i32 {
    e.get(Ptr::<ItemChange>::new(entry), ItemChange::iNumber)
}

/// More type descriptors and getters used by the third session:
/// `TESObjectARMO`, `TESLevItem`, the weapon form test `0047bcf0` (flag bit
/// 7 at +0x100 clear) and `TESBipedModelForm::GetPlayable` (Xbox PDB).
pub(crate) const TYPE_TES_OBJECT_ARMO: u32 = 0x0118_3a34;
pub(crate) const TYPE_TES_LEV_ITEM: u32 = 0x0118_6f7c;
pub(crate) const BIPED_PLAYABLE: u32 = 0x0048_0d90;
pub(crate) const STRING_CONSTRUCT: u32 = 0x0040_37b0;
pub(crate) const STRING_DESTRUCT: u32 = 0x0040_37d0;
pub(crate) const FORMAT_STRING: u32 = 0x0040_6f60;
pub(crate) const FULL_NAME_OF_FORM: u32 = 0x0048_2720;
pub(crate) const PICK_UP_SOUND_NAME: u32 = 0x008a_dcf0;
pub(crate) const MESSAGE_WORD_TWO: u32 = 0x011d_3114;
pub(crate) const FORMAT_COUNT_NAME: u32 = 0x0101_c178;
pub(crate) const FORMAT_NAME: u32 = 0x0101_2058;
pub(crate) const STOLEN_ITEM_ICON: u32 = 0x0102_08e0;
/// `InventoryChanges` item form setter (`00403550(item, form)`, stores the
/// word at +8) and the copy of a container's object list (`00482b00`).
pub(crate) const ITEM_SET_FORM: u32 = 0x0040_3550;

/// Script and list helpers of `fn_004cbbc0`: `BSSimpleList` pop head
/// (`0063f7b0`), the script event list maker (`005abf60`, called on the
/// script), `ExtraDataList::SetScript(list, script)` (Xbox PDB) and the
/// event list setter (`00419f80(list, events)`), `Script::Run(script,
/// reference, locals, 0, 0)` (Xbox PDB), `TESScriptableForm::GetFormScript`
/// (Xbox PDB, `__cdecl`), the unnamed `InventoryChanges` routine
/// `004d1960`, the type byte of a `BSExtraData` (`004f1540`) and
/// `BaseExtraList::AddExtra` (Xbox PDB).
pub(crate) const LIST_POP_HEAD: u32 = 0x0063_f7b0;
pub(crate) const PACKAGE_FORM_MATCHES: u32 = 0x0067_9e00;
pub(crate) const MESSAGE_WORD_THREE: u32 = 0x011d_4e7c;
pub(crate) const AFTER_TRANSFER_REFRESH: u32 = 0x0070_4af0;

/// The form type byte of `form` (`00401170`).
fn form_type_of(e: &mut Engine, form: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    )
    .into_ret()
    .u32()
}

/// `new ItemChange(form, number)`: 0xC bytes, constructed unless the
/// allocation failed.
fn new_item_change(e: &mut Engine, form: u32, number: u32) -> u32 {
    let item = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0xcu32))
    )
    .into_ret()
    .u32();
    if item == 0 {
        return 0;
    }
    e.inline_helper()
        .call(0x004b_c550, &args![item, form, number])
        .u32()
}

/// `delete item` of an `ItemChange` through `004459e0(item, 1)`, nothing for
/// null.
fn delete_item_change(e: &mut Engine, item: u32) {
    if item != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_59e0,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                e,
                crate::word_as(item),
                crate::word_as(1u32)
            )
        );
    }
}

/// Calls a list method that takes the address of an item word
/// (`list->Method(&item)`).
fn list_call_with_item(e: &mut Engine, method: u32, list: u32, item: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        e.call(method, &args![list, slot]);
    });
}

/// `new ExtraDataList`: 0x20 bytes, constructed unless the allocation failed.
fn new_extra_list(e: &mut Engine) -> u32 {
    let extra = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x20u32))
    )
    .into_ret()
    .u32();
    if extra == 0 {
        return 0;
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0041_0360,
        crate::cell_refs::extra_list::data_list_new(e, crate::word_as(extra))
    )
    .into_ret()
    .u32()
}

/// Calls `body` with the address of a 4-byte slot holding `item` (the
/// `&item` the list methods take).
fn with_item_slot<R>(e: &mut Engine, item: u32, body: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        body(e, slot.addr())
    })
}

/// The base object of a reference (`007af430`; the map names it
/// `BGSSaveFormBuffer::GetForm` because of folding).
fn reference_base_form(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
}

/// The extra data list of a reference (`005d43c0`).
fn reference_extra_list(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    )
    .into_ret()
    .u32()
}

/// The owner a removed item is given to the receiving container with: for
/// an actor (virtual 0x100) the original base of its leveled creature
/// extra (`GetLevCreaOriginalBase` of its extra data list) or else its base
/// form; for anything else `TESObjectREFR::GetOwner`.
fn removal_owner(e: &mut Engine, actor: u32) -> u32 {
    if e.vcall(actor, 0x100, &args![]).bool() {
        let list = reference_extra_list(e, actor);
        let mut owner = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_16f0,
            crate::extra_data::followers::lev_crea_original_base(e, crate::word_as(list))
        )
        .into_ret()
        .u32();
        if owner == 0 {
            owner = reference_base_form(e, actor);
        }
        owner
    } else {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7790,
            crate::cell_refs::refr_ownership::owner(e, crate::word_as(actor))
        )
        .into_ret()
        .u32()
    }
}

/// Pops the first item of the list `list` (`0063f7b0`: the next node's item
/// moves into the head node and the next node is freed; an empty head
/// stays).
fn list_pop_head(e: &mut Engine, list: u32) {
    typed_call!(
        crate::sky::FAMILY,
        0x0063_f7b0,
        crate::sky::runs::pop_first_node(e, crate::word_as(list))
    );
}

/// Whether this very entry is still in the changes (by its address, so another
/// entry of the same form does not stand in for it).
fn changes_hold_entry(e: &mut Engine, this: Ptr<InventoryChanges>, entry: u32) -> bool {
    let mut node = e.get(this, InventoryChanges::pListofChanges).addr();
    while node != 0 {
        if list_item(e, node) == entry {
            return true;
        }
        node = list_next(e, node);
    }
    false
}

// Typed from 004cffe0
/// `InventoryChanges::ContainerHasObjects` (Xbox PDB): whether the owner has
/// at least `count` of `form`, or (without `form`) of a form matching the
/// package object type `object_type` (`00679e00`). With a `form_id` only
/// `fn_004cfe20` is asked. On success `*out` is set to the object type
/// (`TESPackage::GetObjectTypeFromForm`) of the form found, and when
/// `actor` is an actor with a process, that process is told (virtual
/// 0x1d0) the form. The container's objects are searched first (a negative
/// count counts as found at once, an object the changes do not hold also),
/// then the totals, then the changes' entries.
pub fn inventory_changes_container_has_objects(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    form: u32,
    object_type: u32,
    count: i32,
    out: u32,
    form_id: u32,
    actor: u32,
) -> bool {
    let mut total = 0i32;
    if form_id != 0 {
        return typed_call!(
            crate::forms::FAMILY,
            0x004c_fe20,
            crate::forms::inventory_stacks::lookup_by_form_id(
                e,
                crate::word_as(this),
                crate::word_as(form_id)
            )
        )
        .into_ret()
        .bool();
    }
    let mut actor_obj = 0u32;
    if actor != 0 && e.vcall(actor, 0x100, &args![]).bool() {
        actor_obj = actor;
    }
    let container = typed_call!(
        crate::dispatch::FAMILY,
        0x004b_ffb0,
        crate::dispatch::refs::container_of(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let mut node = typed_call!(
        crate::ai::FAMILY,
        0x0071_7e50,
        crate::ai::baseprocess::fn_00717e50(e, crate::word_as(container))
    )
    .into_ret()
    .u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let object = list_item(e, node);
        let found = e.mem.u32(object + 4);
        if found != 0 {
            let matches = if form != 0 {
                found == form
            } else {
                object_type != 0
                    && typed_call!(
                        crate::forms::FAMILY,
                        0x0067_9e00,
                        crate::forms::package::form_matches_object_type(
                            e,
                            crate::word_as(found),
                            crate::word_as(object_type)
                        )
                    )
                    .into_ret()
                    .bool()
            };
            if matches {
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
                if entry != 0 {
                    let object = list_item(e, node);
                    let held = e.mem.u32(object) as i32;
                    if held < 0 {
                        return true;
                    }
                    total = entry_number(e, entry)
                        .wrapping_add(held)
                        .wrapping_add(total);
                    if actor_obj != 0
                        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor_obj))
                            != 0
                    {
                        let process =
                            typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor_obj));
                        let entry_form =
                            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
                        e.vcall(process, 0x1d0, &args![entry_form]);
                    }
                    let entry_form =
                        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
                    let kind = typed_call!(
                        crate::forms::FAMILY,
                        0x0067_9ba0,
                        crate::forms::package::object_type_from_form(e, crate::word_as(entry_form))
                    )
                    .into_ret()
                    .u32();
                    e.mem.set_u32(out, kind);
                } else {
                    if actor_obj != 0
                        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor_obj))
                            != 0
                    {
                        let process =
                            typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor_obj));
                        e.vcall(process, 0x1d0, &args![found]);
                    }
                    let kind = typed_call!(
                        crate::forms::FAMILY,
                        0x0067_9ba0,
                        crate::forms::package::object_type_from_form(e, crate::word_as(found))
                    )
                    .into_ret()
                    .u32();
                    e.mem.set_u32(out, kind);
                    return true;
                }
            }
        }
        node = list_next(e, node);
    }
    if total >= count {
        return true;
    }
    if form != 0 {
        let entry = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_fba0,
            crate::dispatch::refs::entry_for(
                e,
                crate::word_as(this),
                crate::word_as(form),
                crate::word_as(1),
                crate::word_as(0)
            )
        )
        .into_ret()
        .u32();
        if entry != 0 && entry_number(e, entry) >= count {
            if actor_obj != 0
                && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor_obj)) != 0
            {
                let process =
                    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor_obj));
                let entry_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
                e.vcall(process, 0x1d0, &args![entry_form]);
            }
            let entry_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
            let kind = typed_call!(
                crate::forms::FAMILY,
                0x0067_9ba0,
                crate::forms::package::object_type_from_form(e, crate::word_as(entry_form))
            )
            .into_ret()
            .u32();
            e.mem.set_u32(out, kind);
            return true;
        }
        return false;
    }
    let mut node = e.mem.u32(this.addr());
    while node != 0
        && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
        && list_item(e, node) != 0
    {
        let item = list_item(e, node);
        let found = e.mem.u32(item + 8);
        if found != 0
            && object_type != 0
            && typed_call!(
                crate::forms::FAMILY,
                0x0067_9e00,
                crate::forms::package::form_matches_object_type(
                    e,
                    crate::word_as(found),
                    crate::word_as(object_type)
                )
            )
            .into_ret()
            .bool()
        {
            let item = list_item(e, node);
            if entry_number(e, item) >= count {
                if actor_obj != 0
                    && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor_obj)) != 0
                {
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor_obj));
                    let item = list_item(e, node);
                    let item_form =
                        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                    e.vcall(process, 0x1d0, &args![item_form]);
                }
                let item = list_item(e, node);
                let item_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                let kind = typed_call!(
                    crate::forms::FAMILY,
                    0x0067_9ba0,
                    crate::forms::package::object_type_from_form(e, crate::word_as(item_form))
                )
                .into_ret()
                .u32();
                e.mem.set_u32(out, kind);
                return true;
            }
        }
        node = list_next(e, node);
    }
    false
}

/// Whether the form list `list` (its embedded list at +0x18,
/// `00500940`) holds `form` (`005f65d0` is given the address of a slot
/// with the form in it).
fn form_in_skip_list(e: &mut Engine, list: u32, form: u32) -> bool {
    with_item_slot(e, form, |e, slot| {
        let head = typed_call!(
            crate::scripts::FAMILY,
            0x0050_0940,
            crate::scripts::run::plus_18(e, crate::word_as(list))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::forms::FAMILY,
            0x005f_65d0,
            crate::forms::record_values::get_offset(e, crate::word_as(head), crate::word_as(slot))
        )
        .into_ret()
        .bool()
    })
}

/// Whether the form type `kind` is one whose taking is announced.
fn is_announced_type(kind: u32) -> bool {
    matches!(
        kind,
        0x18 | 0x19 | 0x1e | 0x1f | 0x28 | 0x29 | 0x2e | 0x2f | 0x32 | 0x67 | 0x6c | 0x73 | 0x74
    )
}

/// The message `fn_004ce380` shows when the player is given `form`: the
/// text "name" or "N name(s)" in a string object (plural when `plural_count`
/// is above 1, the number shown is `shown_count`, or the count of the extra
/// list `shown_extra` when that is not 0), and, for the form types of
/// `is_announced_type`, the message itself with the vault boy icon, the
/// pick up sound of the player for the form and the message duration.
fn announce_taken_item(
    e: &mut Engine,
    form: u32,
    plural_count: i32,
    shown_count: i32,
    shown_extra: u32,
) {
    e.with_stack(0x10, |e, text_object| {
        let text_object = text_object.addr();
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text_object))
        );
        if plural_count > 1 {
            let word = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(MESSAGE_WORD_THREE))
            )
            .into_ret()
            .u32();
            let suffix = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(MESSAGE_WORD_TWO))
            )
            .into_ret()
            .u32();
            let name = typed_call!(
                crate::forms::FAMILY,
                0x0048_2720,
                crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(form))
            )
            .addr();
            let shown = if shown_extra != 0 {
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8770,
                    crate::extra_data::access::count(e, crate::word_as(shown_extra))
                )
                .into_ret()
                .u16() as i16 as i32
            } else {
                shown_count
            };
            e.call(
                FORMAT_STRING,
                &args![text_object, FORMAT_COUNT_NAME, shown, name, suffix, word],
            );
        } else {
            let word = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(MESSAGE_WORD_THREE))
            )
            .into_ret()
            .u32();
            let name = typed_call!(
                crate::forms::FAMILY,
                0x0048_2720,
                crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(form))
            )
            .addr();
            e.call(FORMAT_STRING, &args![text_object, FORMAT_NAME, name, word]);
        }
        let kind = form_type_of(e, form);
        if is_announced_type(kind) {
            let player = e.global::<u32>(PLAYER_GLOBAL);
            let sound = typed_call!(
                crate::ai::FAMILY,
                0x008a_dcf0,
                crate::ai::actor_life_state::pick_up_sound_name(
                    e,
                    crate::word_as(player),
                    crate::word_as(form),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            let duration = e.global::<f32>(MESSAGE_DURATION);
            let text = e.mem.u32(text_object);
            e.call(
                SHOW_MESSAGE,
                &args![text, 0u32, STOLEN_ITEM_ICON, sound, duration, 0u32],
            );
        }
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(text_object))
        );
    });
}

/// Announces `form` when the player is the one given the items and the
/// message is not turned off (`quiet`), then runs `00704af0` (called either
/// way once the target is the player).
fn announce_if_player(
    e: &mut Engine,
    target: u32,
    form: u32,
    quiet: u8,
    plural_count: i32,
    shown_count: i32,
    shown_extra: u32,
) {
    let player = e.global::<u32>(PLAYER_GLOBAL);
    if target == player {
        if form != 0 && quiet == 0 {
            announce_taken_item(e, form, plural_count, shown_count, shown_extra);
        }
        e.call(AFTER_TRANSFER_REFRESH, &args![]);
    }
}

/// What the transfer does with the ownership of the extra list `extra`
/// taken for `form` (owner `owner`): with the flags `set_owner` or
/// `flag_b` and a form that is not gold, a list without an owner gets
/// `owner`; otherwise, with `strip_owner`, the owner is removed, and the
/// list is dropped (returned as 0) when it carried one and the number of
/// items in it was too low to keep the count (`items`, `GetCount`).
fn prepare_taken_extra(
    e: &mut Engine,
    form: u32,
    extra: u32,
    owner: u32,
    set_owner: u8,
    flag_b: u8,
    strip_owner: u8,
) -> u32 {
    if (set_owner != 0 || flag_b != 0)
        && !typed_call!(
            crate::forms::FAMILY,
            0x0048_1f10,
            crate::forms::methods::tes_container_is_gold(e, crate::word_as(form))
        )
        .into_ret()
        .bool()
    {
        if typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8660,
            crate::extra_data::access::ownership(e, crate::word_as(extra))
        )
        .into_ret()
        .u32()
            == 0
        {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_9700,
                crate::extra_data::access::set_ownership(
                    e,
                    crate::word_as(extra),
                    crate::word_as(owner)
                )
            );
        }
        return extra;
    }
    if strip_owner == 0 {
        return extra;
    }
    let items = typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_fe20,
        crate::cell_refs::extra_list::items_in_list(e, crate::word_as(extra))
    )
    .into_ret()
    .i32();
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8660,
        crate::extra_data::access::ownership(e, crate::word_as(extra))
    )
    .into_ret()
    .u32()
        == 0
    {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_aed0,
            crate::extra_data::setters::remove_ownership(e, crate::word_as(extra))
        );
        return extra;
    }
    let count = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8770,
        crate::extra_data::access::count(e, crate::word_as(extra))
    )
    .into_ret()
    .u16() as i16 as i32;
    let clear = if count > 1 { items <= 2 } else { items <= 1 };
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_aed0,
        crate::extra_data::setters::remove_ownership(e, crate::word_as(extra))
    );
    if clear {
        0
    } else {
        extra
    }
}

/// Takes the head extra list off the entry's list when it has no items
/// (`0063f7b0` pops the head); a list that is then empty is cleared and
/// freed and the entry's list word becomes 0. Returns the node the scan
/// goes on at: 0 for an emptied list, else the entry's list word.
fn drop_empty_extra(e: &mut Engine, entry: u32, node: u32) -> u32 {
    list_pop_head(e, node);
    if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(node))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(node), crate::word_as(1u32))
        );
        e.mem.set_u32(entry, 0);
        0
    } else {
        e.mem.u32(entry)
    }
}

/// Gives `target` the extra list `extra` of the entry (`fn_004c37d0` with
/// the entry's form, `set_owner`, the list's count, `entry_in` as the
/// entry) once the entry's worn state is dealt with: a worn entry first
/// goes through `fn_004c0cf0` (the actor only when it is an actor), and
/// when that does not take it the list is given anyway.
#[allow(clippy::too_many_arguments)]
fn give_extra_of_entry(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    actor: u32,
    target: u32,
    form: u32,
    set_owner: u8,
    entry: u32,
    extra: u32,
) {
    let worn = e.inline_helper().call(0x004b_ddd0, &args![entry, 0]).bool();
    if worn {
        let given = e.with_stack(2, |e, flags| {
            let removed = flags.addr();
            let matched = flags.addr() + 1;
            e.mem.set_u8(removed, 0);
            e.mem.set_u8(matched, 0);
            let is_actor = e.vcall(actor, 0x100, &args![]).bool();
            let number = entry_number(e, entry);
            typed_call!(
                crate::forms::FAMILY,
                0x004c_0cf0,
                crate::forms::actor_inventory::unequip_item(
                    e,
                    crate::word_as(this),
                    crate::word_as(removed),
                    crate::word_as(form),
                    crate::word_as(number),
                    crate::word_as(if is_actor { actor } else { 0 }),
                    crate::word_as(extra),
                    crate::word_as(0),
                    crate::word_as(0),
                    crate::word_as(entry),
                    crate::word_as(matched)
                )
            )
            .into_ret()
            .bool();
            e.mem.u8(matched) != 0
        });
        if given {
            return;
        }
    }
    let held = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8770,
        crate::extra_data::access::count(e, crate::word_as(extra))
    )
    .into_ret()
    .u16() as i16 as i32;
    typed_call!(
        crate::forms::FAMILY,
        0x004c_37d0,
        crate::forms::actor_inventory::remove_items(
            e,
            crate::word_as(this),
            crate::word_as(actor),
            crate::word_as(form),
            crate::word_as(set_owner),
            crate::word_as(held),
            crate::word_as(extra),
            crate::word_as(0),
            crate::word_as(target),
            crate::word_as(0),
            crate::word_as(0),
            crate::word_as(1),
            crate::word_as(0),
            crate::word_as(entry)
        )
    )
    .into_ret()
    .u32();
}

// Typed from 004ce380
/// Moves the owner's items to `target` and returns the sum of their
/// values as a float. It first walks the container's objects, then the
/// changes' entries; leveled items, items of an unplayable biped form,
/// items in the form list `skip_list` (when not null), items whose type is
/// not `type_filter` (when that is not negative) and entries the changes
/// hold for the container's forms are left out. The player's equipped
/// worn items stay with the player (through `fn_004c0cf0`). Each extra list
/// of an item is given on its own (`fn_004c37d0`), with `set_owner` or
/// `flag_b` the owner of the owner's base form is set on lists without one,
/// with `strip_owner` the owner is removed, and a rest of the plain count
/// is given with the entry. When the target is the player a message
/// "N name(s)" is shown for each (`quiet` turns it off, `announce_taken_item`).
/// The value of an item is its form value times the number; the sum is a
/// 32-bit float. The C++ exception frame is not translated.
#[allow(clippy::too_many_arguments)]
pub fn fn_004ce380(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    actor: u32,
    target: u32,
    set_owner: u8,
    flag_b: u8,
    strip_owner: u8,
    quiet: u8,
    type_filter: i32,
    skip_list: u32,
) -> f32 {
    let mut total = 0.0f32;
    let has_skip = skip_list != 0;
    let container = typed_call!(
        crate::dispatch::FAMILY,
        0x004b_ffb0,
        crate::dispatch::refs::container_of(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let mut node = typed_call!(
        crate::ai::FAMILY,
        0x0071_7e50,
        crate::ai::baseprocess::fn_00717e50(e, crate::word_as(container))
    )
    .into_ret()
    .u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let object = list_item(e, node);
        let form = e.mem.u32(object + 4);
        let leveled = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                crate::word_as(0u32),
                crate::word_as(TYPE_TES_BOUND_OBJECT),
                crate::word_as(TYPE_TES_LEV_ITEM),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        let biped = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_0db0,
            crate::forms::biped::model_of(e, crate::word_as(form))
        )
        .addr();
        let skipped = (has_skip && form_in_skip_list(e, skip_list, form))
            || (type_filter > -1 && form != 0 && form_type_of(e, form) as i32 != type_filter);
        if skipped {
            node = list_next(e, node);
            continue;
        }
        let player = e.global::<u32>(PLAYER_GLOBAL);
        if e.vcall(form, 0x94, &args![]).bool() && actor == player {
            let entry = typed_call!(
                crate::dispatch::FAMILY,
                0x004b_fba0,
                crate::dispatch::refs::entry_for(
                    e,
                    crate::word_as(this),
                    crate::word_as(form),
                    crate::word_as(1),
                    crate::word_as(0)
                )
            )
            .into_ret()
            .u32();
            if entry != 0 && e.inline_helper().call(0x004b_ddd0, &args![entry, 0]).bool() {
                let object = list_item(e, node);
                let object_form = e.mem.u32(object + 4);
                let container = typed_call!(
                    crate::dispatch::FAMILY,
                    0x004b_ffb0,
                    crate::dispatch::refs::container_of(e, crate::word_as(this))
                )
                .into_ret()
                .u32();
                let held = typed_call!(
                    crate::forms::FAMILY,
                    0x0048_2a90,
                    crate::forms::record_values::tes_container_get_object_count(
                        e,
                        crate::word_as(container),
                        crate::word_as(object_form)
                    )
                )
                .into_ret()
                .i32();
                let number = entry_number(e, entry).wrapping_add(held);
                e.with_stack(4, |e, removed| {
                    e.mem.set_u8(removed.addr(), 0);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x004c_0cf0,
                        crate::forms::actor_inventory::unequip_item(
                            e,
                            crate::word_as(this),
                            crate::word_as(removed.addr()),
                            crate::word_as(form),
                            crate::word_as(number),
                            crate::word_as(actor),
                            crate::word_as(0),
                            crate::word_as(0),
                            crate::word_as(0),
                            crate::word_as(0),
                            crate::word_as(0)
                        )
                    )
                    .into_ret()
                    .bool();
                });
            }
            node = list_next(e, node);
            continue;
        }
        let takes = form != 0
            && leveled == 0
            && (biped == 0
                || typed_call!(
                    crate::forms::FAMILY,
                    0x0048_0d90,
                    crate::forms::fields::tes_biped_model_form_get_playable(
                        e,
                        crate::word_as(biped)
                    )
                )
                .into_ret()
                .bool());
        if !takes {
            node = list_next(e, node);
            continue;
        }
        let mut entry = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_fba0,
            crate::dispatch::refs::entry_for(
                e,
                crate::word_as(this),
                crate::word_as(form),
                crate::word_as(1),
                crate::word_as(0)
            )
        )
        .into_ret()
        .u32();
        if entry != 0 && e.inline_helper().call(0x004b_cb70, &args![entry]).bool() {
            node = list_next(e, node);
            continue;
        }
        let mut remaining = 0i32;
        let object = list_item(e, node);
        let object_form = e.mem.u32(object + 4);
        let container = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_ffb0,
            crate::dispatch::refs::container_of(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let mut in_container = typed_call!(
            crate::forms::FAMILY,
            0x0048_2a90,
            crate::forms::record_values::tes_container_get_object_count(
                e,
                crate::word_as(container),
                crate::word_as(object_form)
            )
        )
        .into_ret()
        .i32();
        if in_container < 0 {
            in_container = in_container.wrapping_mul(-1);
        }
        if entry != 0 {
            remaining = entry_number(e, entry)
                .wrapping_add(in_container)
                .wrapping_add(remaining);
        } else {
            remaining = remaining.wrapping_add(in_container);
        }
        if remaining <= 0 {
            node = list_next(e, node);
            continue;
        }
        let value = typed_call!(
            crate::forms::FAMILY,
            0x0048_e8a0,
            crate::forms::inventory_updates::tes_value_form_get_form_value(e, crate::word_as(form))
        )
        .into_ret()
        .i32();
        total = ((value.wrapping_mul(remaining) as f64) + (total as f64)) as f32;
        if entry != 0 && e.mem.u32(entry) != 0 && {
            let head = e.mem.u32(entry);
            typed_call!(
                crate::ai::FAMILY,
                0x005a_e380,
                crate::ai::vats::vats_get_count(e, crate::word_as(head))
            )
            .into_ret()
            .u32()
                != 0
        } {
            let mut list_node = e.mem.u32(entry);
            if list_node != 0 && list_item(e, list_node) != 0 {
                let mut single = false;
                while list_node != 0 && list_item(e, list_node) != 0 && !single {
                    let mut extra = list_item(e, list_node);
                    if typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0040_fe20,
                        crate::cell_refs::extra_list::items_in_list(e, crate::word_as(extra))
                    )
                    .into_ret()
                    .u32()
                        < 1
                    {
                        list_node = drop_empty_extra(e, entry, list_node);
                        continue;
                    }
                    let mut multi = false;
                    let head = e.mem.u32(entry);
                    if typed_call!(
                        crate::ai::FAMILY,
                        0x005a_e380,
                        crate::ai::vats::vats_get_count(e, crate::word_as(head))
                    )
                    .into_ret()
                    .u32()
                        > 1
                    {
                        multi = true;
                    } else {
                        single = true;
                    }
                    let owner = removal_owner(e, actor);
                    extra =
                        prepare_taken_extra(e, form, extra, owner, set_owner, flag_b, strip_owner);
                    let held = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8770,
                        crate::extra_data::access::count(e, crate::word_as(extra))
                    )
                    .into_ret()
                    .u16() as i16 as i32;
                    remaining = remaining.wrapping_sub(held);
                    give_extra_of_entry(e, this, actor, target, form, set_owner, entry, extra);
                    if single {
                        entry = 0;
                        list_node = 0;
                    } else if multi {
                        list_node = e.mem.u32(entry);
                    } else {
                        list_node = list_next(e, list_node);
                    }
                }
            }
        }
        if remaining > 0 {
            if set_owner == 0 && flag_b == 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x004c_37d0,
                    crate::forms::actor_inventory::remove_items(
                        e,
                        crate::word_as(this),
                        crate::word_as(actor),
                        crate::word_as(form),
                        crate::word_as(set_owner),
                        crate::word_as(remaining),
                        crate::word_as(0),
                        crate::word_as(0),
                        crate::word_as(target),
                        crate::word_as(0),
                        crate::word_as(0),
                        crate::word_as(1),
                        crate::word_as(0),
                        crate::word_as(0)
                    )
                )
                .into_ret()
                .u32();
            } else {
                let created = new_item_change(e, form, remaining as u32);
                let extra_list = reference_extra_list(e, actor);
                let mut owner = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_16f0,
                    crate::extra_data::followers::lev_crea_original_base(
                        e,
                        crate::word_as(extra_list)
                    )
                )
                .into_ret()
                .u32();
                if owner == 0 {
                    owner = reference_base_form(e, actor);
                }
                typed_call!(
                    crate::forms::FAMILY,
                    0x004b_d5c0,
                    crate::forms::inventory_stacks::set_mod_flag(
                        e,
                        crate::word_as(created),
                        crate::word_as(owner)
                    )
                );
                let head = e.mem.u32(created);
                let extra = list_item(e, head);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_9ad0,
                    crate::extra_data::access::set_count(
                        e,
                        crate::word_as(extra),
                        crate::word_as(remaining as u32 & 0xffff)
                    )
                );
                let held = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8770,
                    crate::extra_data::access::count(e, crate::word_as(extra))
                )
                .into_ret()
                .u16() as i16 as i32;
                typed_call!(
                    crate::forms::FAMILY,
                    0x004c_37d0,
                    crate::forms::actor_inventory::remove_items(
                        e,
                        crate::word_as(this),
                        crate::word_as(actor),
                        crate::word_as(form),
                        crate::word_as(set_owner),
                        crate::word_as(held),
                        crate::word_as(extra),
                        crate::word_as(0),
                        crate::word_as(target),
                        crate::word_as(0),
                        crate::word_as(0),
                        crate::word_as(1),
                        crate::word_as(0),
                        crate::word_as(0)
                    )
                )
                .into_ret()
                .u32();
            }
            announce_if_player(e, target, form, quiet, remaining, remaining, 0);
        }
        node = list_next(e, node);
    }
    let mut node = e.mem.u32(this.addr());
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let mut taken = false;
        let mut entry = list_item(e, node);
        if has_skip {
            let entry_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
            if form_in_skip_list(e, skip_list, entry_form) {
                node = list_next(e, node);
                continue;
            }
        }
        if type_filter > -1 && entry != 0 {
            let entry_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
            if form_type_of(e, entry_form) as i32 != type_filter {
                node = list_next(e, node);
                continue;
            }
        }
        if entry == 0 {
            node = list_next(e, node);
            continue;
        }
        let entry_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
        let biped = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_0db0,
            crate::forms::biped::model_of(e, crate::word_as(entry_form))
        )
        .addr();
        if biped != 0
            && !typed_call!(
                crate::forms::FAMILY,
                0x0048_0d90,
                crate::forms::fields::tes_biped_model_form_get_playable(e, crate::word_as(biped))
            )
            .into_ret()
            .bool()
        {
            node = list_next(e, node);
            continue;
        }
        if !e.inline_helper().call(0x004b_cb70, &args![entry]).bool()
            && typed_call!(
                crate::dispatch::FAMILY,
                0x004b_ffb0,
                crate::dispatch::refs::container_of(e, crate::word_as(this))
            )
            .into_ret()
            .u32()
                != 0
        {
            let entry_form = e.mem.u32(entry + 8);
            let container = typed_call!(
                crate::dispatch::FAMILY,
                0x004b_ffb0,
                crate::dispatch::refs::container_of(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::forms::FAMILY,
                0x0048_1eb0,
                crate::forms::record_values::tescontainer_test_offset(
                    e,
                    crate::word_as(container),
                    crate::word_as(entry_form)
                )
            )
            .into_ret()
            .bool()
            {
                node = list_next(e, node);
                continue;
            }
        }
        let entry_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
        let player = e.global::<u32>(PLAYER_GLOBAL);
        if e.vcall(entry_form, 0x94, &args![]).bool() && actor == player {
            if entry != 0 && e.inline_helper().call(0x004b_ddd0, &args![entry, 0]).bool() {
                let number = entry_number(e, entry);
                let worn_flag = e.inline_helper().call(0x004b_ddd0, &args![entry, 1]).bool() as u8;
                let entry_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
                e.with_stack(4, |e, removed| {
                    e.mem.set_u8(removed.addr(), 0);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x004c_0cf0,
                        crate::forms::actor_inventory::unequip_item(
                            e,
                            crate::word_as(this),
                            crate::word_as(removed.addr()),
                            crate::word_as(entry_form),
                            crate::word_as(number),
                            crate::word_as(actor),
                            crate::word_as(0),
                            crate::word_as(worn_flag),
                            crate::word_as(1),
                            crate::word_as(0),
                            crate::word_as(0)
                        )
                    )
                    .into_ret()
                    .bool();
                });
            }
            node = list_next(e, node);
            continue;
        }
        if entry == 0 || entry_number(e, entry) <= 0 {
            node = list_next(e, node);
            continue;
        }
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
        let value = typed_call!(
            crate::forms::FAMILY,
            0x0048_e8a0,
            crate::forms::inventory_updates::tes_value_form_get_form_value(e, crate::word_as(form))
        )
        .into_ret()
        .i32();
        total = ((value.wrapping_mul(entry_number(e, entry)) as f64) + (total as f64)) as f32;
        let mut in_container = 0i32;
        let container = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_ffb0,
            crate::dispatch::refs::container_of(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        if container != 0 && entry != 0 {
            let entry_form = e.mem.u32(entry + 8);
            let container = typed_call!(
                crate::dispatch::FAMILY,
                0x004b_ffb0,
                crate::dispatch::refs::container_of(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            in_container = typed_call!(
                crate::forms::FAMILY,
                0x0048_2a90,
                crate::forms::record_values::tes_container_get_object_count(
                    e,
                    crate::word_as(container),
                    crate::word_as(entry_form)
                )
            )
            .into_ret()
            .i32();
        }
        let mut remaining = in_container.wrapping_add(entry_number(e, entry));
        let mut list_node = e.mem.u32(entry);
        if list_node == 0 || list_item(e, list_node) == 0 {
            let owner = removal_owner(e, actor);
            let mut extra = 0u32;
            if (set_owner != 0 || flag_b != 0)
                && !typed_call!(
                    crate::forms::FAMILY,
                    0x0048_1f10,
                    crate::forms::methods::tes_container_is_gold(e, crate::word_as(form))
                )
                .into_ret()
                .bool()
            {
                extra = new_extra_list(e);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_9700,
                    crate::extra_data::access::set_ownership(
                        e,
                        crate::word_as(extra),
                        crate::word_as(owner)
                    )
                );
            }
            let number = entry_number(e, entry);
            typed_call!(
                crate::forms::FAMILY,
                0x004c_37d0,
                crate::forms::actor_inventory::remove_items(
                    e,
                    crate::word_as(this),
                    crate::word_as(actor),
                    crate::word_as(form),
                    crate::word_as(set_owner),
                    crate::word_as(number),
                    crate::word_as(extra),
                    crate::word_as(0),
                    crate::word_as(target),
                    crate::word_as(0),
                    crate::word_as(0),
                    crate::word_as(1),
                    crate::word_as(0),
                    crate::word_as(if taken { 0 } else { entry })
                )
            )
            .into_ret()
            .u32();
            announce_if_player(e, target, form, quiet, number, number, 0);
            node = e.mem.u32(this.addr());
            continue;
        }
        let mut single = false;
        let mut run_final = true;
        'extras: loop {
            loop {
                if list_node == 0 || list_item(e, list_node) == 0 || single {
                    run_final = false;
                    break 'extras;
                }
                let mut extra = list_item(e, list_node);
                let count = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8770,
                    crate::extra_data::access::count(e, crate::word_as(extra))
                )
                .into_ret()
                .u16() as i16 as i32;
                if count < 1 {
                    break;
                }
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_fe20,
                    crate::cell_refs::extra_list::items_in_list(e, crate::word_as(extra))
                )
                .into_ret()
                .u32()
                    < 1
                {
                    list_node = drop_empty_extra(e, entry, list_node);
                    continue;
                }
                if typed_call!(
                    crate::ai::FAMILY,
                    0x005a_e380,
                    crate::ai::vats::vats_get_count(e, crate::word_as(list_node))
                )
                .into_ret()
                .u32()
                    <= 1
                {
                    single = true;
                }
                let owner = removal_owner(e, actor);
                extra = prepare_taken_extra(e, form, extra, owner, set_owner, flag_b, strip_owner);
                if extra != 0 {
                    let held = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8770,
                        crate::extra_data::access::count(e, crate::word_as(extra))
                    )
                    .into_ret()
                    .u16() as i16 as i32;
                    remaining = remaining.wrapping_sub(held);
                    let held = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8770,
                        crate::extra_data::access::count(e, crate::word_as(extra))
                    )
                    .into_ret()
                    .u16() as i16 as i32;
                    typed_call!(
                        crate::forms::FAMILY,
                        0x004c_37d0,
                        crate::forms::actor_inventory::remove_items(
                            e,
                            crate::word_as(this),
                            crate::word_as(actor),
                            crate::word_as(form),
                            crate::word_as(set_owner),
                            crate::word_as(held),
                            crate::word_as(extra),
                            crate::word_as(0),
                            crate::word_as(target),
                            crate::word_as(0),
                            crate::word_as(0),
                            crate::word_as(1),
                            crate::word_as(0),
                            crate::word_as(entry)
                        )
                    )
                    .into_ret()
                    .u32();
                    taken = true;
                    announce_if_player(e, target, form, quiet, remaining, 0, extra);
                }
                entry = typed_call!(
                    crate::dispatch::FAMILY,
                    0x004b_fba0,
                    crate::dispatch::refs::entry_for(
                        e,
                        crate::word_as(this),
                        crate::word_as(form),
                        crate::word_as(1),
                        crate::word_as(0)
                    )
                )
                .into_ret()
                .u32();
                if remaining <= 0 && entry == 0 {
                    node = e.mem.u32(this.addr());
                } else if remaining <= 0 && entry != 0 {
                    node = list_next(e, node);
                }
                if entry == 0 || remaining <= 0 {
                    list_node = 0;
                } else {
                    list_node = e.mem.u32(entry);
                }
            }
            list_node = list_next(e, list_node);
            if list_node == 0 {
                break;
            }
        }
        if run_final {
            let number = e.mem.u32(entry + 4) as i32;
            typed_call!(
                crate::forms::FAMILY,
                0x004c_37d0,
                crate::forms::actor_inventory::remove_items(
                    e,
                    crate::word_as(this),
                    crate::word_as(actor),
                    crate::word_as(form),
                    crate::word_as(set_owner),
                    crate::word_as(number),
                    crate::word_as(0),
                    crate::word_as(0),
                    crate::word_as(target),
                    crate::word_as(0),
                    crate::word_as(0),
                    crate::word_as(1),
                    crate::word_as(0),
                    crate::word_as(entry)
                )
            )
            .into_ret()
            .u32();
            taken = true;
            // The number is shown as it is after the removal (4cf09b, 4cf09e). The
            // exe reads it even when the removal deleted the entry; that only
            // happens to one whose number is 0, which its destructor (004bc5f0)
            // leaves in place, so a deleted entry shows 0 here without the read.
            let shown = if changes_hold_entry(e, this, entry) {
                e.mem.u32(entry + 4) as i32
            } else {
                0
            };
            announce_if_player(e, target, form, quiet, remaining, shown, 0);
            remaining = 0;
            node = e.mem.u32(this.addr());
        }
        if remaining > 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x004c_37d0,
                crate::forms::actor_inventory::remove_items(
                    e,
                    crate::word_as(this),
                    crate::word_as(actor),
                    crate::word_as(form),
                    crate::word_as(set_owner),
                    crate::word_as(remaining),
                    crate::word_as(0),
                    crate::word_as(0),
                    crate::word_as(target),
                    crate::word_as(0),
                    crate::word_as(0),
                    crate::word_as(1),
                    crate::word_as(0),
                    crate::word_as(if taken { 0 } else { entry })
                )
            )
            .into_ret()
            .u32();
            node = e.mem.u32(this.addr());
            announce_if_player(e, target, form, quiet, remaining, remaining, 0);
        }
    }
    total
}

// Constants of the fourth session (functions 004d0650 to 0076b630).

/// `00403e20` (`__thiscall`) on a game setting object: the address of the
/// setting's float value (the same accessor `KARMA_REWARD_OBJECT` names).
pub(crate) const SETTING_FLOAT_ADDRESS: u32 = 0x0040_3e20;
/// The setting objects `fn_004d0900` reads: the multiplier applied to light
/// items and the weight limit under which it applies.
pub(crate) const LIGHT_WEIGHT_FACTOR_SETTING: u32 = 0x011c_64a8;
pub(crate) const LIGHT_WEIGHT_LIMIT_SETTING: u32 = 0x011c_6478;
/// `10.0` as a double: the weapon weight from which the entry point 0x49
/// (weapon weight modifier) applies.
pub(crate) const HEAVY_WEAPON_WEIGHT: u32 = 0x0102_0758;
/// `TESWeightForm::GetFormWeight(form, withMods)` (Xbox PDB, `__cdecl`).
pub(crate) const WEIGHT_FORM_GET_WEIGHT: u32 = 0x0048_ebc0;
/// Numbers of `HandleEntryPoint` the weight code uses (not named here):
/// 0x37 switches the light item factor on, 0x49 modifies a weapon's weight.
pub(crate) const ENTRY_POINT_LIGHT_ITEMS: u32 = 0x37;
pub(crate) const ENTRY_POINT_WEAPON_WEIGHT: u32 = 0x49;
/// `008ba2f0(object, 0x2e, previous, current, 0)` (`__cdecl`, floats passed
/// as one word each): called on the sub-object at +0xa4 of the owner actor
/// with the old weight and the change.
pub(crate) const ACTOR_WEIGHT_CHANGED: u32 = 0x008b_a2f0;
/// Virtual slot 0x94 of a form (a bool the weight code tests to skip it).
pub(crate) const FORM_EXCLUDED_SLOT: u32 = 0x94;
/// Form type bytes the weight code compares: weapon (0x28) and 0x18.
pub(crate) const FORM_TYPE_WEAPON: u32 = 0x28;
pub(crate) const FORM_TYPE_ARMOR: u32 = 0x18;

/// `HandleEntryPoint(kind, actor, &value)` with `value` starting at `initial`;
/// returns the float the entry point left in it.
fn entry_point_float(e: &mut Engine, kind: u32, actor: u32, initial: f32) -> f32 {
    e.with_stack(4, |e, slot| {
        e.mem.set_f32(slot.addr(), initial);
        e.call(HANDLE_ENTRY_POINT, &args![kind, actor, slot]);
        e.mem.f32(slot.addr())
    })
}

/// A weapon weight with the weapon weight modifier (entry point 0x49 of the
/// player) applied from `HEAVY_WEAPON_WEIGHT` up.
fn heavy_weapon_adjusted(e: &mut Engine, weight: f32) -> f32 {
    let limit = e.global::<f64>(HEAVY_WEAPON_WEIGHT);
    if (weight as f64) >= limit {
        let player = e.global::<u32>(PLAYER_GLOBAL);
        let factor = entry_point_float(e, ENTRY_POINT_WEAPON_WEIGHT, player, 1.0);
        return (weight as f64 * factor as f64) as f32;
    }
    weight
}

/// The weight `004d0900` caches (`FLD`/`FSTP` at `0x4D0EDA`).
fn stored_weight(_e: &mut Engine, total: f32) -> f32 {
    total
}

// Typed from 004d0900
/// The total weight the owner carries (the map has no name), cached in
/// `fcontainerweight` and recomputed only when that is `-1.0`. Walks the owner
/// container's objects (an object with a changes entry counts the entry's
/// number plus its own; weapons use the weight with mods, scaled by entry
/// point 0x49 from 10.0 up), then the changes' entries the container does not
/// list (weapons with an active mod of action 4 are weighed per stack with the
/// modded weight). With the entry point 0x37 above zero, weights at or under
/// the limit setting are multiplied by the factor setting. A worn armor piece
/// of an actor owner counts once at full weight. When the weight was
/// recomputed for an actor, its sub-object at +0xa4 is told the old weight and
/// the change (`008ba2f0`). Returns the cached weight (an `f32` in ST0).
pub fn fn_004d0900(e: &mut Engine, this: Ptr<InventoryChanges>, with_mods: u8) -> f32 {
    let mut actor = 0u32;
    let owner = e.get(this, InventoryChanges::pRef).addr();
    if e.vcall(owner, 0x100, &args![]).bool() {
        actor = e.get(this, InventoryChanges::pRef).addr();
    }
    let light_bonus = entry_point_float(e, ENTRY_POINT_LIGHT_ITEMS, actor, 0.0);
    let factor_address = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(LIGHT_WEIGHT_FACTOR_SETTING))
    )
    .into_ret()
    .u32();
    let factor = e.mem.f32(factor_address);
    let limit_address = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(LIGHT_WEIGHT_LIMIT_SETTING))
    )
    .into_ret()
    .u32();
    let limit = e.mem.f32(limit_address);
    let light_items = 0.0 < light_bonus;
    if e.get(this, InventoryChanges::fcontainerweight) as f64 != e.global::<f64>(MINUS_ONE_DOUBLE) {
        return e.get(this, InventoryChanges::fcontainerweight);
    }
    let mut total = 0.0f32;
    let mut mod_weight = 0.0f32;
    let container = typed_call!(
        crate::dispatch::FAMILY,
        0x004b_ffb0,
        crate::dispatch::refs::container_of(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let mut node = typed_call!(
        crate::ai::FAMILY,
        0x0071_7e50,
        crate::ai::baseprocess::fn_00717e50(e, crate::word_as(container))
    )
    .into_ret()
    .u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let object = list_item(e, node);
        let form = e.mem.u32(object + 4);
        let entry = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_fba0,
            crate::dispatch::refs::entry_for(
                e,
                crate::word_as(this),
                crate::word_as(form),
                crate::word_as(1),
                crate::word_as(0)
            )
        )
        .into_ret()
        .u32();
        if !e.vcall(form, FORM_EXCLUDED_SLOT, &args![]).bool() {
            let mut weight;
            if form_type_of(e, form) == FORM_TYPE_WEAPON && entry != 0 {
                let with_mod = e.call(0x004b_da70, &args![entry, 4]).bool();
                weight = e
                    .inline_helper()
                    .call(0x004b_e380, &args![form, with_mod as u8])
                    .f32();
                weight = heavy_weapon_adjusted(e, weight);
            } else {
                weight = e
                    .call(WEIGHT_FORM_GET_WEIGHT, &args![form, with_mods as u32])
                    .f32();
            }
            if weight as f64 == e.global::<f64>(MINUS_ONE_DOUBLE) {
                weight = 0.0;
            }
            if light_items && weight <= limit {
                weight = (weight as f64 * factor as f64) as f32;
            }
            let object = list_item(e, node);
            let count = e.mem.u32(object) as i32;
            if entry == 0 {
                total = (x87_step(count as f64) * weight as f64 + total as f64).single();
            } else {
                let number = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry))
                    .into_ret()
                    .i32()
                    .wrapping_add(count);
                if number != 0 {
                    total = (x87_step(number as f64) * weight as f64 + total as f64).single();
                }
            }
        }
        node = list_next(e, node);
    }
    let mut node = e.mem.u32(this.addr());
    while node != 0
        && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
        && list_item(e, node) != 0
    {
        let mut is_weapon = false;
        let entry = list_item(e, node);
        let form = e.mem.u32(entry + 8);
        if form != 0 {
            let mut weight;
            let container = typed_call!(
                crate::dispatch::FAMILY,
                0x004b_ffb0,
                crate::dispatch::refs::container_of(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            if container != 0
                && typed_call!(
                    crate::forms::FAMILY,
                    0x0048_1eb0,
                    crate::forms::record_values::tescontainer_test_offset(
                        e,
                        crate::word_as(container),
                        crate::word_as(form)
                    )
                )
                .into_ret()
                .bool()
            {
                node = list_next(e, node);
                continue;
            }
            if e.vcall(form, FORM_EXCLUDED_SLOT, &args![]).bool() {
                node = list_next(e, node);
                continue;
            }
            if form_type_of(e, form) == FORM_TYPE_WEAPON {
                is_weapon = true;
                let with_mod = e.call(0x004b_da70, &args![entry, 4]).bool();
                mod_weight = e
                    .inline_helper()
                    .call(0x004b_e380, &args![form, with_mod as u8])
                    .f32();
                weight = e
                    .call(WEIGHT_FORM_GET_WEIGHT, &args![form, with_mods as u32])
                    .f32();
                weight = heavy_weapon_adjusted(e, weight);
                mod_weight = heavy_weapon_adjusted(e, mod_weight);
            } else {
                weight = e
                    .call(WEIGHT_FORM_GET_WEIGHT, &args![form, with_mods as u32])
                    .f32();
            }
            if weight as f64 > e.global::<f64>(ZERO_DOUBLE) {
                if light_items && weight <= limit {
                    weight = (weight as f64 * factor as f64) as f32;
                }
                if light_items && mod_weight <= limit {
                    mod_weight = (mod_weight as f64 * factor as f64) as f32;
                }
                let armor = if form_type_of(e, form) == FORM_TYPE_ARMOR {
                    form
                } else {
                    0
                };
                let mut count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry))
                    .into_ret()
                    .i32();
                let lists = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
                if lists != 0
                    && is_weapon
                    && e.inline_helper()
                        .call(0x004b_c8f0, &args![entry, true])
                        .i32()
                        >= 1
                {
                    let weapon = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
                    let mut modded = 0i32;
                    let mut cursor =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
                    while cursor != 0 {
                        let extra = list_item(e, cursor);
                        if extra != 0
                            && typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_8ba0,
                                crate::extra_data::access::has_weapon_mods(
                                    e,
                                    crate::word_as(extra)
                                )
                            )
                            .into_ret()
                            .bool()
                        {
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
                                        == 4
                                {
                                    let held = typed_call!(
                                        crate::extra_data::FAMILY,
                                        0x0041_8770,
                                        crate::extra_data::access::count(e, crate::word_as(extra))
                                    )
                                    .into_ret()
                                    .u16() as i16
                                        as i32;
                                    modded = modded.wrapping_add(held);
                                }
                            }
                        }
                        cursor = list_next(e, cursor);
                    }
                    weight = (x87_step(count.wrapping_sub(modded) as f64) * weight as f64
                        + x87_step(modded as f64) * mod_weight as f64)
                        .single();
                } else if is_weapon {
                    weight = (count as f64 * weight as f64) as f32;
                }
                if actor != 0
                    && armor != 0
                    && e.inline_helper().call(0x004b_ddd0, &args![entry, 0]).bool()
                    && count > 0
                {
                    total = (total as f64 + weight as f64) as f32;
                    count -= 1;
                }
                if count > 0 && !is_weapon {
                    total = (x87_step(count as f64) * weight as f64 + total as f64).single();
                } else if count != 0 {
                    total = (total as f64 + weight as f64) as f32;
                }
            }
        }
        node = list_next(e, node);
    }
    let stored = stored_weight(e, total);
    e.set(this, InventoryChanges::fcontainerweight, stored);
    if actor != 0 {
        let sub_object = actor + 0xa4;
        let previous = e.get(this, InventoryChanges::fpreviousContainerWeight);
        let current = e.get(this, InventoryChanges::fcontainerweight);
        let difference = (current as f64 - previous as f64) as f32;
        engine_core::typed_call!(crate::ai::FAMILY, 0x008b_a2f0, crate::ai::actor_p6::surprised_message(e, crate::word_as(sub_object), crate::word_as(0x2eu32), crate::word_as(previous.to_bits())); words sub_object, 0x2eu32, previous.to_bits() ; unused difference.to_bits(), 0u32);
    }
    e.get(this, InventoryChanges::fcontainerweight)
}

/// `TESObject` type descriptor (`.?AVTESObject@@`) and the word at +0x7bc of
/// the player character `fn_004d1360` tests.
pub(crate) const TYPE_TES_OBJECT: u32 = 0x0118_3128;

// Typed from 004d1180
/// The weight of the worn items of the changes (the map has no name): the
/// entries that have a worn extra list (`GetWorn(0)`) and are not of form type
/// 0x29, each at its weight (weapons with the weapon weight modifier) times
/// the number the container holds (`fn_004c8f30`), but a weapon the actor's
/// process says is the same form for both its virtual 0x148 and 0x14c
/// results counts once. Returns the `f32` total (ST0). `actor` is the stack
/// word.
pub fn fn_004d1180(e: &mut Engine, this: Ptr<InventoryChanges>, actor: u32) -> f32 {
    let mut total = 0.0f32;
    let mut node = e.mem.u32(this.addr());
    while node != 0
        && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
        && list_item(e, node) != 0
    {
        let entry = list_item(e, node);
        let form = e.mem.u32(entry + 8);
        if e.inline_helper().call(0x004b_ddd0, &args![entry, 0]).bool()
            && form_type_of(e, form) != 0x29
        {
            let mut weight;
            if form_type_of(e, form) == FORM_TYPE_WEAPON {
                let with_mod = e.call(0x004b_da70, &args![entry, 4]).bool();
                weight = e
                    .inline_helper()
                    .call(0x004b_e380, &args![form, with_mod as u8])
                    .f32();
                weight = heavy_weapon_adjusted(e, weight);
            } else {
                let player = e.global::<u32>(PLAYER_GLOBAL);
                let mode = typed_call!(
                    crate::game_update::FAMILY,
                    0x004d_1360,
                    crate::game_update::readers::weight_mode_one(e, crate::word_as(player))
                )
                .into_ret()
                .bool();
                weight = e
                    .call(WEIGHT_FORM_GET_WEIGHT, &args![form, mode as u32])
                    .f32();
            }
            let entry_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
            let mut count = typed_call!(
                crate::dispatch::FAMILY,
                0x004c_8f30,
                crate::dispatch::refs::item_count(
                    e,
                    crate::word_as(this),
                    crate::word_as(entry_form)
                )
            )
            .into_ret()
            .i32();
            if form_type_of(e, form) == FORM_TYPE_ARMOR {
                // The result of this cast is not used.
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_43fb,
                    crate::crt::rtti::rt_dyn_cast(
                        e,
                        crate::word_as(form),
                        crate::word_as(0u32),
                        crate::word_as(TYPE_TES_OBJECT),
                        crate::word_as(TYPE_TES_OBJECT_ARMO),
                        crate::word_as(0u32)
                    )
                );
            } else if form_type_of(e, form) == FORM_TYPE_WEAPON {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                if process != 0 {
                    let first = e.vcall(process, 0x148, &args![]).u32();
                    let second = e.vcall(process, 0x14c, &args![]).u32();
                    if first != 0
                        && second != 0
                        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, first))
                            == typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, second))
                    {
                        count = 1;
                    }
                }
            }
            total = (x87_step(count as f64) * weight as f64 + total as f64).single();
        }
        node = list_next(e, node);
    }
    total
}

/// `0046e8c0` (`__thiscall` on a weapon form): a test the inventory item
/// filters use on weapons; the map has no name for it.
pub(crate) const WEAPON_FILTER_TEST: u32 = 0x0046_e8c0;
/// `0047bb50(itemForm, form)` (`__cdecl`): the test `GetRepairItemGroup`
/// asks about each item's form.
pub(crate) const REPAIR_ITEM_TEST: u32 = 0x0047_bb50;
/// The form type byte of a mod object (0x67).
pub(crate) const FORM_TYPE_WEAPON_MOD: u32 = 0x67;

/// The filter the item iterations of `fn_004d4530` and `fn_004d4830` apply
/// when bit 0 of their flags is set: a form is skipped when its virtual 0x94
/// says so, when it is a biped model that is not playable, or when it is a
/// weapon that `0046e8c0` rejects.
fn skipped_by_item_filter(e: &mut Engine, form: u32) -> bool {
    if e.vcall(form, FORM_EXCLUDED_SLOT, &args![]).bool() {
        return true;
    }
    let biped = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_0db0,
        crate::forms::biped::model_of(e, crate::word_as(form))
    )
    .addr();
    if biped != 0
        && !typed_call!(
            crate::forms::FAMILY,
            0x0048_0d90,
            crate::forms::fields::tes_biped_model_form_get_playable(e, crate::word_as(biped))
        )
        .into_ret()
        .bool()
    {
        return true;
    }
    form_type_of(e, form) == FORM_TYPE_WEAPON
        && typed_call!(
            crate::forms::FAMILY,
            0x0046_e8c0,
            crate::forms::fields::tesdatahandler_test_bit_5_at_100(e, crate::word_as(form))
        )
        .into_ret()
        .u8()
            != 0
}

// Typed from 004d4830
/// The next item stack of the owner's inventory for the resumable iteration
/// state `iterator` (an `ItemChange` followed by the container node at +0xc,
/// the changes node at +0x10 and the finished byte at +0x14), written into
/// the iterator itself and stored in `*out`; false when the iteration is
/// over. Like `fn_004d4530` it first gives the container objects without a
/// changes entry (the iterator's lists cleared, the object's count and form),
/// then the entries of the changes (sharing the entry's lists, with the
/// number plus what the container holds when that is above 0). Bit 0 of
/// `flags` applies `skipped_by_item_filter`.
pub fn fn_004d4830(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    iterator: u32,
    out: u32,
    flags: u32,
) -> bool {
    if e.mem.u8(iterator + 0x14) != 0 {
        return false;
    }
    if e.mem.u32(iterator + 0xc) == 0 && e.mem.u32(iterator + 0x10) == 0 {
        let container = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_ffb0,
            crate::dispatch::refs::container_of(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let node = typed_call!(
            crate::ai::FAMILY,
            0x0071_7e50,
            crate::ai::baseprocess::fn_00717e50(e, crate::word_as(container))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(iterator + 0xc, node);
    }
    if e.mem.u32(iterator + 0xc) != 0 {
        loop {
            let node = e.mem.u32(iterator + 0xc);
            if node == 0 {
                break;
            }
            let object = list_item(e, node);
            let next = list_next(e, node);
            e.mem.set_u32(iterator + 0xc, next);
            if next == 0 {
                let changes = e.mem.u32(this.addr());
                if changes != 0 {
                    e.mem.set_u32(iterator + 0x10, changes);
                } else {
                    e.mem.set_u8(iterator + 0x14, 1);
                }
            }
            if object == 0 {
                continue;
            }
            let object_form = e.mem.u32(object + 4);
            if typed_call!(
                crate::dispatch::FAMILY,
                0x004b_fba0,
                crate::dispatch::refs::entry_for(
                    e,
                    crate::word_as(this),
                    crate::word_as(object_form),
                    crate::word_as(1),
                    crate::word_as(0)
                )
            )
            .into_ret()
            .u32()
                != 0
            {
                continue;
            }
            if flags & 1 != 0 && skipped_by_item_filter(e, object_form) {
                continue;
            }
            e.mem.set_u32(iterator, 0);
            let count = e.mem.u32(object);
            typed_call!(
                crate::ai::FAMILY,
                0x006e_cd40,
                crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                    e,
                    crate::word_as(iterator),
                    crate::word_as(count)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_3550,
                crate::cell_refs::extra_list::set_next(
                    e,
                    crate::word_as(iterator),
                    crate::word_as(object_form)
                )
            );
            e.mem.set_u32(out, iterator);
            return true;
        }
    }
    if e.mem.u32(iterator + 0x10) == 0 {
        return false;
    }
    loop {
        let node = e.mem.u32(iterator + 0x10);
        if node == 0 {
            return false;
        }
        let entry = list_item(e, node);
        let next = list_next(e, node);
        e.mem.set_u32(iterator + 0x10, next);
        if next == 0 {
            e.mem.set_u8(iterator + 0x14, 1);
        }
        if entry == 0 {
            continue;
        }
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
        if flags & 1 != 0 && skipped_by_item_filter(e, form) {
            continue;
        }
        let held_by = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry))
            .into_ret()
            .i32();
        let container = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_ffb0,
            crate::dispatch::refs::container_of(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let held = typed_call!(
            crate::forms::FAMILY,
            0x0048_2a90,
            crate::forms::record_values::tes_container_get_object_count(
                e,
                crate::word_as(container),
                crate::word_as(form)
            )
        )
        .into_ret()
        .i32();
        let number = held_by.wrapping_add(held);
        if number <= 0 {
            continue;
        }
        e.mem.set_u32(out, entry);
        let lists = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
        e.mem.set_u32(iterator, lists);
        typed_call!(
            crate::ai::FAMILY,
            0x006e_cd40,
            crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                e,
                crate::word_as(iterator),
                crate::word_as(number)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_3550,
            crate::cell_refs::extra_list::set_next(
                e,
                crate::word_as(iterator),
                crate::word_as(form)
            )
        );
        e.mem.set_u32(out, iterator);
        return true;
    }
}

/// Runs the fast iteration of the owner's inventory: `visit(item)` is called
/// for each item stack the iteration gives (a new `ItemChange` the visitor
/// owns), then the iterator is deleted (virtual-free through its scalar
/// deleting destructor `004bf630`).
fn for_each_fast_item(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    mut visit: impl FnMut(&mut Engine, u32) -> bool,
) {
    let iterator = e.call(0x004c_a200, &args![this]).u32();
    loop {
        let item = typed_call!(
            crate::forms::FAMILY,
            0x004c_a330,
            crate::forms::actor_inventory::inventory_changes_get_next_oei_fast_inventory_item(
                e,
                crate::word_as(this),
                crate::word_as(iterator)
            )
        )
        .into_ret()
        .u32();
        if item != 0 && !visit(e, item) {
            break;
        }
        if item == 0 {
            break;
        }
    }
    if iterator != 0 {
        e.call(0x004b_f630, &args![iterator, 1]).u32();
    }
}

// Typed from 004d4b00
/// `InventoryChanges::GetItemGroup` (Xbox PDB): adds to `list` (a
/// `BSSimpleList<ItemChange *>`) the item stacks of the fast iteration whose
/// form is `form`; the other stacks are deleted, and once a stack has been
/// found the first other one ends the walk. Nothing is done without a form or
/// a list.
pub fn inventory_changes_get_item_group(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    form: u32,
    list: u32,
) {
    if form == 0 || list == 0 {
        return;
    }
    let mut found = false;
    for_each_fast_item(e, this, |e, item| {
        if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item)) == form {
            found = true;
            list_call_with_item(e, LIST_ADD, list, item);
            true
        } else {
            delete_item_change(e, item);
            !found
        }
    });
}

// Typed from 004d4bd0
/// `InventoryChanges::GetRepairItemGroup` (Xbox PDB): adds to `list` the item
/// stacks of the fast iteration whose form `0047bb50(itemForm, form)` accepts;
/// the other stacks are deleted. Nothing is done without a form or a list.
pub fn inventory_changes_get_repair_item_group(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    form: u32,
    list: u32,
) {
    if form == 0 || list == 0 {
        return;
    }
    for_each_fast_item(e, this, |e, item| {
        let item_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
        // JIP LN NVSE's FO3 repair (step 3.9, O2, group GB's row: `0x4D4C11`, PopulateRepairListHook)
        // answers the test in its place while its option is on. One load while off.
        let jip = if e.jip_patches() & engine_core::extend::jip_patches::ENABLE_FO3_REPAIR != 0 {
            e.site(0x004d_4c11, &[form, item])
        } else {
            None
        };
        let accepted = match jip {
            Some(answer) => answer as u8 != 0,
            None => {
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_bb50,
                    crate::forms::shared_queries::repair_compatible(
                        e,
                        crate::word_as(item_form),
                        crate::word_as(form)
                    )
                ))
                .u8()
                    != 0
            }
        };
        if accepted {
            list_call_with_item(e, LIST_ADD, list, item);
        } else {
            delete_item_change(e, item);
        }
        true
    });
}

// Typed from 004d4ca0
/// `InventoryChanges::GetItemModGroup` (Xbox PDB): for the weapon `weapon`
/// (a form of type 0x28), adds to `list` the item stacks of the fast
/// iteration whose form is one of the weapon's three mod objects; stacks that
/// are mod objects (form type 0x67) but none of its three are neither added
/// nor deleted, other stacks are deleted. Nothing is done without a weapon or
/// a list.
pub fn inventory_changes_get_item_mod_group(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    weapon: u32,
    list: u32,
) {
    if weapon == 0 || list == 0 || form_type_of(e, weapon) != FORM_TYPE_WEAPON {
        return;
    }
    for_each_fast_item(e, this, |e, item| {
        let item_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
        if form_type_of(e, item_form) == FORM_TYPE_WEAPON_MOD {
            let mod_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
            for slot_bit in [1u32, 2, 4] {
                if mod_form == e.call(0x004b_d570, &args![weapon, slot_bit]).u32() {
                    list_call_with_item(e, LIST_ADD, list, item);
                    break;
                }
            }
        } else {
            delete_item_change(e, item);
        }
        true
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x004c_e380,
            fn_004ce380(Ptr<InventoryChanges>, u32, u32, u8, u8, u8, u8, i32, u32) -> f32
        ),
        entry!(
            0x004c_ffe0,
            inventory_changes_container_has_objects(
                Ptr<InventoryChanges>,
                u32,
                u32,
                i32,
                u32,
                u32,
                u32,
            ) -> bool
        ),
        entry!(0x004d_0900, fn_004d0900(Ptr<InventoryChanges>, u8) -> f32),
        entry!(0x004d_1180, fn_004d1180(Ptr<InventoryChanges>, u32) -> f32),
        entry!(
            0x004d_4830,
            fn_004d4830(Ptr<InventoryChanges>, u32, u32, u32) -> bool
        ),
        entry!(
            0x004d_4b00,
            inventory_changes_get_item_group(Ptr<InventoryChanges>, u32, u32)
        ),
        entry!(
            0x004d_4bd0,
            inventory_changes_get_repair_item_group(Ptr<InventoryChanges>, u32, u32)
        ),
        entry!(
            0x004d_4ca0,
            inventory_changes_get_item_mod_group(Ptr<InventoryChanges>, u32, u32)
        ),
    ]
}
