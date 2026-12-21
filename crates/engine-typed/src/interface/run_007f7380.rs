use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

const NODE_SET_NEXT: u32 = 0x006e_cd40;
const NODE_DELETE: u32 = 0x0047_02f0;
/// The interface manager (`004b7210`) and `InterfaceManager::SetCurrentFocusTarget`
/// (`00715860`, `RET 0xc`), `Tile::TextToTrait` (`00a01860`, cdecl) of `"_num_filtered"`
/// (`0106f8d0`), the tile's float trait (`00a011b0`, `RET 4`, `ST0`) and its setter
/// (`00a012d0`, `RET 0xc`), 1.0 (`01012070`, `double`).
const INTERFACE_MANAGER: u32 = 0x004b_7210;
const SET_CURRENT_FOCUS_TARGET: u32 = 0x0071_5860;
const TEXT_TO_TRAIT: u32 = 0x00a0_1860;
const NUM_FILTERED_NAME: u32 = 0x0106_f8d0;
const TILE_GET_FLOAT: u32 = 0x00a0_11b0;
const TILE_SET_FLOAT: u32 = 0x00a0_12d0;
const ONE_DOUBLE: u32 = 0x0101_2070;
/// The list box's flag test (`007242c0`, `RET 4`), its synchronisation
/// (`ListBox<unsigned int>::Synchronize`, `00726090`), the tile's release (`004459e0`,
/// `RET 4`) and `MemoryManager` free (`00401030`, cdecl).
const LIST_BOX_FLAG_007242C0: u32 = 0x0072_42c0;
const LIST_BOX_SYNCHRONIZE: u32 = 0x0072_6090;
const TILE_RELEASE_004459E0: u32 = 0x0044_59e0;
const FREE: u32 = 0x0040_1030;

// Typed from 007f7380
/// Unnamed (`thiscall` on a list box, `RET 8`: the node to remove and the node before
/// it): false without a node. Removes the node's item: when it is the selected tile
/// (+0x10) the selection moves to the next item's tile (or the previous one's, when not
/// the same node) and the interface focuses it (`SetCurrentFocusTarget(tile, 0xfc3,
/// 1)`); with a parent tile (+0xc) and the item's byte +8 set, the parent's
/// `"_num_filtered"` is lowered by one; the item's tile is deleted (slot 0 with 1), with
/// flag 1 (`007242c0`) its +4 released (`004459e0`), and the item freed. The node is
/// unlinked: the list's own head (+4) takes the second node's item and next (the second
/// node deleted), or becomes empty; any other node is skipped by the previous one and
/// deleted. With flag 0 the box is synchronised. True.
pub fn fn_007f7380(e: &mut Engine, this: Ptr, node: u32, previous: u32) -> bool {
    let base = this.addr();
    if node == 0 {
        return false;
    }
    let item_of = |e: &mut Engine, node: u32| {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        e.mem.u32(slot)
    };
    let item = item_of(e, node);
    if e.mem.u32(item) == e.mem.u32(base + 0x10) {
        let selected = if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node)) != 0 {
            let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            let item = item_of(e, next);
            e.mem.u32(item)
        } else if previous != 0 && previous != node {
            let item = item_of(e, previous);
            e.mem.u32(item)
        } else {
            0
        };
        e.mem.set_u32(base + 0x10, selected);
        if e.mem.u32(base + 0x10) != 0 {
            let tile = e.mem.u32(base + 0x10);
            let manager = typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::interface::FAMILY,
                0x0071_5860,
                crate::interface::interface_manager::interface_manager_set_current_focus_target(
                    e,
                    crate::word_as(manager),
                    crate::word_as(tile),
                    crate::word_as(0xfc3u32),
                    crate::word_as(1u32)
                )
            );
        }
    }
    if e.mem.u32(base + 0xc) != 0 {
        let item = item_of(e, node);
        if e.mem.u8(item + 8) != 0 {
            let which = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(NUM_FILTERED_NAME))
            )
            .into_ret()
            .u32();
            let parent = e.mem.u32(base + 0xc);
            let count = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(e, crate::word_as(parent), crate::word_as(which))
            )
            .into_ret()
            .f64();
            let lowered = x87_store32(x87_sub(count, e.global::<f64>(ONE_DOUBLE)));
            let which = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(NUM_FILTERED_NAME))
            )
            .into_ret()
            .u32();
            let parent = e.mem.u32(base + 0xc);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_12d0,
                crate::dispatch::tile::set_float(
                    e,
                    crate::word_as(parent),
                    crate::word_as(which),
                    crate::word_as(x87_quiet_bits(lowered)),
                    crate::word_as(1u32)
                )
            );
        }
    }
    let item = item_of(e, node);
    let tile = e.mem.u32(item);
    if tile != 0 {
        e.vcall(tile, 0, &args![1u32]);
    }
    if typed_call!(
        crate::interface::FAMILY,
        0x0072_42c0,
        crate::interface::menu_manager_p2::fn_007242c0(
            e,
            crate::word_as(this),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .bool()
    {
        let item = item_of(e, node);
        let other = e.mem.u32(item + 4);
        if other != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_59e0,
                crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                    e,
                    crate::word_as(other),
                    crate::word_as(1u32)
                )
            );
        }
    }
    let item = item_of(e, node);
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(item))
    );
    let head = if base != 0 { base + 4 } else { 0 };
    if node == head {
        if e.mem.u32(base + 8) != 0 {
            let second = e.mem.u32(base + 8);
            let after = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, second));
            e.mem.set_u32(base + 8, after);
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, second));
            let moved = e.mem.u32(slot);
            e.mem.set_u32(base + 4, moved);
            typed_call!(
                crate::ai::FAMILY,
                0x006e_cd40,
                crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                    e,
                    crate::word_as(second),
                    crate::word_as(0u32)
                )
            );
            if second != 0 {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0047_02f0,
                    crate::scene::containers::list_delete(
                        e,
                        crate::word_as(second),
                        crate::word_as(1u32)
                    )
                );
            }
        } else {
            e.mem.set_u32(base + 4, 0);
        }
    } else {
        let after = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        typed_call!(
            crate::ai::FAMILY,
            0x006e_cd40,
            crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                e,
                crate::word_as(previous),
                crate::word_as(after)
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x006e_cd40,
            crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                e,
                crate::word_as(node),
                crate::word_as(0u32)
            )
        );
        // Always true here (a null node returned early); the code tests it again.
        if node != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x0047_02f0,
                crate::scene::containers::list_delete(
                    e,
                    crate::word_as(node),
                    crate::word_as(1u32)
                )
            );
        }
    }
    if typed_call!(
        crate::interface::FAMILY,
        0x0072_42c0,
        crate::interface::menu_manager_p2::fn_007242c0(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::interface::FAMILY,
            0x0072_6090,
            crate::interface::menu_manager_p2::list_box_unsigned_int_synchronize(
                e,
                crate::word_as(this)
            )
        );
    }
    true
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x007f_7380, fn_007f7380(Ptr, u32, u32) -> bool)]
}
