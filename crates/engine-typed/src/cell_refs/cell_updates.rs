use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `TESObjectCELL` (Xbox PDB), 0xC0 bytes on the Xbox, 0xE0 on the PC.
    /// The vtable is at +0x00; `TESFullName` (a second vtable at +0x18,
    /// `cFullName` at +0x1C) and the `ExtraDataList` at +0x28 are other
    /// classes.
    pub struct TESObjectCELL: 0xe0 {
        /// `iFormFlags` (`TESForm`, Xbox PDB).
        0x08 iFormFlags: u32,
        /// `iFormID` (`TESForm`, Xbox PDB).
        0x0C iFormID: u32,
        /// `cCellFlags` (Xbox PDB): bit 0 interior, 0x20 and 0x40 set by
        /// the two setters, 0x80 and 0x01 tested by `Load`.
        0x24 cCellFlags: u8,
        /// `cCellGameFlags` (Xbox PDB).
        0x25 cCellGameFlags: u8,
        /// `cCellState` (Xbox PDB).
        0x26 cCellState: u8,
        /// `pCellData` (Xbox PDB): the exterior or the interior data.
        0x48 pCellData: Ptr,
        /// `pCellLand` (Xbox PDB): `TESObjectLAND*`.
        0x4C pCellLand: Ptr,
        /// `fWaterHeight` (Xbox PDB).
        0x50 fWaterHeight: f32,
        /// `bAutoWaterLoaded` (Xbox PDB).
        0x54 bAutoWaterLoaded: bool,
        /// `pNavMeshes` (Xbox PDB): `NavMeshArray*`.
        0x64 pNavMeshes: Ptr,
        /// `iCriticalQueuedRefCount` (Xbox PDB).
        0xA0 iCriticalQueuedRefCount: i32,
        /// `iQueuedRefCount` (Xbox PDB).
        0xA4 iQueuedRefCount: i32,
        /// `sNumRefsWithVisibleDistant` (Xbox PDB).
        0xA8 sNumRefsWithVisibleDistant: i16,
        /// `sNumLoadedRefsWithVisibleDistant` (Xbox PDB).
        0xAA sNumLoadedRefsWithVisibleDistant: i16,
        /// `spLightMarkerNode` (Xbox PDB): `NiPointer<NiNode>` slot.
        0xB4 spLightMarkerNode: Ptr,
        /// `spSoundMarkerNode` (Xbox PDB).
        0xB8 spSoundMarkerNode: Ptr,
        /// `spMultiBoundNode` (Xbox PDB).
        0xBC spMultiBoundNode: Ptr,
        /// `pWorldSpace` (Xbox PDB, with `iTempDataOffset`).
        0xC0 pWorldSpace: Ptr,
        /// `pLoadedData` (Xbox PDB).
        0xC4 pLoadedData: Ptr,
        /// `fLodFadeInPercent` (Xbox PDB).
        0xC8 fLodFadeInPercent: f32,
        /// `bLODFadingIn` (Xbox PDB).
        0xCC bLODFadingIn: bool,
        /// `bFadedIn` (Xbox PDB).
        0xCD bFadedIn: bool,
        /// `bFadingToHighDetail` (Xbox PDB).
        0xCE bFadingToHighDetail: bool,
        /// `bFadingToLowDetail` (Xbox PDB).
        0xCF bFadingToLowDetail: bool,
        /// `bDisplayHighDetail` (Xbox PDB).
        0xD0 bDisplayHighDetail: bool,
        /// `bCellDetached` (Xbox PDB).
        0xD1 bCellDetached: bool,
        /// `bUpdateTerrain` (Xbox PDB).
        0xD2 bUpdateTerrain: bool,
        /// `spPortalGraph` (Xbox PDB): `NiPointer<BSPortalGraph>` slot.
        0xD4 spPortalGraph: Ptr,
        /// `pLightingTemplate` (Xbox PDB).
        0xD8 pLightingTemplate: Ptr,
        /// `iLightingTemplateInheritanceFlags` (Xbox PDB).
        0xDC iLightingTemplateInheritanceFlags: u32,
    }
}

pub(crate) fn form_id(e: &mut Engine, form: Ptr) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
}
/// `printf`-style diagnostic output.
const DEBUG_PRINT: u32 = 0x005b_5e40;
const PLAYER_POINTER: u32 = 0x011d_ea3c;
/// `TESObjectREFR` virtual slots used here.
const REFERENCE_SLOT_IS_ACTOR: u32 = 0x100;
const REFERENCE_SLOT_GET_3D: u32 = 0x1d0;
const TASK_MANAGER_POINTER: u32 = 0x0120_2d98;
const TASK_MANAGER_SLOT_QUEUE: u32 = 0x48;
const REFERENCE_CHECKS_ROOM_DATA: u32 = 0x0056_95a0;
const REFERENCE_SLOT_POSITION: u32 = 0x1f4;
/// `TESObjectCELL` virtual slot `+0x130`: the cell's name.
const CELL_SLOT_GET_NAME: u32 = 0x130;
const NODE_SLOT_ATTACH_CHILD: u32 = 0xdc;
const NODE_SLOT_DETACH_CHILD: u32 = 0xe8;
/// Room node virtual slots: children (+0x104), contains point (+0x108),
/// contains bound (+0x110).
const ROOM_NODE_SLOT_CHILDREN: u32 = 0x104;
const ROOM_NODE_SLOT_CONTAINS_POINT: u32 = 0x108;
const ROOM_NODE_SLOT_CONTAINS_BOUND: u32 = 0x110;

// --- Queues and maps --------------------------------------------------------

const LOADED_DATA_ROOM_MAP: u32 = 0x3c;
const ROOM_TASK_MAP: u32 = 0x011c_a0e0;
const ROOM_MARKER_FORM_238: u32 = 0x011c_a238;
const PORTAL_MARKER_FORM_23C: u32 = 0x011c_a23c;
const FORM_TYPE_1E: u32 = 0x1e;
/// Settings and constants.
const FEATURE_SETTING: u32 = 0x011c_a118;
/// `FLT_MAX`, the fade-in start value, and the constant `SaveGameTest` hands
/// to the actor's slot `0x460`.
const FLOAT_MAX: u32 = 0x0101_6970;
/// The three zero floats the code uses as the default position.
const DEFAULT_VECTOR: u32 = 0x011f_426c;
/// Floats: `2.0`, the limit `fn_0054c030` scales (`3250.0`), the start value
/// of its running maximum (`FLT_MIN`), and the double `30000.0` it compares
/// positions with.
const TWO: u32 = 0x0101_62c0;
const EXTENT_LIMIT: u32 = 0x0102_efc0;
const SMALLEST_NORMAL_FLOAT: u32 = 0x0102_efc4;
const POSITION_LIMIT: u32 = 0x0102_efb8;
/// Messages of `fn_0054c030`: a reference at an invalid position that is put
/// back at its start position, one that is moved to a safe place, and the
/// interior that is too large for the Havok world; and the one of
/// `AssignPersistentRefsToCellsInWorld`.
const MESSAGE_RETURN_TO_START: u32 = 0x0102_ef68;
const MESSAGE_MOVE_TO_SAFE_PLACE: u32 = 0x0102_ef18;
const MESSAGE_INTERIOR_TOO_LARGE: u32 = 0x0102_ee68;
/// The call that puts a reference at a position `(reference, position)`
/// (the decompiler names it `SetLocationOnReference`).
const REFERENCE_SET_LOCATION: u32 = 0x0057_5830;
const REFERENCE_SLOT_170: u32 = 0x170;

fn base_form(e: &mut Engine, reference: Ptr) -> Ptr {
    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
        .into_ret()
        .ptr()
}

fn form_type(e: &mut Engine, form: Ptr) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    )
    .into_ret()
    .u32()
}

fn lock_enter(e: &mut Engine, cell: Ptr<TESObjectCELL>) {
    typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ac0,
        crate::game_update::cells::cell_lock_enter(e, crate::word_as(cell))
    );
}

fn lock_leave(e: &mut Engine, cell: Ptr<TESObjectCELL>) {
    typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ae0,
        crate::game_update::cells::cell_lock_leave(e, crate::word_as(cell))
    );
}

/// The child node `index` of the cell's 3D (`ret 4`).
fn child_node(e: &mut Engine, cell: Ptr<TESObjectCELL>, index: u32) -> u32 {
    typed_call!(
        crate::multibound::FAMILY,
        0x0045_6fc0,
        crate::multibound::getters::cell_child(e, crate::word_as(cell), crate::word_as(index))
    )
    .into_ret()
    .u32()
}

fn is_actor(e: &mut Engine, reference: Ptr) -> bool {
    e.vcall(reference.addr(), REFERENCE_SLOT_IS_ACTOR, &args![])
        .bool()
}

/// The `ExtraDataList` of a reference (`this + 0x44`).
fn reference_extra_list(e: &mut Engine, reference: Ptr) -> u32 {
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

/// `attach_or_queue`: attaches `node` under the node `target` returns (as its
/// child, replacing), or, while attaches are queued, hands the target to the
/// queue instead.
fn attach_or_queue(e: &mut Engine, reference: Ptr, node: u32, target: impl Fn(&mut Engine) -> u32) {
    if !typed_call!(
        crate::ai::FAMILY,
        0x008c_7aa0,
        crate::ai::actor_update::thread_is_special(e)
    )
    .into_ret()
    .bool()
    {
        let target = target(e);
        e.vcall(target, NODE_SLOT_ATTACH_CHILD, &args![node, 1u32]);
    } else {
        let target = target(e);
        e.inline_helper().call(
            0x0054_abd0,
            &engine_core::args![reference, Ptr::<()>::new(target)],
        );
    }
}

/// Takes `node` out of the portal graph and off its parent (or, while
/// attaches are queued, queues the removal).
fn leave_portal_graph(e: &mut Engine, this: Ptr<TESObjectCELL>, reference: Ptr, node: u32) {
    let graph = typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f20,
        crate::dispatch::methods::address_of_offset(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::multibound::FAMILY,
        0x00c5_b1c0,
        crate::multibound::portals::queue_attach(e, crate::word_as(graph), crate::word_as(node))
    );
    if typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
    )
    .into_ret()
    .u32()
        != 0
    {
        if !typed_call!(
            crate::ai::FAMILY,
            0x008c_7aa0,
            crate::ai::actor_update::thread_is_special(e)
        )
        .into_ret()
        .bool()
        {
            let parent = typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
            )
            .into_ret()
            .u32();
            e.vcall(parent, NODE_SLOT_DETACH_CHILD, &args![node]);
        } else {
            e.inline_helper()
                .call(0x0054_abd0, &engine_core::args![reference, Ptr::<()>::NULL]);
        }
    }
}

/// Puts `node` under child `index` of the cell's 3D (or queues it).
fn attach_under_child(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    reference: Ptr,
    node: u32,
    index: u32,
) {
    attach_or_queue(e, reference, node, |e| child_node(e, this, index));
}

/// Adds `node` to the portal graph (the graph's other add, `00c5b370`).
fn add_to_portal_graph(e: &mut Engine, this: Ptr<TESObjectCELL>, node: u32) {
    let graph = typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f20,
        crate::dispatch::methods::address_of_offset(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    e.with_stack(4, |e, slot| {
        // A local smart pointer slot the original builds (and destroys) around
        // the call.
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(e, crate::word_as(slot), crate::word_as(0u32))
        );
        typed_call!(
            crate::multibound::FAMILY,
            0x00c5_b370,
            crate::multibound::portals::queue_detach(
                e,
                crate::word_as(graph),
                crate::word_as(node)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(slot))
        );
    });
}

/// Either of the two placements `fn_005497c0` and `fn_0054a070` repeat: an
/// actor goes under child 0 of the cell's 3D, anything else leaves the
/// portal graph. Reads the actor test twice, as the original does.
fn place_by_kind(e: &mut Engine, this: Ptr<TESObjectCELL>, reference: Ptr, node: u32) {
    if !is_actor(e, reference) {
        leave_portal_graph(e, this, reference, node);
    } else {
        attach_under_child(e, this, reference, node, 0);
    }
}

// Typed from 005497c0
/// Finds the multibound room node of the cell's loaded data whose bound
/// contains `node` (a reference's 3D) and attaches `node` under it, using
/// `key`, the room's key in the loaded data's map at `+0x3C` (`ret 0x14`).
///
/// The position tested is the center of `node`'s world bound, or the center
/// of the reference's occlusion plane when it has one. Without
/// `check_bounds` an entry counts as found as soon as the room's slot `0x108`
/// test accepts the position; with it the room's slot `0x110` test of the
/// world bound may accept too. `*found_out` is set (and the result is true
/// unless `check_bounds` is set and no second room contained the node).
///
/// The unreachable frustum test (its flag is never set) and the NiFrustum
/// copy that only feeds it are left out.
pub fn fn_005497c0(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    reference: Ptr,
    node: u32,
    key: u32,
    found_out: Ptr,
    check_bounds: bool,
) -> bool {
    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
    let center = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
    let mut position = [
        e.mem.u32(center),
        e.mem.u32(center + 4),
        e.mem.u32(center + 8),
    ];
    let mut from_plane = false;
    let list = reference_extra_list(e, reference);
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0042_2120,
        crate::extra_data::followers::occlusion_plane(e, crate::word_as(list))
    )
    .into_ret()
    .u32()
        != 0
    {
        let list = reference_extra_list(e, reference);
        let plane = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_2120,
            crate::extra_data::followers::occlusion_plane(e, crate::word_as(list))
        )
        .into_ret()
        .u32();
        let center = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_3f40,
            crate::extra_data::records::plane_center(e, crate::word_as(plane))
        )
        .into_ret()
        .u32();
        position = [
            e.mem.u32(center),
            e.mem.u32(center + 4),
            e.mem.u32(center + 8),
        ];
        from_plane = true;
    }
    e.with_stack(16, |e, block| {
        // `block` holds the room slot (+0) and the position (+4..+0x10).
        let room_slot = block;
        let position_ptr = block.byte_add(4);
        for (i, word) in position.iter().enumerate() {
            e.mem.set_u32(position_ptr.addr() + 4 * i as u32, *word);
        }
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(room_slot),
                crate::word_as(0u32)
            )
        );
        let result = multi_bound_attach(
            e,
            this,
            reference,
            node,
            key,
            found_out,
            check_bounds,
            from_plane,
            room_slot,
            position_ptr,
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(room_slot))
        );
        result
    })
}

/// The body of [`fn_005497c0`] once the room slot and the position exist.
#[allow(clippy::too_many_arguments)]
fn multi_bound_attach(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    reference: Ptr,
    node: u32,
    key: u32,
    found_out: Ptr,
    check_bounds: bool,
    from_plane: bool,
    room_slot: Ptr,
    position: Ptr,
) -> bool {
    let loaded = e.get(this, TESObjectCELL::pLoadedData);
    typed_call!(
        crate::pathing::FAMILY,
        0x006c_62d0,
        crate::pathing::ni_pointer_map::map_get(
            e,
            crate::word_as(loaded.byte_add(LOADED_DATA_ROOM_MAP)),
            crate::word_as(key),
            crate::word_as(room_slot)
        )
    );
    let room_node = slot_get(e, room_slot);
    if room_node == 0 || e.vcall(room_node, ROOM_NODE_SLOT_CHILDREN, &args![]).u32() == 0 {
        return false;
    }
    if check_bounds {
        let graph = typed_call!(
            crate::dispatch::FAMILY,
            0x009d_9f20,
            crate::dispatch::methods::address_of_offset(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let list = typed_call!(
            crate::scene::FAMILY,
            0x007d_6bb0,
            crate::scene::frame::member_at_14(e, crate::word_as(graph))
        )
        .addr();
        if !typed_call!(
            crate::scene::FAMILY,
            0x0076_b610,
            crate::scene::helpers::word_8_is_zero(e, crate::word_as(list))
        )
        .into_ret()
        .bool()
        {
            place_by_kind(e, this, reference, node);
            e.mem.set_u8(found_out.addr(), 1);
            return true;
        }
    }
    let room_node = slot_get(e, room_slot);
    if room_node == 0 {
        return false;
    }
    let room_node = slot_get(e, room_slot);
    if !e
        .vcall(room_node, ROOM_NODE_SLOT_CONTAINS_POINT, &args![position])
        .bool()
    {
        if !check_bounds {
            return false;
        }
        let room_node = slot_get(e, room_slot);
        let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
        if e.vcall(room_node, ROOM_NODE_SLOT_CONTAINS_BOUND, &args![bound])
            .u32()
            == 0
        {
            return false;
        }
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9ae0,
        crate::cell_refs::reference_streams::tesobjectrefr_invoke_has_multi_bound_data(
            e,
            crate::word_as(reference),
            crate::word_as(key)
        )
    );
    if check_bounds && e.mem.u8(found_out.addr()) != 0 {
        place_by_kind(e, this, reference, node);
        return true;
    }

    let room_node = slot_get(e, room_slot);
    let children = e.vcall(room_node, ROOM_NODE_SLOT_CHILDREN, &args![]).u32();
    if from_plane {
        let list = reference_extra_list(e, reference);
        let plane = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_2120,
            crate::extra_data::followers::occlusion_plane(e, crate::word_as(list))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::multibound::FAMILY,
            0x00c3_9a80,
            crate::multibound::room::add_occluder(
                e,
                crate::word_as(children),
                crate::word_as(plane)
            )
        );
        return true;
    }
    let mut found = false;
    let mut multiple = false;
    let mut best = 0u32;
    let array = typed_call!(
        crate::pathing::FAMILY,
        0x006a_b360,
        crate::pathing::point::member_b4(e, crate::word_as(children))
    )
    .addr();
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array)) != 0 {
        // The original builds a `NiFrustumPlanes` and copies the node's
        // frustum here; both only feed a frustum test whose flag is never
        // set, so they are not translated.
        let array = typed_call!(
            crate::pathing::FAMILY,
            0x006a_b360,
            crate::pathing::point::member_b4(e, crate::word_as(children))
        )
        .addr();
        let mut cursor = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, array));
        while cursor != 0 {
            let array = typed_call!(
                crate::pathing::FAMILY,
                0x006a_b360,
                crate::pathing::point::member_b4(e, crate::word_as(children))
            )
            .addr();
            let item = e.with_stack(4, |e, cursor_slot| {
                e.mem.set_u32(cursor_slot.addr(), cursor);
                let item_address = typed_call!(
                    crate::scene::FAMILY,
                    0x0057_cbe0,
                    crate::scene::frame::list_step(
                        e,
                        crate::word_as(array),
                        crate::word_as(cursor_slot)
                    )
                )
                .into_ret()
                .u32();
                cursor = e.mem.u32(cursor_slot.addr());
                e.mem.u32(item_address)
            });
            if item == 0 {
                continue;
            }
            let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
            if !typed_call!(
                crate::geometry::FAMILY,
                0x00c3_4890,
                crate::geometry::occlusion::intersects_bound(
                    e,
                    crate::word_as(item),
                    crate::word_as(bound)
                )
            )
            .into_ret()
            .bool()
            {
                continue;
            }
            if !found {
                best = item;
                found = true;
                continue;
            }
            multiple = true;
            let parent = typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
            )
            .into_ret()
            .u32();
            if parent
                != typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_97a0,
                    crate::cell_refs::components::tesobjectcell_query_argument(
                        e,
                        crate::word_as(this)
                    )
                )
                .addr()
                && !is_actor(e, reference)
            {
                place_by_kind(e, this, reference, node);
            }
            break;
        }
        if found && !multiple {
            let node_3d = e
                .vcall(reference.addr(), REFERENCE_SLOT_GET_3D, &args![])
                .u32();
            let parent = typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(node_3d))
            )
            .into_ret()
            .u32();
            if parent
                != typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_c4c0,
                    crate::cell_refs::tes_p2::fn_0045c4c0(e, crate::word_as(best))
                )
                .into_ret()
                .u32()
            {
                add_to_portal_graph(e, this, node);
                attach_or_queue(e, reference, node, |e| {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0045_c4c0,
                        crate::cell_refs::tes_p2::fn_0045c4c0(e, crate::word_as(best))
                    )
                    .into_ret()
                    .u32()
                });
            }
        }
    }
    if !found {
        let parent = typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
        )
        .into_ret()
        .u32();
        if parent != slot_get(e, room_slot) {
            add_to_portal_graph(e, this, node);
            attach_or_queue(e, reference, node, |e| slot_get(e, room_slot));
        }
    }
    e.mem.set_u8(found_out.addr(), 1);
    !check_bounds || multiple
}

fn slot_get(e: &mut Engine, slot: Ptr) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

// Typed from 0054a070
/// Re-parents the loaded 3D of `reference` under the node of the cell's 3D
/// that fits it (`ret 0xc`). `update_all` forces the search even when the
/// reference does not need it; `check_bounds` (a byte) tests rooms by bound
/// instead of looking at the room the reference is keyed to.
///
/// Does nothing without a 3D, for the forms at `011ca23c` and `011ca238`,
/// or when the 3D already hangs under child 4. Otherwise, when the setting
/// at `011ca118` has text, the reference has no room key (extra data entry
/// `0x63`) and its base form type is not one of 0x2A..0x2D, 0x33 or 0x51 (it
/// "needs" a room), or when `update_all` is set, the 3D is placed by
/// trying, in order:
///
/// 1. the room of the reference's key and of the references linked to it
///    ([`fn_005497c0`]), unless `check_bounds`;
/// 2. every room of the loaded data's map at `+0x3C` that was not visited
///    yet (`walk_room_map`);
/// 3. the portal graph's rooms: the single one whose bound intersects the
///    3D takes it, several send it under child 4;
/// 4. child 0 of the cell's 3D for an actor, child 3 otherwise.
///
/// Finally a reference with an occlusion plane and no key hands the plane
/// to the portal graph. The compiler's exception frame is not translated.
pub fn fn_0054a070(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    reference: Ptr,
    update_all: u8,
    check_bounds: u8,
) {
    if reference.is_null()
        || e.vcall(reference.addr(), REFERENCE_SLOT_GET_3D, &args![])
            .u32()
            == 0
    {
        return;
    }
    if base_form(e, reference).addr() == e.global::<u32>(PORTAL_MARKER_FORM_23C)
        || base_form(e, reference).addr() == e.global::<u32>(ROOM_MARKER_FORM_238)
    {
        return;
    }
    let node_3d = e
        .vcall(reference.addr(), REFERENCE_SLOT_GET_3D, &args![])
        .u32();
    let parent = typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(node_3d))
    )
    .into_ret()
    .u32();
    if parent
        == typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_97a0,
            crate::cell_refs::components::tesobjectcell_query_argument(e, crate::word_as(this))
        )
        .addr()
    {
        return;
    }
    let mut needs = false;
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_4af0,
        crate::cell_refs::tes::fn_00454af0(e, crate::word_as(FEATURE_SETTING))
    )
    .into_ret()
    .bool()
    {
        let list = reference_extra_list(e, reference);
        if typed_call!(
            crate::extra_data::FAMILY,
            0x0042_1e10,
            crate::extra_data::followers::multibound_ref(e, crate::word_as(list))
        )
        .into_ret()
        .u32()
            == 0
        {
            let base = base_form(e, reference);
            let kind = form_type(e, base);
            // The compiler's switch: a byte table over `kind - 0x2A` says
            // "no" for these kinds and "needs" for every other.
            needs = !matches!(kind, 0x2a..=0x2d | 0x33 | 0x51);
        }
    }
    if needs || update_all != 0 {
        place_loaded_3d(
            e,
            this,
            reference,
            update_all != 0,
            needs,
            check_bounds != 0,
        );
    }
    let list = reference_extra_list(e, reference);
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0042_2120,
        crate::extra_data::followers::occlusion_plane(e, crate::word_as(list))
    )
    .into_ret()
    .u32()
        != 0
    {
        let list = reference_extra_list(e, reference);
        if typed_call!(
            crate::extra_data::FAMILY,
            0x0042_1e10,
            crate::extra_data::followers::multibound_ref(e, crate::word_as(list))
        )
        .into_ret()
        .u32()
            == 0
        {
            let graph = typed_call!(
                crate::dispatch::FAMILY,
                0x009d_9f20,
                crate::dispatch::methods::address_of_offset(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            let list = reference_extra_list(e, reference);
            let plane = typed_call!(
                crate::extra_data::FAMILY,
                0x0042_2120,
                crate::extra_data::followers::occlusion_plane(e, crate::word_as(list))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::multibound::FAMILY,
                0x00c5_ae70,
                crate::multibound::portals::add_occluder(
                    e,
                    crate::word_as(graph),
                    crate::word_as(plane)
                )
            );
        }
    }
}

/// The part of [`fn_0054a070`] under `update_all || needs`.
fn place_loaded_3d(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    reference: Ptr,
    update_all: bool,
    needs: bool,
    check_bounds: bool,
) {
    let node_3d = e
        .vcall(reference.addr(), REFERENCE_SLOT_GET_3D, &args![])
        .u32();
    // The function's locals: the node slot (+0), the scrap map of visited
    // keys (+4, 0x38 bytes), the found byte (+0x3C) and the scratch byte
    // (+0x3D).
    e.with_stack(0x40, |e, block| {
        let node_slot = block;
        let scrap_map = block.byte_add(4);
        let found_out = block.byte_add(0x3c);
        let scratch = block.byte_add(0x3d);
        typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(node_slot), crate::word_as(node_3d)));
        let player = e.global::<u32>(PLAYER_POINTER);
        if reference.addr() == player {
            let current = typed_call!(crate::ai::FAMILY, 0x0095_0be0, crate::ai::operations::player_character_get_current_3d(e, crate::word_as(player))).into_ret().u32();
            typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(node_slot), crate::word_as(current)));
        }
        let mut placed = false;
        typed_call!(crate::cell_refs::FAMILY, 0x0055_95e0, crate::cell_refs::operations::bs_scrap_map_bs_scrap_map(e, crate::word_as(scrap_map), crate::word_as(0x25u32), crate::word_as(0u32)));
        let list = reference_extra_list(e, reference);
        let key = typed_call!(crate::extra_data::FAMILY, 0x0042_1e10, crate::extra_data::followers::multibound_ref(e, crate::word_as(list))).into_ret().u32();
        if key != 0 && !check_bounds {
            typed_call!(crate::forms::FAMILY, 0x0055_94e0, crate::forms::unplaced_a_005::creature_notes_misc::map_set_at_u8(e, crate::word_as(scrap_map), crate::word_as(key), crate::word_as(1u32)));
            let node = slot_get(e, node_slot);
            placed = typed_call!(crate::cell_refs::FAMILY, 0x0054_97c0, crate::cell_refs::cell_updates::fn_005497c0(e, crate::word_as(this), crate::word_as(reference), crate::word_as(node), crate::word_as(key), crate::word_as(found_out), crate::word_as(check_bounds))).into_ret().bool();
            if !placed {
                let owner = reference_extra_list(e, Ptr::new(key));
                let mut cursor = typed_call!(crate::extra_data::FAMILY, 0x0042_07b0, crate::extra_data::rooms::room_data_masked(e, crate::word_as(owner))).into_ret().u32();
                while cursor != 0 {
                    let item_address =
                        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, cursor));
                    let item = e.mem.u32(item_address);
                    if item != 0 {
                        let list = reference_extra_list(e, Ptr::new(item));
                        let linked = typed_call!(crate::extra_data::FAMILY, 0x0042_0bc0, crate::extra_data::rooms::portal_word(e, crate::word_as(list), crate::word_as(0u32))).into_ret().u32();
                        if linked != 0 {
                            typed_call!(crate::forms::FAMILY, 0x0055_94e0, crate::forms::unplaced_a_005::creature_notes_misc::map_set_at_u8(e, crate::word_as(scrap_map), crate::word_as(linked), crate::word_as(1u32)));
                            let node = slot_get(e, node_slot);
                            placed = typed_call!(crate::cell_refs::FAMILY, 0x0054_97c0, crate::cell_refs::cell_updates::fn_005497c0(e, crate::word_as(this), crate::word_as(reference), crate::word_as(node), crate::word_as(linked), crate::word_as(found_out), crate::word_as(check_bounds))).into_ret().bool();
                        }
                        if !placed {
                            let list = reference_extra_list(e, Ptr::new(item));
                            let linked =
                                typed_call!(crate::extra_data::FAMILY, 0x0042_0bc0, crate::extra_data::rooms::portal_word(e, crate::word_as(list), crate::word_as(1u32))).into_ret().u32();
                            if linked != 0 {
                                let node = slot_get(e, node_slot);
                                placed = typed_call!(crate::cell_refs::FAMILY, 0x0054_97c0, crate::cell_refs::cell_updates::fn_005497c0(e, crate::word_as(this), crate::word_as(reference), crate::word_as(node), crate::word_as(linked), crate::word_as(found_out), crate::word_as(check_bounds))).into_ret().bool();
                                typed_call!(crate::forms::FAMILY, 0x0055_94e0, crate::forms::unplaced_a_005::creature_notes_misc::map_set_at_u8(e, crate::word_as(scrap_map), crate::word_as(linked), crate::word_as(1u32)));
                            }
                        }
                    }
                    cursor = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cursor));
                }
            }
        }
        if !placed {
            placed = walk_room_map(
                e,
                this,
                reference,
                RoomWalk {
                    update_all,
                    needs,
                    check_bounds,
                    node_slot,
                    scrap_map,
                    found_out,
                    scratch,
                },
            );
        }
        if !placed && e.mem.u8(found_out.addr()) == 0 {
            placed = search_portal_graph(e, this, reference);
        }
        if !placed && e.mem.u8(found_out.addr()) == 0 {
            if is_actor(e, reference) {
                let node_3d = e
                    .vcall(reference.addr(), REFERENCE_SLOT_GET_3D, &args![])
                    .u32();
                attach_under_child(e, this, reference, node_3d, 0);
            } else {
                let node_3d = e
                    .vcall(reference.addr(), REFERENCE_SLOT_GET_3D, &args![])
                    .u32();
                attach_under_child(e, this, reference, node_3d, 3);
            }
        }
        typed_call!(crate::cell_refs::FAMILY, 0x0055_96e0, crate::cell_refs::operations::scrap_heap_destruct(e, crate::word_as(scrap_map)));
        typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(node_slot)));
    });
}

/// The locals `walk_room_map` shares with [`place_loaded_3d`].
struct RoomWalk {
    update_all: bool,
    needs: bool,
    check_bounds: bool,
    node_slot: Ptr,
    scrap_map: Ptr,
    found_out: Ptr,
    scratch: Ptr,
}

/// Walks the loaded data's room map (`+0x3C`, room key to room node) until a
/// room takes the reference's 3D. Returns whether one did.
fn walk_room_map(e: &mut Engine, this: Ptr<TESObjectCELL>, reference: Ptr, w: RoomWalk) -> bool {
    let loaded = e.get(this, TESObjectCELL::pLoadedData);
    let map = loaded.byte_add(LOADED_DATA_ROOM_MAP);
    let mut placed = false;
    // The map position (+0) and the key (+4) the iteration fills.
    e.with_stack(8, |e, position| {
        let key_ptr = position.byte_add(4);
        let first = typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(map))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(position.addr(), first);
        while e.mem.u32(position.addr()) != 0 && !placed {
            // The entry's room goes to a local smart pointer slot.
            e.with_stack(4, |e, slot| {
                typed_call!(
                    crate::animation::FAMILY,
                    0x0063_3c90,
                    crate::animation::queued::pointer_init(
                        e,
                        crate::word_as(slot),
                        crate::word_as(0u32)
                    )
                );
                e.mem.set_u32(key_ptr.addr(), 0);
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0055_9120,
                    crate::pathing::obstacle_containers::reference_map_get_next(
                        e,
                        crate::word_as(map),
                        crate::word_as(position),
                        crate::word_as(key_ptr),
                        crate::word_as(slot)
                    )
                );
                let key = e.mem.u32(key_ptr.addr());
                walk_room_entry(e, this, reference, &w, key, slot, &mut placed);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_cec0,
                    crate::dispatch::refs::release_held(e, crate::word_as(slot))
                );
            });
        }
    });
    placed
}

/// One entry of [`walk_room_map`]; sets `placed` when a room took the 3D (the
/// walk then ends).
fn walk_room_entry(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    reference: Ptr,
    w: &RoomWalk,
    key: u32,
    slot: Ptr,
    placed: &mut bool,
) {
    if key == 0 || slot_get(e, slot) == 0 {
        return;
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_c850,
        crate::cell_refs::reference_updates::tesobjectrefr_get_slot_2(
            e,
            crate::word_as(w.scrap_map),
            crate::word_as(key),
            crate::word_as(w.scratch)
        )
    )
    .into_ret()
    .bool()
    {
        return;
    }
    if !w.needs && w.update_all {
        let room = slot_get(e, slot);
        if e.vcall(room, ROOM_NODE_SLOT_CHILDREN, &args![]).u32() == 0 {
            return;
        }
    }
    let room = slot_get(e, slot);
    let data = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(room))
    )
    .into_ret()
    .u32();
    if data == 0 {
        return;
    }
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_95a0,
        crate::cell_refs::object_refr_p2::fn_005695a0(
            e,
            crate::word_as(reference),
            crate::word_as(data)
        )
    ) && !w.update_all
    {
        let parent = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
        )
        .into_ret()
        .u32();
        let target = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_5960,
            crate::cell_refs::cell_state::register_loaded_marker(
                e,
                crate::word_as(parent),
                crate::word_as(key)
            )
        )
        .addr();
        if target != 0 {
            let node_3d = e
                .vcall(reference.addr(), REFERENCE_SLOT_GET_3D, &args![])
                .u32();
            e.vcall(target, NODE_SLOT_ATTACH_CHILD, &args![node_3d, 1u32]);
            *placed = true;
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_9ae0,
                crate::cell_refs::reference_streams::tesobjectrefr_invoke_has_multi_bound_data(
                    e,
                    crate::word_as(reference),
                    crate::word_as(key)
                )
            );
        }
        return;
    }
    let room = slot_get(e, slot);
    if e.vcall(room, ROOM_NODE_SLOT_CHILDREN, &args![]).u32() != 0 {
        let node = slot_get(e, w.node_slot);
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_97c0,
            crate::cell_refs::cell_updates::fn_005497c0(
                e,
                crate::word_as(this),
                crate::word_as(reference),
                crate::word_as(node),
                crate::word_as(key),
                crate::word_as(w.found_out),
                crate::word_as(w.check_bounds)
            )
        )
        .into_ret()
        .bool()
        {
            *placed = true;
            return;
        }
        return;
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9620,
        crate::cell_refs::reference_updates::tesobjectrefr_get_slot(
            e,
            crate::word_as(reference),
            crate::word_as(data)
        )
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::save::FAMILY,
            0x0084_4700,
            crate::save::refs::set_at(
                e,
                crate::word_as(ROOM_TASK_MAP),
                crate::word_as(reference),
                crate::word_as(key)
            )
        );
        let node_3d = e
            .vcall(reference.addr(), REFERENCE_SLOT_GET_3D, &args![])
            .u32();
        let task = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0x28u32))
        )
        .into_ret()
        .u32();
        let task = if task == 0 {
            Ptr::NULL
        } else {
            fn_0054aa80(e, Ptr::new(task), key, node_3d)
        };
        let manager = e.global::<u32>(TASK_MANAGER_POINTER);
        e.vcall(manager, TASK_MANAGER_SLOT_QUEUE, &args![task]);
        add_to_portal_graph_of_cell(e, this, reference);
    }
}

/// The tail of a room entry that queued a task: adds the reference's 3D to
/// the cell's portal graph (`00c5b370`).
fn add_to_portal_graph_of_cell(e: &mut Engine, this: Ptr<TESObjectCELL>, reference: Ptr) {
    let graph = typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f20,
        crate::dispatch::methods::address_of_offset(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    e.with_stack(4, |e, slot| {
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(e, crate::word_as(slot), crate::word_as(0u32))
        );
        let node_3d = e
            .vcall(reference.addr(), REFERENCE_SLOT_GET_3D, &args![])
            .u32();
        typed_call!(
            crate::multibound::FAMILY,
            0x00c5_b370,
            crate::multibound::portals::queue_detach(
                e,
                crate::word_as(graph),
                crate::word_as(node_3d)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(slot))
        );
    });
}

/// The portal graph search of [`fn_0054a070`]: the single room of the cell's
/// portal graph whose bound intersects the 3D takes it; if several do it goes
/// under child 4. Returns whether it placed the 3D.
fn search_portal_graph(e: &mut Engine, this: Ptr<TESObjectCELL>, reference: Ptr) -> bool {
    let graph = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_5b30,
        crate::cell_refs::components::tesobjectcell_query_node_allocate(e, crate::word_as(this))
    )
    .addr();
    let list = typed_call!(
        crate::scene::FAMILY,
        0x007d_6bb0,
        crate::scene::frame::member_at_14(e, crate::word_as(graph))
    )
    .addr();
    let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
    let mut best = 0u32;
    let mut seen = false;
    let mut multiple = false;
    let node_3d = e
        .vcall(reference.addr(), REFERENCE_SLOT_GET_3D, &args![])
        .u32();
    e.with_stack(4, |e, cursor| {
        e.mem.set_u32(cursor.addr(), first);
        while e.mem.u32(cursor.addr()) != 0 && !multiple {
            let list = typed_call!(
                crate::scene::FAMILY,
                0x007d_6bb0,
                crate::scene::frame::member_at_14(e, crate::word_as(graph))
            )
            .addr();
            let item_address = typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(e, crate::word_as(list), crate::word_as(cursor))
            )
            .into_ret()
            .u32();
            let item = e.mem.u32(item_address);
            let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node_3d));
            if typed_call!(
                crate::geometry::FAMILY,
                0x00c3_4890,
                crate::geometry::occlusion::intersects_bound(
                    e,
                    crate::word_as(item),
                    crate::word_as(bound)
                )
            )
            .into_ret()
            .bool()
            {
                if !seen {
                    seen = true;
                    best = item;
                } else {
                    best = 0;
                    multiple = true;
                }
            }
        }
    });
    if best != 0 {
        e.with_stack(4, |e, slot| {
            typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(slot),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                crate::multibound::FAMILY,
                0x00c5_b370,
                crate::multibound::portals::queue_detach(
                    e,
                    crate::word_as(graph),
                    crate::word_as(node_3d)
                )
            );
            attach_or_queue(e, reference, node_3d, |e| {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_c4c0,
                    crate::cell_refs::tes_p2::fn_0045c4c0(e, crate::word_as(best))
                )
                .into_ret()
                .u32()
            });
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(slot))
            );
        });
        return true;
    }
    if multiple {
        if typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(node_3d))
        )
        .into_ret()
        .u32()
            != typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_97a0,
                crate::cell_refs::components::tesobjectcell_query_argument(e, crate::word_as(this))
            )
            .addr()
            && !is_actor(e, reference)
        {
            place_by_kind(e, this, reference, node_3d);
        }
        return true;
    }
    false
}

/// The constructor under its address-form name (see
/// [`check_within_multi_bound_task_check_within_multi_bound_task`]).
fn fn_0054aa80(e: &mut Engine, this: Ptr, reference: u32, node: u32) -> Ptr {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_aa80,
        crate::cell_refs::lifecycle::check_within_multi_bound_task_check_within_multi_bound_task(
            e,
            crate::word_as(this),
            crate::word_as(Ptr::<()>::new(reference)),
            crate::word_as(node)
        )
    )
    .into_ret()
    .ptr()
}

// ---------------------------------------------------------------------------
// Second session: the functions from 0054b750 to 0054ee20.
// ---------------------------------------------------------------------------

/// First node of the cell's list of references (`009604f0`).
fn first_node(e: &mut Engine, cell: Ptr<TESObjectCELL>) -> u32 {
    typed_call!(
        crate::ai::FAMILY,
        0x0096_04f0,
        crate::ai::fields::playercharacter_member_address_at_ac(e, crate::word_as(cell))
    )
    .addr()
}

/// The reference a list node holds.
fn node_item(e: &mut Engine, node: u32) -> Ptr {
    let address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    Ptr::new(e.mem.u32(address))
}

/// The node after `node`.
fn node_next(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

/// The position of a reference: the address its virtual slot `0x1F4`
/// answers (three floats).
fn reference_position(e: &mut Engine, reference: Ptr) -> u32 {
    e.vcall(reference.addr(), REFERENCE_SLOT_POSITION, &args![])
        .u32()
}

/// Copies the three words of a vector.
fn copy_vector(e: &mut Engine, destination: u32, source: u32) {
    for i in 0..3 {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(destination + 4 * i, word);
    }
}

/// The name of an object (its virtual slot `0x130`) and its form id.
fn name_and_id(e: &mut Engine, object: Ptr) -> (u32, u32) {
    let id = form_id(e, object);
    let name = e.vcall(object.addr(), CELL_SLOT_GET_NAME, &args![]).u32();
    (name, id)
}

/// `|component|` scaled against `limit`: true when the scaled limit
/// (`004587d0`) is below the absolute value (`fabs`) of `component`.
fn component_exceeds(e: &mut Engine, component: f32, limit: f32) -> bool {
    let magnitude = typed_call!(
        crate::pathing::FAMILY,
        0x0040_8840,
        crate::pathing::point::abs(e, crate::word_as(component))
    )
    .into_ret()
    .f32();
    let scaled = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_87d0,
        crate::cell_refs::tes_p2::fn_004587d0(e, crate::word_as(limit))
    )
    .into_ret()
    .f32();
    f64::from(scaled) < f64::from(magnitude)
}

/// [`component_exceeds`] on the three floats at `vector`, stopping at the
/// first that does.
fn vector_exceeds(e: &mut Engine, vector: u32, limit: f32) -> bool {
    for i in 0..3 {
        let component = e.mem.f32(vector + 4 * i);
        if component_exceeds(e, component, limit) {
            return true;
        }
    }
    false
}

/// `|component| > 30000.0` (the double at `0102efb8`) for the float at
/// `address`, through `fabs`.
fn above_position_limit(e: &mut Engine, address: u32) -> bool {
    let component = e.mem.f32(address);
    let magnitude = typed_call!(
        crate::pathing::FAMILY,
        0x0040_8840,
        crate::pathing::point::abs(e, crate::word_as(component))
    )
    .into_ret()
    .f32();
    f64::from(magnitude) > e.global::<f64>(POSITION_LIMIT)
}

/// The opposite test, `|component| < 30000.0`.
fn below_position_limit(e: &mut Engine, address: u32) -> bool {
    let component = e.mem.f32(address);
    let magnitude = typed_call!(
        crate::pathing::FAMILY,
        0x0040_8840,
        crate::pathing::point::abs(e, crate::word_as(component))
    )
    .into_ret()
    .f32();
    f64::from(magnitude) < e.global::<f64>(POSITION_LIMIT)
}

// Typed from 0054c030
/// `TESObjectCELL::CalcRefCenterPoint` (Xbox PDB), `ret 4`: writes to `out`
/// the centre of the box that holds the references of the cell. `out` starts
/// as the default vector (`011f426c`). Under the reference lock, every
/// reference with a base form whose type is neither `0x1E` nor in `0x2A..=
/// 0x2D` takes part: when it lies more than 30000.0 away on x or y, or (from
/// the second reference on) outside the box scaled by the limit at
/// `0102efc0`, and has the extra data entry of type `0x0F`, the message at
/// `0102ef68` is printed and the reference is put back at its start position
/// (`virtual 0x170`); when it still is out of range afterwards, or has no such
/// entry, the message at `0102ef18` is printed and the reference is moved to
/// the placement [`tes_object_cell_get_coc_placement_info`] finds and left
/// out of the box. Every other reference widens the box by its position.
/// With at least one reference, the box is checked against the limit (an
/// error message with the cell's name and extents when it is too large) and
/// `out` becomes its centre.
///
/// The `006815c0` calls the compiler makes on its vector temporaries (they
/// return `this`) are kept.
pub fn tes_object_cell_calc_ref_center_point(e: &mut Engine, this: Ptr<TESObjectCELL>, out: Ptr) {
    copy_vector(e, out.addr(), DEFAULT_VECTOR);
    e.with_stack(0x100, |e, frame| {
        let f = frame.addr();
        // The running box: minimum (+0x00) and maximum (+0x10); scratch
        // vectors at +0x20 .. +0xE0.
        let (min, max) = (f, f + 0x10);
        let two = e.global::<f32>(TWO);
        let limit = e.global::<f32>(EXTENT_LIMIT);
        lock_enter(e, this);
        let mut count = 0u32;
        let flt_max = e.global::<f32>(FLOAT_MAX);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, min, flt_max, flt_max, flt_max)
        );
        let smallest = e.global::<f32>(SMALLEST_NORMAL_FLOAT);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, max, smallest, smallest, smallest)
        );
        let mut cursor = first_node(e, this);
        while cursor != 0 {
            let item = node_item(e, cursor);
            if !item.is_null() && !base_form(e, item).is_null() {
                let mut include = true;
                let base = base_form(e, item);
                let kind = form_type(e, base);
                if kind == FORM_TYPE_1E || (kind > 0x29 && kind <= 0x2d) {
                    include = false;
                } else {
                    let mut outside = false;
                    if count != 0 {
                        let sum = typed_call!(crate::pathing::FAMILY, 0x0043_9e90, crate::pathing::point::add(e, crate::word_as(min), crate::word_as(f + 0x20), crate::word_as(max))).addr();
                        let center = typed_call!(crate::dispatch::FAMILY, 0x0053_d280, crate::dispatch::math::divided(e, crate::word_as(sum), crate::word_as(f + 0x30), crate::word_as(two))).addr();
                        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f + 0x40));
                        let position = reference_position(e, item);
                        let offset = typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(center), crate::word_as(f + 0x50), crate::word_as(position))).addr();
                        outside = vector_exceeds(e, offset, limit);
                    }
                    let position = reference_position(e, item);
                    let far = above_position_limit(e, position) || {
                        let position = reference_position(e, item);
                        above_position_limit(e, position + 4)
                    };
                    if far || outside {
                        let mut fix = true;
                        let list = reference_extra_list(e, item);
                        if typed_call!(crate::dispatch::FAMILY, 0x0041_0220, crate::dispatch::extra::get_extra_data(e, crate::word_as(list), crate::word_as(0xfu32))).addr()
                            != 0
                        {
                            let (name, id) = name_and_id(e, item);
                            e.call(DEBUG_PRINT, &args![MESSAGE_RETURN_TO_START, name, id]);
                            let start = e
                                .vcall(item.addr(), REFERENCE_SLOT_170, &args![f + 0x60])
                                .u32();
                            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5830, crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(e, crate::word_as(item), crate::word_as(start)));
                            if outside {
                                let sum = typed_call!(crate::pathing::FAMILY, 0x0043_9e90, crate::pathing::point::add(e, crate::word_as(min), crate::word_as(f + 0x70), crate::word_as(max))).addr();
                                let center =
                                    typed_call!(crate::dispatch::FAMILY, 0x0053_d280, crate::dispatch::math::divided(e, crate::word_as(sum), crate::word_as(f + 0x80), crate::word_as(two))).addr();
                                typed_call!(
                                    leaf::FAMILY,
                                    0x0068_15c0,
                                    leaf::same_word(e, f + 0x90)
                                );
                                let position = reference_position(e, item);
                                let offset = typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(center), crate::word_as(f + 0xa0), crate::word_as(position))).addr();
                                outside = vector_exceeds(e, offset, limit);
                            }
                            let position = reference_position(e, item);
                            if below_position_limit(e, position) {
                                let position = reference_position(e, item);
                                if below_position_limit(e, position + 4) && !outside {
                                    fix = false;
                                }
                            }
                        }
                        if fix {
                            let (name, id) = name_and_id(e, item);
                            e.call(DEBUG_PRINT, &args![MESSAGE_MOVE_TO_SAFE_PLACE, name, id]);
                            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f + 0xb0));
                            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f + 0xbc));
                            typed_call!(crate::cell_refs::FAMILY, 0x0054_cfd0, crate::cell_refs::scene_effects::tes_object_cell_get_coc_placement_info(e, crate::word_as(this), crate::word_as(Ptr::<()>::new(f + 0xb0)), crate::word_as(Ptr::<()>::new(f + 0xbc))));
                            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5830, crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(e, crate::word_as(item), crate::word_as(f + 0xb0)));
                            include = false;
                        }
                    }
                }
                if include {
                    for axis in 0..3u32 {
                        let position = reference_position(e, item);
                        let value = e.mem.f32(position + 4 * axis);
                        let current = e.mem.f32(min + 4 * axis);
                        let smaller = typed_call!(crate::draw_f::FAMILY, 0x0040_ebd0, crate::draw_f::helpers::float_min(e, crate::word_as(current), crate::word_as(value))).into_ret().f32();
                        e.mem.set_f32(min + 4 * axis, smaller);
                    }
                    for axis in 0..3u32 {
                        let position = reference_position(e, item);
                        let value = e.mem.f32(position + 4 * axis);
                        let current = e.mem.f32(max + 4 * axis);
                        let larger = typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(current), crate::word_as(value))).into_ret().f32();
                        e.mem.set_f32(max + 4 * axis, larger);
                    }
                    count += 1;
                }
            }
            cursor = node_next(e, cursor);
        }
        if count > 0 {
            let extent = typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(max), crate::word_as(f + 0xd0), crate::word_as(min))).addr();
            let mut too_large = false;
            for axis in 0..3u32 {
                let scaled = typed_call!(crate::cell_refs::FAMILY, 0x0045_87d0, crate::cell_refs::tes_p2::fn_004587d0(e, crate::word_as(limit))).into_ret().f32();
                if f64::from(e.mem.f32(extent + 4 * axis)) > f64::from(scaled) {
                    too_large = true;
                    break;
                }
            }
            if too_large {
                let scaled = typed_call!(crate::cell_refs::FAMILY, 0x0045_87d0, crate::cell_refs::tes_p2::fn_004587d0(e, crate::word_as(limit))).into_ret().f32();
                let (name, id) = name_and_id(e, this.cast());
                let (x, y, z) = (
                    f64::from(e.mem.f32(extent)),
                    f64::from(e.mem.f32(extent + 4)),
                    f64::from(e.mem.f32(extent + 8)),
                );
                e.call(
                    DEBUG_PRINT,
                    &args![
                        MESSAGE_INTERIOR_TOO_LARGE,
                        name,
                        id,
                        x,
                        y,
                        z,
                        f64::from(scaled)
                    ],
                );
            }
            let sum = typed_call!(crate::pathing::FAMILY, 0x0043_9e90, crate::pathing::point::add(e, crate::word_as(min), crate::word_as(f + 0xe0), crate::word_as(max))).addr();
            let center = typed_call!(crate::dispatch::FAMILY, 0x0053_d280, crate::dispatch::math::divided(e, crate::word_as(sum), crate::word_as(f + 0xf0), crate::word_as(two))).addr();
            copy_vector(e, out.addr(), center);
        }
        lock_leave(e, this);
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0054_97c0,
            fn_005497c0(Ptr<TESObjectCELL>, Ptr, u32, u32, Ptr, bool) -> bool
        ),
        entry!(0x0054_a070, fn_0054a070(Ptr<TESObjectCELL>, Ptr, u8, u8)),
        entry!(
            0x0054_c030,
            tes_object_cell_calc_ref_center_point(Ptr<TESObjectCELL>, Ptr)
        ),
    ]
}
