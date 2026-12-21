use engine_core::prelude::*;
use engine_core::types::{BSSimpleList, NiTMap};
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `BGSTextureUseMap` (Xbox PDB), 0x14 bytes.
    pub struct BGSTextureUseMap: 0x14 {
        /// `pDefaultUser` (Xbox PDB): `TESForm *`.
        0x00 pDefaultUser: Ptr,
        /// `UserMap` (Xbox PDB): `NiTMap<NiTexture *, TEX_USER_DATA *>`.
        0x04 UserMap: Inline<NiTMap>,
    }
}

layout! {
    /// `TEX_USER_DATA` (Xbox PDB), 0x10 bytes.
    #[allow(non_camel_case_types)]
    pub struct TEX_USER_DATA: 0x10 {
        /// `spTexture` (Xbox PDB): `NiPointer<NiTexture>`.
        0x00 spTexture: Ptr,
        /// `ulTextureSize` (Xbox PDB).
        0x04 ulTextureSize: u32,
        /// `UserList` (Xbox PDB): `BSSimpleList<TESForm *>`.
        0x08 UserList: Inline<BSSimpleList>,
    }
}

/// `operator new` (cdecl, size).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// Address of the first entry of the map in `ECX`, or 0 when it is empty.
const MAP_FIRST_POSITION: u32 = 0x004b_9ba0;
/// `NiTMapBase::GetNext` (`ECX` = map): `pos` (in/out), `key` (out), value
/// (out), each by address.
const MAP_GET_NEXT: u32 = 0x006b_7f20;
/// Looks a key up in the map in `ECX`: key, value (out); true when found.
const MAP_LOOKUP: u32 = 0x0085_3130;
/// `NiTMapBase::SetAt` (`ECX` = map): key, value.
const MAP_SET_AT: u32 = 0x0084_4700;
/// Removes every entry of the map in `ECX`.
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
/// `NiPointer` assignment (`ECX` = slot; one argument, the object).
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
/// Whether the list in `ECX` holds the value whose address is passed.
const LIST_CONTAINS: u32 = 0x005f_65d0;
/// Adds the value whose address is passed to the list in `ECX`.
const LIST_ADD: u32 = 0x005a_e3d0;
/// Tests flag bit 0 of the object in `ECX`; true when the flag is set.
const OBJECT_FLAG_SET: u32 = 0x0045_6610;
/// Returns the dword at `this + 0xCC` of a fade node (the code treats it as
/// the reference whose model the node is).
const FADE_NODE_REFERENCE: u32 = 0x009a_d610;
/// Lookup in the hash table in `ECX`: key, byte out-parameter; true when
/// the key is there.
const FORM_TABLE_LOOKUP: u32 = 0x0057_c850;
/// Returns the byte at `this + 4`: `TESForm::cFormType`.
const FORM_TYPE: u32 = 0x0040_1170;
/// A test on a reference (`ECX`); true skips the reference.
const REFERENCE_IS_SKIPPED: u32 = 0x0044_4ed0;
/// Number of children of a node (`this + 0x9C` array's size, `ECX` = node).
const NODE_CHILD_COUNT: u32 = 0x0043_b480;
/// A child of a node by index (`ECX` = node, one argument).
const NODE_CHILD_AT: u32 = 0x0043_b4a0;
/// `NiAVObject::GetProperty` (Xbox PDB): `this`, property type.
const GET_PROPERTY: u32 = 0x00a5_9d30;
/// Returns the dword at `this + 0x1C` (the engine map's folded name is
/// `PathingLocation::GetWorldspace`).
const PROPERTY_FIELD_1C: u32 = 0x0044_1110;

/// Global: the hash table the filter lookup `FORM_TABLE_LOOKUP` runs on
/// (its role is not identified); 0 when there is none.
const FORM_FILTER_TABLE: u32 = 0x011c_5948;
/// Global: the form that is the current user while a reference's node tree is
/// walked, 0 outside.
const CURRENT_USER_FORM: u32 = 0x011c_5cac;

/// Virtual slot of `IsNode`, `IsFadeNode` and `IsGeometry` in the node's
/// vtable (Xbox PDB names, offsets as the PC code uses them).
const SLOT_IS_NODE: u32 = 0x0c;
const SLOT_IS_FADE_NODE: u32 = 0x10;
const SLOT_IS_GEOMETRY: u32 = 0x18;
/// `BSShaderProperty::GetTextureUse` (Xbox PDB), the virtual that calls
/// back with each texture of the property.
const SLOT_GET_TEXTURE_USE: u32 = 0xbc;
/// The property type `NiAVObject::GetProperty` is asked for.
const SHADER_PROPERTY_TYPE: u32 = 3;
/// The type numbers (`TESForm::cFormType`) of the base forms that are only
/// followed when the walk's flag is set: 0x2a to 0x2d.
const FORM_TYPE_FIRST: u32 = 0x2a;
const FORM_TYPE_LAST: u32 = 0x2d;
/// The size of a `TEX_USER_DATA`.
const TEX_USER_DATA_SIZE: u32 = 0x10;

/// Visits every entry of the map at `map`: `visit(engine, key, value)`.
fn for_each_entry(e: &mut Engine, map: Ptr, mut visit: impl FnMut(&mut Engine, u32, u32)) {
    let mut position = typed_call!(
        crate::scene::FAMILY,
        0x004b_9ba0,
        crate::scene::maths::map_first(e, crate::word_as(map))
    )
    .into_ret()
    .u32();
    while position != 0 {
        let (next, key, value) = e.with_stack(12, |e, block| {
            let slots = block.addr();
            e.mem.set_u32(slots, position);
            e.mem.set_u32(slots + 4, 0);
            e.mem.set_u32(slots + 8, 0);
            typed_call!(
                crate::pathing::FAMILY,
                0x006b_7f20,
                crate::pathing::navmesh_info_map::map_step(
                    e,
                    crate::word_as(map),
                    crate::word_as(slots),
                    crate::word_as(slots + 4),
                    crate::word_as(slots + 8)
                )
            );
            (e.mem.u32(slots), e.mem.u32(slots + 4), e.mem.u32(slots + 8))
        });
        visit(e, key, value);
        position = next;
    }
}

// Typed from 004aa3d0
/// Walks the scene graph below `node` and records which form uses which
/// texture.
///
/// Nothing happens for a null node or one whose flag bit 0 is set. A node
/// (virtual `IsNode`) is a fade node (`IsFadeNode`) of a reference: that
/// reference's form is looked up in the global filter table; unless it is
/// listed there, a base form of type `0x2a..=0x2d` is only followed when
/// `flag` is set, a reference for which `00444ed0` answers true is skipped,
/// and otherwise the reference becomes the current user while its children
/// are walked (the global is cleared afterwards). A node without a fade
/// reference walks its children. Anything that is not a node but is
/// geometry (`IsGeometry`) with a shader property (property type 3) whose
/// field `+0x1C` is not -1 gets its `GetTextureUse` (virtual `0xBC`) called
/// with `fn_004aa6f0` and a `TexUseCBParam` of this map and the current
/// user (the default user when there is none).
pub fn fn_004aa3d0(e: &mut Engine, this: Ptr<BGSTextureUseMap>, node: Ptr, flag: u8) {
    if node.is_null() {
        return;
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0045_6610,
        crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(node))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let as_node: Ptr = e.vcall(node.addr(), SLOT_IS_NODE, &args![]).ptr();
    if !as_node.is_null() {
        let mut in_filter_table = false;
        let mut set_current_user = false;
        let mut fade_node = Ptr::NULL;
        if e.vcall(as_node.addr(), SLOT_IS_FADE_NODE, &args![]).u32() != 0 {
            fade_node = as_node;
        }
        if !fade_node.is_null() {
            let form = typed_call!(
                crate::dispatch::FAMILY,
                0x009a_d610,
                crate::dispatch::refs::word_cc(e, crate::word_as(fade_node))
            )
            .addr();
            let table = e.global::<u32>(FORM_FILTER_TABLE);
            if table != 0 {
                e.with_stack(1, |e, found| {
                    e.mem.set_u8(found.addr(), 0);
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_c850,
                        crate::cell_refs::reference_updates::tesobjectrefr_get_slot_2(
                            e,
                            crate::word_as(table),
                            crate::word_as(form),
                            crate::word_as(found)
                        )
                    );
                    in_filter_table = e.mem.u8(found.addr()) != 0;
                });
            }
            if form != 0 && !in_filter_table {
                let base_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, form));
                let form_type = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_1170,
                    crate::dispatch::form_words::byte_at_4(e, crate::word_as(base_form))
                )
                .into_ret()
                .u32()
                    & 0xff;
                let follows_only_with_flag =
                    (FORM_TYPE_FIRST..=FORM_TYPE_LAST).contains(&form_type);
                if follows_only_with_flag && flag == 0 {
                    return;
                }
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_4ed0,
                    crate::cell_refs::methods::modelloader_query_reference_process_slot(
                        e,
                        crate::word_as(form)
                    )
                )
                .into_ret()
                .bool()
                {
                    return;
                }
                set_current_user = true;
                e.set_global(CURRENT_USER_FORM, form);
            }
        }
        if !in_filter_table {
            let count = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b480,
                crate::dispatch::scene::child_count(e, crate::word_as(as_node))
            )
            .into_ret()
            .u32();
            for index in 0..count {
                let child = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b4a0,
                    crate::dispatch::scene::child(
                        e,
                        crate::word_as(as_node),
                        crate::word_as(index)
                    )
                )
                .addr();
                typed_call!(
                    crate::forms::FAMILY,
                    0x004a_a3d0,
                    crate::forms::run_004aa340::fn_004aa3d0(
                        e,
                        crate::word_as(this),
                        crate::word_as(Ptr::<()>::new(child)),
                        crate::word_as(flag)
                    )
                );
            }
        }
        if set_current_user {
            e.set_global(CURRENT_USER_FORM, 0u32);
        }
    } else {
        let geometry: Ptr = e.vcall(node.addr(), SLOT_IS_GEOMETRY, &args![]).ptr();
        if geometry.is_null() {
            return;
        }
        let property: Ptr = typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(geometry),
                crate::word_as(SHADER_PROPERTY_TYPE)
            )
        )
        .into_ret()
        .ptr();
        let shader_property: Ptr = if property.is_null() {
            Ptr::NULL
        } else if typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(property))
        )
        .into_ret()
        .i32()
            != -1
        {
            property
        } else {
            Ptr::NULL
        };
        if shader_property.is_null() {
            return;
        }
        let current_user = e.global::<u32>(CURRENT_USER_FORM);
        let user = if current_user != 0 {
            current_user
        } else {
            e.get(this, BGSTextureUseMap::pDefaultUser).addr()
        };
        e.with_stack(8, |e, param| {
            e.mem.set_u32(param.addr(), this.addr());
            e.mem.set_u32(param.addr() + 4, user);
            e.vcall(
                shader_property.addr(),
                SLOT_GET_TEXTURE_USE,
                &args![0x004a_a6f0u32, param],
            );
        });
    }
}

// Typed from 004aa5d0
/// Deletes every `TEX_USER_DATA` of the map (scalar deleting destructor with
/// the delete flag) and removes all entries.
pub fn fn_004aa5d0(e: &mut Engine, this: Ptr<BGSTextureUseMap>) {
    let map = this.at(BGSTextureUseMap::UserMap);
    for_each_entry(e, map.cast(), |e, _, value| {
        if value != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x004a_a650,
                crate::forms::destroy::scalar_deleting_destructor_11(
                    e,
                    crate::word_as(Ptr::<()>::new(value)),
                    crate::word_as(1u32)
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

// Typed from 004aa720
/// Records that `form` uses `texture` (of `size`) in the map. Nothing happens
/// for a null texture or form. A texture without an entry gets a new
/// `TEX_USER_DATA` (0x10 bytes) that holds the texture and its size; then the
/// form is added to the entry's user list unless it is there already.
pub fn fn_004aa720(
    e: &mut Engine,
    this: Ptr<BGSTextureUseMap>,
    texture: Ptr,
    size: u32,
    form: Ptr,
) {
    if texture.is_null() || form.is_null() {
        return;
    }
    let map = this.at(BGSTextureUseMap::UserMap);
    let mut data: Ptr<TEX_USER_DATA> = Ptr::NULL;
    let found = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        let found = typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(map),
                crate::word_as(texture),
                crate::word_as(slot)
            )
        )
        .into_ret()
        .bool();
        data = Ptr::new(e.mem.u32(slot.addr()));
        found
    });
    if !found || data.is_null() {
        let block: Ptr<TEX_USER_DATA> = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(TEX_USER_DATA_SIZE))
        )
        .into_ret()
        .ptr();
        data = if block.is_null() {
            Ptr::NULL
        } else {
            typed_call!(
                crate::forms::FAMILY,
                0x004a_a830,
                crate::forms::lifecycle::tex_user_data_construct(e, crate::word_as(block))
            )
            .into_ret()
            .ptr()
        };
        typed_call!(
            crate::save::FAMILY,
            0x0084_4700,
            crate::save::refs::set_at(
                e,
                crate::word_as(map),
                crate::word_as(texture),
                crate::word_as(data)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(e, crate::word_as(data), crate::word_as(texture))
        );
        e.set(data, TEX_USER_DATA::ulTextureSize, size);
    }
    let list = data.at(TEX_USER_DATA::UserList);
    e.with_stack(4, |e, form_slot| {
        e.mem.set_u32(form_slot.addr(), form.addr());
        if !typed_call!(
            crate::forms::FAMILY,
            0x005f_65d0,
            crate::forms::record_values::get_offset(
                e,
                crate::word_as(list),
                crate::word_as(form_slot)
            )
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::forms::FAMILY,
                0x005a_e3d0,
                crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    crate::word_as(list),
                    crate::word_as(form_slot)
                )
            );
        }
    });
}

// Typed from 004aa890
/// The total of the `ulTextureSize` of every entry in the map.
pub fn fn_004aa890(e: &mut Engine, this: Ptr<BGSTextureUseMap>) -> u32 {
    let map = this.at(BGSTextureUseMap::UserMap);
    let mut total = 0u32;
    for_each_entry(e, map.cast(), |e, _, value| {
        if value != 0 {
            total = total.wrapping_add(e.mem.u32(value + 4));
        }
    });
    total
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004a_a3d0, fn_004aa3d0(Ptr<BGSTextureUseMap>, Ptr, u8)),
        entry!(0x004a_a5d0, fn_004aa5d0(Ptr<BGSTextureUseMap>)),
        entry!(
            0x004a_a720,
            fn_004aa720(Ptr<BGSTextureUseMap>, Ptr, u32, Ptr)
        ),
        entry!(0x004a_a890, fn_004aa890(Ptr<BGSTextureUseMap>) -> u32),
    ]
}
