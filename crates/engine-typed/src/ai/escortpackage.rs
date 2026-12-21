use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `EscortActorPackageData` (Xbox PDB), 0x18 bytes; the PC code uses
    /// the same offsets.
    pub struct EscortActorPackageData: 0x18 {
        /// Virtual function table pointer.
        0x00 vfptr: u32,
        /// `pActor` (Xbox PDB): `Actor*`.
        0x04 pActor: Ptr,
        /// `pPackage` (Xbox PDB): `TESPackage*`.
        0x08 pPackage: Ptr,
        /// `pPackageData` (Xbox PDB): `const TESEscortPackageData*`.
        0x0C pPackageData: Ptr,
        /// `EscortedActors` (Xbox PDB): `BSSimpleList<Actor *>`, first item.
        0x10 EscortedActorsItem: u32,
        /// The list head's next node.
        0x14 EscortedActorsNext: u32,
    }
}

const LIST_REMOVE: u32 = 0x0090_5330;
/// `(node, &item)`: stores the item in the node.
const LIST_NODE_SET_ITEM: u32 = 0x0072_6c60;
/// `(node)`: removes the head node's item (the next one moves up).
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
/// `Actor::CouldBeFollowing` (Xbox PDB) `(this, actor)`.
const ACTOR_COULD_BE_FOLLOWING: u32 = 0x008b_c860;
/// `(reference, form)`: whether the reference matches the form.
const REFERENCE_MATCHES_FORM: u32 = 0x0055_d3b0;
/// `BGSSaveGameBuffer::SaveFormID_ov2` (Xbox PDB) `(this, form, 0)`.
const SAVE_FORM_ID: u32 = 0x0086_5df0;
/// `BGSSaveGameBuffer::StartVariableSizedValue` (Xbox PDB) `(this)`.
const START_VARIABLE_SIZED_VALUE: u32 = 0x0086_5f20;
/// `BGSSaveGameBuffer::SaveVariableSizedValue_ov2` (Xbox PDB) `(this, value, start)`.
const SAVE_VARIABLE_SIZED_VALUE: u32 = 0x0086_5ff0;
/// cdecl `(form id)`: the form with that id.
const LOOKUP_FORM: u32 = 0x0048_39c0;
/// `__RTDynamicCast` `(object, 0, source type, target type, 0)`.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// RTTI type descriptors `TESForm`, `TESPackage`, `Actor` (names confirmed).
const TES_FORM_TYPE: u32 = 0x0118_3028;
const ACTOR_TYPE: u32 = 0x0118_46d4;

fn escorted_actors(this: Ptr<EscortActorPackageData>) -> u32 {
    this.addr() + 0x10
}

/// The item of list node `node` (`006815c0` then the first word).
fn node_item(e: &mut Engine, node: u32) -> u32 {
    let node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(node)
}

// Typed from 009f0a80
/// `EscortActorPackageData::GetNumEscortedActorsOfType` (Xbox PDB): first
/// drops every escorted actor whose `00440d80` flag is set or that could not
/// be following `leader` (`Actor::CouldBeFollowing`); after a removal the
/// walk restarts at the head unless the list is now empty (then it goes on
/// from the node it had read next). Then counts the escorted actors that
/// match `form` (`0055d3b0`).
pub fn escort_actor_package_data_get_num_escorted_actors_of_type(
    e: &mut Engine,
    this: Ptr<EscortActorPackageData>,
    leader: Ptr,
    form: Ptr,
) -> i32 {
    let list = escorted_actors(this);
    let mut node = list;
    while node != 0 {
        let actor = node_item(e, node);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        if actor == 0 {
            continue;
        }
        let drop = typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
            || !typed_call!(
                crate::ai::FAMILY,
                0x008b_c860,
                crate::ai::actor_p6b::could_be_following(
                    e,
                    crate::word_as(actor),
                    crate::word_as(leader)
                )
            )
            .into_ret()
            .bool();
        if drop {
            e.with_stack(4, |e, word| {
                e.mem.set_u32(word.addr(), actor);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5330,
                    crate::ai::combat_behavior::remove_list_item_by_pointer(
                        e,
                        crate::word_as(list),
                        crate::word_as(word)
                    )
                );
            });
            if !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
                node = list;
            }
        }
    }

    let mut count = 0i32;
    let mut node = list;
    while node != 0 {
        let actor = node_item(e, node);
        if actor != 0
            && typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d3b0,
                crate::cell_refs::components::tesobjectrefr_test_in_order(
                    e,
                    crate::word_as(actor),
                    crate::word_as(form)
                )
            )
            .into_ret()
            .bool()
        {
            count += 1;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    count
}

// Typed from 009f0bb0
/// `EscortActorPackageData::SaveGame` (Xbox PDB): the package's form id,
/// then the escorted actors' form ids as a variable-sized count followed by
/// the ids (null items skipped).
pub fn escort_actor_package_data_save_game(
    e: &mut Engine,
    this: Ptr<EscortActorPackageData>,
    buffer: Ptr,
) {
    let package = e.get(this, EscortActorPackageData::pPackage);
    typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(
            e,
            crate::word_as(buffer),
            crate::word_as(package),
            crate::word_as(0u32)
        )
    );
    let mut count = 0u32;
    let start = typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    )
    .into_ret()
    .u32();
    let mut node = escorted_actors(this);
    while node != 0 {
        let actor = node_item(e, node);
        if actor != 0 {
            typed_call!(
                crate::save::FAMILY,
                0x0086_5df0,
                crate::save::refs::save_form_id(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(actor),
                    crate::word_as(0u32)
                )
            );
            count = count.wrapping_add(1);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count),
            crate::word_as(start)
        )
    );
}

// Typed from 009f0cf0
/// `EscortActorPackageData::InitLoadGame` (Xbox PDB): turns each loaded form
/// id in the list into its `Actor` (lookup and checked cast); an item that
/// is null or not an actor is removed (the head through `0063f7b0`, a later
/// node through `00905330` on the previous node). Then `pActor` is
/// `owner`'s slot 0x0C.
pub fn escort_actor_package_data_init_load_game(
    e: &mut Engine,
    this: Ptr<EscortActorPackageData>,
    owner: Ptr,
) {
    let mut node = escorted_actors(this);
    let mut previous = 0u32;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let id = node_item(e, node);
        let remove = if id == 0 {
            true
        } else {
            let form = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            )
            .into_ret()
            .u32();
            let actor = typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(form),
                    crate::word_as(0u32),
                    crate::word_as(TES_FORM_TYPE),
                    crate::word_as(ACTOR_TYPE),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            if actor == 0 {
                true
            } else {
                e.with_stack(4, |e, word| {
                    e.mem.set_u32(word.addr(), actor);
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0072_6c60,
                        crate::interface::small_units::fn_00726c60(
                            e,
                            crate::word_as(node),
                            crate::word_as(word)
                        )
                    );
                });
                false
            }
        };
        if !remove {
            previous = node;
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        } else if previous != 0 {
            // The node's own address is the address of its item word.
            let item_word = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(previous),
                    crate::word_as(item_word)
                )
            );
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, previous));
        } else {
            typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(node))
            );
        }
    }
    let actor = e.vcall(owner.addr(), 0x0c, &args![]).u32();
    e.set(this, EscortActorPackageData::pActor, Ptr::new(actor));
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x009f_0a80,
            escort_actor_package_data_get_num_escorted_actors_of_type(
                Ptr<EscortActorPackageData>,
                Ptr,
                Ptr,
            ) -> i32
        ),
        entry!(
            0x009f_0bb0,
            escort_actor_package_data_save_game(Ptr<EscortActorPackageData>, Ptr)
        ),
        entry!(
            0x009f_0cf0,
            escort_actor_package_data_init_load_game(Ptr<EscortActorPackageData>, Ptr)
        ),
    ]
}
