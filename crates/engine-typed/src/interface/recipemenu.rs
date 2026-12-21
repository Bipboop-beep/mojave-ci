use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `ListBox<T>` (Xbox PDB `ListBox<StartMenu::Option *>`), 0x30 bytes: the
    /// vtable, an embedded `BSSimpleList` (first node at +4: item, next at
    /// +8) and the list's tiles and counters. The exe's instances for
    /// `StartMenu::Option`, `int` and `BGSSaveLoadFileEntry` share it.
    pub struct ListBox: 0x30 {
        /// `pContainerRect` (Xbox PDB): the tile the items are laid out in.
        0x0C pContainerRect: Ptr,
        /// `pHighlightedItem` (Xbox PDB).
        0x10 pHighlightedItem: Ptr,
        /// `pScrollBar` (Xbox PDB).
        0x14 pScrollBar: Ptr,
        /// `pTemplateName` (Xbox PDB): `const char *`.
        0x18 pTemplateName: Ptr,
        /// `usNextIndex` (Xbox PDB).
        0x1C usNextIndex: u16,
        /// `fTotalListHeight` (Xbox PDB).
        0x20 fTotalListHeight: f32,
        /// `fSavedHighlightIndex` (Xbox PDB).
        0x24 fSavedHighlightIndex: f32,
        /// `fSavedScrollbarValue` (Xbox PDB).
        0x28 fSavedScrollbarValue: f32,
        /// `usFlags` (Xbox PDB).
        0x2C usFlags: u16,
    }
}

// Typed from 007273f0
/// Whether all fourteen tile pointers from +0x28 of the menu (`this`) are
/// set (the recipe menu's tile table; the class layout is not declared
/// here).
pub fn fn_007273f0(e: &mut Engine, this: Ptr) -> bool {
    (0..0xe).all(|i| e.mem.u32(this.addr().wrapping_add(0x28 + 4 * i)) != 0)
}
/// `MemoryManager` allocate (`00401000`) and free (`00401030`), `cdecl`.
const ALLOCATE: u32 = 0x0040_1000;
const NODE_SET_NEXT: u32 = 0x006e_cd40;
/// `004459e0` (`thiscall`, `RET 4`): the item data's deleting call, given 1.
const ITEM_DATA_DELETE: u32 = 0x0044_59e0;
/// `007242c0` (`thiscall`, `RET 4`): whether the list box has a flag (by bit number);
/// `007242f0` (`thiscall`, `RET 4`): whether a tile is one of the list's items.
const LIST_BOX_HAS_FLAG: u32 = 0x0072_42c0;
/// Tile functions: `Tile::AddUserTrait` (`cdecl`), `Tile::TextToTrait` (`cdecl`), the float
/// setter `00a012d0` (`RET 0xc`), `Tile::Poke` (`00a01290`, `RET 8`), the float getter
/// `00a011b0` (`RET 4`, `ST0`), `Tile::IsTrue` (`00a01230`, `RET 4`), the integer setter
/// `00700320` (`RET 8`), the string setter `00a01350` (`RET 0xc`), `Tile::GetValue`
/// (`00a00f30`, `RET 4`), `Tile::GetValueQ` (`00a00e90`, `RET 4`), the named descendant
/// look-up `00a08b20` (`cdecl`), `Tile::GetChildByName` (`00a03da0`, `RET 4`),
/// `Tile::AddNeedsUpdate` (`00a07530`, `RET 4`), the byte getter `0071aa80` and setter
/// `0071aa60` (`RET 4`), `Tile::GetMenu` (`00a03c90`), `Tile::GetMenuTile` (`00a03d40`).
const ADD_USER_TRAIT: u32 = 0x00a0_0940;
const TEXT_TO_TRAIT: u32 = 0x00a0_1860;
const TILE_SET_FLOAT: u32 = 0x00a0_12d0;
const TILE_POKE: u32 = 0x00a0_1290;
const TILE_GET_FLOAT: u32 = 0x00a0_11b0;
const TILE_SET_INT: u32 = 0x0070_0320;
const TILE_SET_STRING: u32 = 0x00a0_1350;
const TILE_GET_VALUE: u32 = 0x00a0_0f30;
const TILE_GET_VALUE_Q: u32 = 0x00a0_0e90;
const TILE_GET_MENU: u32 = 0x00a0_3c90;
const TILE_GET_MENU_TILE: u32 = 0x00a0_3d40;
/// `00715c60` (`thiscall`, `RET 8`): sets an integer value of a tile.
const TILE_SET_INTEGER_VALUE: u32 = 0x0071_5c60;
/// `Menu::RenderTemplate` (`00a1ddb0`, `RET 0xc`).
const MENU_RENDER_TEMPLATE: u32 = 0x00a1_ddb0;
/// The item constructor (`007a62e0`, `RET 8`), the sorted insert (`007a7eb0`, `RET 8`),
/// the append (`00905820`, `RET 4`), `InitTilePosition` (`007269d0`, `RET 4`), the item
/// count (`00726c40`), the embedded list's sort (`0083fd60`, `RET 4`).
const ITEM_CONSTRUCT: u32 = 0x007a_62e0;
const LIST_INSERT_SORTED: u32 = 0x007a_7eb0;
const LIST_APPEND: u32 = 0x0090_5820;
const INIT_TILE_POSITION: u32 = 0x0072_69d0;
const LIST_BOX_COUNT_00726C40: u32 = 0x0072_6c40;
/// The tile value's actions (`00a09200`, `00a09130`, `00a09080`, `00a09410`).
const VALUE_CLEAR_ACTIONS: u32 = 0x00a0_9200;
const VALUE_ADD_ACTION_TILE: u32 = 0x00a0_9130;
const VALUE_ADD_ACTION_FLOAT: u32 = 0x00a0_9080;
const VALUE_CALCULATE: u32 = 0x00a0_9410;
/// `_ftol2_sse` (`00ec62c0`), `004e4430` (`cdecl`, a `float`, `ST0`), `00647b70` (`cdecl`,
/// two `int`s), `004bd510` (`cdecl`, two `float`s, `ST0`), `0040ebd0` (`cdecl`, two
/// `float`s, `ST0`).
const FTOL2: u32 = 0x00ec_62c0;
const SCROLL_ROUND_004BD510: u32 = 0x004b_d510;
const FLOAT_PAIR_0040EBD0: u32 = 0x0040_ebd0;
/// `004b7210` (the interface manager), its `00715860` (`thiscall`, `RET 0xc`: the current
/// focus target) and `004b71d0` (no arguments, a `bool`).
const INTERFACE_MANAGER: u32 = 0x004b_7210;
const SET_CURRENT_FOCUS_TARGET: u32 = 0x0071_5860;
const FLAG_004B71D0: u32 = 0x004b_71d0;
/// `"_number_of_visible_items"`, `"_num_filtered"`, `"_enabled"`, `"_highlight_y"`,
/// `"_selected_height"`, `"lb_highlight_box"`, `"top"`, `"bottom"`, `"left"`, `"right"`,
/// `"_scroll_delta"`, `"_number_of_items"`, `"_current_value"`, `"_SetInCode"`.
const NUMBER_OF_VISIBLE_ITEMS_TEXT: u32 = 0x0106_f860;
const NUM_FILTERED_TEXT: u32 = 0x0106_f8d0;
const ENABLED_TEXT: u32 = 0x0107_0244;
const HIGHLIGHT_Y_TEXT: u32 = 0x0106_f8c0;
const SELECTED_HEIGHT_TEXT: u32 = 0x0106_f8ac;
const CURRENT_VALUE_TEXT: u32 = 0x0107_02d8;
const SET_IN_CODE_TEXT: u32 = 0x0107_0250;
/// `0.0` and `1.0` (`double`s).
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_DOUBLE: u32 = 0x0101_2070;

/// A trait id kept in a function-local static: the guard word (bit `bit` says it has been
/// looked up) and the id.
#[derive(Clone, Copy)]
struct StaticTrait {
    guard: u32,
    bit: u32,
    cache: u32,
    name: u32,
}

/// Looks the static trait id up the first time (the guard bit is set before
/// `Tile::AddUserTrait(name, -1)` runs, as the code does); returns the id read back.
fn static_trait(e: &mut Engine, which: StaticTrait) -> u32 {
    if e.mem.u32(which.guard) & which.bit == 0 {
        let guard = e.mem.u32(which.guard);
        e.mem.set_u32(which.guard, guard | which.bit);
        let id = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(which.name),
                crate::word_as(0xffff_ffffu32)
            )
        )
        .into_ret()
        .u32();
        e.mem.set_u32(which.cache, id);
    }
    e.mem.u32(which.cache)
}

type ListBoxMethod = fn(&mut Engine, Ptr<ListBox>);
type ListBoxTest = fn(&mut Engine, Ptr<ListBox>) -> bool;
type ListBoxCount = fn(&mut Engine, Ptr<ListBox>) -> i32;

/// One of this unit's list box instances: its vtable, its own methods (direct calls by
/// address) and the function-local statics they keep trait ids in.
#[derive(Clone, Copy)]
struct RecipeListBox {
    vtable: u32,
    remove_all: ListBoxMethod,
    synchronize: ListBoxMethod,
    is_enabled: ListBoxTest,
    update_highlight_box_pos: ListBoxMethod,
    set_total_list_height: ListBoxMethod,
    num_unfiltered: ListBoxCount,
    /// `IsEnabled`'s `"_enabled"` id.
    enabled_trait: StaticTrait,
    /// `UpdateHighlightBoxPos`'s `"_highlight_y"` (bit 1) and `"_selected_height"` (bit 2)
    /// ids.
    highlight_y_trait: StaticTrait,
    selected_height_trait: StaticTrait,
    /// `NumUnfiltered`'s `"_num_filtered"` id.
    num_filtered_trait: StaticTrait,
}

/// The statics of an instance from its three guard words (each id just below its guard;
/// `UpdateHighlightBoxPos`'s `"_highlight_y"` 4 below, `"_selected_height"` 8 below), as
/// the methods' disassembly uses them.
const fn statics([enabled, highlight, num_filtered]: [u32; 3]) -> [StaticTrait; 4] {
    [
        StaticTrait {
            guard: enabled,
            bit: 1,
            cache: enabled - 4,
            name: ENABLED_TEXT,
        },
        StaticTrait {
            guard: highlight,
            bit: 1,
            cache: highlight - 4,
            name: HIGHLIGHT_Y_TEXT,
        },
        StaticTrait {
            guard: highlight,
            bit: 2,
            cache: highlight - 8,
            name: SELECTED_HEIGHT_TEXT,
        },
        StaticTrait {
            guard: num_filtered,
            bit: 1,
            cache: num_filtered - 4,
            name: NUM_FILTERED_TEXT,
        },
    ]
}

const RECIPE_STATICS: [StaticTrait; 4] = statics([0x011d_8f58, 0x011d_8f64, 0x011d_8f50]);
const COMPONENT_STATICS: [StaticTrait; 4] = statics([0x011d_8f6c, 0x011d_8f78, 0x011d_8f94]);

/// `ListBox<TESRecipe *>` (vtable `010705d4`).
const RECIPE_LIST_BOX: RecipeListBox = RecipeListBox {
    vtable: 0x0107_05d4,
    remove_all: |e, this| {
        typed_call!(
            crate::interface::FAMILY,
            0x0072_9d80,
            crate::interface::menu_lists::recipe_remove_all(e, crate::word_as(this))
        );
    },
    synchronize: |e, this| {
        typed_call!(
            crate::interface::FAMILY,
            0x0072_bb60,
            crate::interface::menu_lists::recipe_synchronize(e, crate::word_as(this))
        );
    },
    is_enabled: |e, this| {
        typed_call!(
            crate::interface::FAMILY,
            0x0072_bc30,
            crate::interface::menu_lists::recipe_is_enabled(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
    },
    update_highlight_box_pos: |e, this| {
        typed_call!(
            crate::interface::FAMILY,
            0x0072_bce0,
            crate::interface::menu_lists::recipe_update_highlight_box_pos(e, crate::word_as(this))
        );
    },
    set_total_list_height: |e, this| {
        typed_call!(
            crate::interface::FAMILY,
            0x0072_c000,
            crate::interface::menu_lists::recipe_set_total_list_height(e, crate::word_as(this))
        );
    },
    num_unfiltered: |e, this| {
        typed_call!(
            crate::interface::FAMILY,
            0x0072_bab0,
            crate::interface::menu_lists::recipe_count_unfiltered(e, crate::word_as(this))
        )
        .into_ret()
        .i32()
    },
    enabled_trait: RECIPE_STATICS[0],
    highlight_y_trait: RECIPE_STATICS[1],
    selected_height_trait: RECIPE_STATICS[2],
    num_filtered_trait: RECIPE_STATICS[3],
};
/// `ListBox<TESRecipeComponent *>` (vtable `01070610`).
const COMPONENT_LIST_BOX: RecipeListBox = RecipeListBox {
    vtable: 0x0107_0610,
    remove_all: |e, this| {
        typed_call!(
            crate::interface::FAMILY,
            0x0072_aba0,
            crate::interface::menu_lists::recipe_component_remove_all(e, crate::word_as(this))
        );
    },
    synchronize: |e, this| {
        typed_call!(
            crate::interface::FAMILY,
            0x0072_c130,
            crate::interface::menu_lists::recipe_component_synchronize(e, crate::word_as(this))
        );
    },
    is_enabled: |e, this| {
        typed_call!(
            crate::interface::FAMILY,
            0x0072_c200,
            crate::interface::menu_lists::recipe_component_is_enabled(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
    },
    update_highlight_box_pos: |e, this| {
        typed_call!(
            crate::interface::FAMILY,
            0x0072_c2b0,
            crate::interface::menu_lists::recipe_component_update_highlight_box_pos(
                e,
                crate::word_as(this)
            )
        );
    },
    set_total_list_height: |e, this| {
        typed_call!(
            crate::interface::FAMILY,
            0x0072_c5d0,
            crate::interface::menu_lists::recipe_component_set_total_list_height(
                e,
                crate::word_as(this)
            )
        );
    },
    num_unfiltered: |e, this| {
        typed_call!(
            crate::interface::FAMILY,
            0x0072_ccd0,
            crate::interface::menu_lists::recipe_component_num_unfiltered(e, crate::word_as(this))
        )
        .into_ret()
        .i32()
    },
    enabled_trait: COMPONENT_STATICS[0],
    highlight_y_trait: COMPONENT_STATICS[1],
    selected_height_trait: COMPONENT_STATICS[2],
    num_filtered_trait: COMPONENT_STATICS[3],
};

/// `ListBox<TESRecipe *>::Filter`'s `"_num_filtered"` id.
const RECIPE_FILTER_TRAIT: StaticTrait = StaticTrait {
    guard: 0x011d_8f48,
    bit: 1,
    cache: 0x011d_8f44,
    name: NUM_FILTERED_TEXT,
};

/// The item word of a list node, reached through `006815c0` as the code does.
fn node_item(e: &mut Engine, node: u32) -> u32 {
    let node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(node)
}

/// The next node (`00726070`, the word at +4).
fn node_next(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

/// The first node of the embedded list (`this + 4`; the code guards a null `this`).
fn first_node(this: Ptr<ListBox>) -> u32 {
    if this.is_null() {
        0
    } else {
        this.addr() + 4
    }
}

/// `FCOMP; FNSTSW AX; TEST AH,0x41; JNZ`: the code goes on only when the value is strictly
/// above the other (not less, equal or unordered).
fn above(a: f64, b: f64) -> bool {
    a.partial_cmp(&b) == Some(std::cmp::Ordering::Greater)
}

/// An item tile's index trait (`0xfac`) as the code reads it: the float getter, then
/// `_ftol2`.
fn tile_index(e: &mut Engine, tile: u32) -> i32 {
    let value = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfacu32))
    )
    .into_ret()
    .f64();
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    )
    .into_ret()
    .i32()
}

/// `AddItem`: with a container and a template name (`template`, else `pTemplateName`),
/// renders the template in the container's menu (`Menu::RenderTemplate`), gives the new
/// tile trait `0xfaa` -1 when it has none and the text `text` (trait `0xfc4`) when there
/// is one, and adds an item (tile, `data`): sorted with `compare` (then `Synchronize` when
/// flag 0 is set) or appended (then, with flag 0, `InitTilePosition` and
/// `SetTotalListHeight`, and the tile gets the next index as trait `0xfac`). When the list
/// then counts 1 (`00726c40`) and the container's `"_number_of_visible_items"` is above
/// `0.0`, the container's height value (`0xfb0`) is rebuilt from the tile's height times
/// that number. Returns the tile, or 0 without a container or template.
fn list_box_add_item(
    e: &mut Engine,
    this: Ptr<ListBox>,
    kind: RecipeListBox,
    [data, text, compare, template]: [u32; 4],
) -> u32 {
    if e.get(this, ListBox::pContainerRect).is_null() {
        return 0;
    }
    if e.get(this, ListBox::pTemplateName).is_null() && template == 0 {
        return 0;
    }
    let name = if template != 0 {
        template
    } else {
        e.get(this, ListBox::pTemplateName).addr()
    };
    let container = e.get(this, ListBox::pContainerRect);
    let menu = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(container))
    )
    .addr();
    let container = e.get(this, ListBox::pContainerRect);
    let tile = typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_ddb0,
        crate::dispatch::menu_archive::render_template(
            e,
            crate::word_as(menu),
            crate::word_as(container),
            crate::word_as(name),
            crate::word_as(0u32)
        )
    )
    .addr();
    if typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0f30,
        crate::dispatch::tile::get_value(e, crate::word_as(tile), crate::word_as(0xfaau32))
    )
    .addr()
        == 0
    {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(0xfaau32),
                crate::word_as(0xffff_ffffu32)
            )
        );
    }
    if text != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile),
                crate::word_as(0xfc4u32),
                crate::word_as(text),
                crate::word_as(1u32)
            )
        );
    }
    // The item is built with the address of the `data` argument's stack slot.
    let build_item = |e: &mut Engine| {
        e.with_stack(4, |e, data_slot| {
            e.mem.set_u32(data_slot.addr(), data);
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(0xcu32))
            )
            .into_ret()
            .u32();
            if block != 0 {
                typed_call!(
                    crate::interface::FAMILY,
                    0x007a_62e0,
                    crate::interface::map_menu::fn_007a62e0(
                        e,
                        crate::word_as(block),
                        crate::word_as(tile),
                        crate::word_as(data_slot)
                    )
                )
                .addr()
            } else {
                0
            }
        })
    };
    if compare != 0 {
        let item = build_item(e);
        typed_call!(
            crate::magic::FAMILY,
            0x007a_7eb0,
            crate::magic::active_effect::bs_simple_list_active_effect_insert(
                e,
                crate::word_as(this.addr() + 4),
                crate::word_as(item),
                crate::word_as(compare)
            )
        );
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
            (kind.synchronize)(e, this);
        }
    } else {
        let item = build_item(e);
        e.with_stack(4, |e, item_slot| {
            e.mem.set_u32(item_slot.addr(), item);
            typed_call!(
                crate::ai::FAMILY,
                0x0090_5820,
                crate::ai::actor_state::highprocess_update_operator_new(
                    e,
                    crate::word_as(this.addr() + 4),
                    crate::word_as(item_slot)
                )
            );
        });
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
                0x0072_69d0,
                crate::interface::menu_selection::list_box_init_tile_position(
                    e,
                    crate::word_as(this),
                    crate::word_as(tile)
                )
            );
            (kind.set_total_list_height)(e, this);
        }
        let index = e.get(this, ListBox::usNextIndex);
        e.set(this, ListBox::usNextIndex, index.wrapping_add(1));
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(0xfacu32),
                crate::word_as(u32::from(index))
            )
        );
    }
    if typed_call!(
        crate::interface::FAMILY,
        0x0072_6c40,
        crate::interface::small_units::fn_00726c40(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        == 1
    {
        let visible = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(NUMBER_OF_VISIBLE_ITEMS_TEXT),
                crate::word_as(0xffff_ffffu32)
            )
        )
        .into_ret()
        .u32();
        let container = e.get(this, ListBox::pContainerRect);
        let count = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(container), crate::word_as(visible))
        )
        .into_ret()
        .f64();
        let zero: f64 = e.global(ZERO_DOUBLE);
        if above(count, zero) {
            let container = e.get(this, ListBox::pContainerRect);
            let value = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0e90,
                crate::dispatch::tile::get_value_q(
                    e,
                    crate::word_as(container),
                    crate::word_as(0xfb0u32)
                )
            )
            .addr();
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_9200,
                crate::dispatch::tile::clear_actions(e, crate::word_as(value))
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_9130,
                crate::dispatch::tile_graph::add_reference_action(
                    e,
                    crate::word_as(value),
                    crate::word_as(0x7d0u32),
                    crate::word_as(tile),
                    crate::word_as(0xfb0u32)
                )
            );
            let visible = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0940,
                crate::dispatch::tile_graph::add_user_trait(
                    e,
                    crate::word_as(NUMBER_OF_VISIBLE_ITEMS_TEXT),
                    crate::word_as(0xffff_ffffu32)
                )
            )
            .into_ret()
            .u32();
            let container = e.get(this, ListBox::pContainerRect);
            let count = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(container),
                    crate::word_as(visible)
                )
            )
            .into_ret()
            .f64();
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_9080,
                crate::dispatch::tile_graph::value_add_action(
                    e,
                    crate::word_as(value),
                    crate::word_as(0x7d3u32),
                    crate::word_as(x87_store32(count))
                )
            );
            e.call(VALUE_CALCULATE, &args![value, 0u32]);
        }
    }
    tile
}

// Typed from 00729ae0
/// `ListBox<TESRecipe *>::AddItem` (unnamed in the engine map; `RET 0x10`: data, text,
/// compare function, template name): `list_box_add_item`. Returns the tile.
pub fn fn_00729ae0(
    e: &mut Engine,
    this: Ptr<ListBox>,
    data: u32,
    text: u32,
    compare: u32,
    template: u32,
) -> u32 {
    list_box_add_item(e, this, RECIPE_LIST_BOX, [data, text, compare, template])
}

// Typed from 00729fe0
/// `ListBox<TESRecipe_P>::Filter` (engine map; `RET 4`): runs `filter` (`cdecl`, the
/// item's data, a `bool`) over every item. An item for which it returns true is marked
/// filtered out (its byte at +8 is 1, its index trait `0xfac` becomes -1, the count of
/// filtered items grows); the others are numbered again from 0 and positioned
/// (`InitTilePosition`). A filtered-out highlighted item is dropped and its old index
/// remembered; the item that takes that index is highlighted, else the list's tile at that
/// index (vtable +0x14 with 0), else `fn_0072ba50`'s tile. The container's
/// `"_num_filtered"` (a function-local static id) gets the count (`00715c60`), then
/// `SetTotalListHeight` and `UpdateHighlightBoxPos`. A null `filter` filters nothing out.
pub fn list_box_tes_recipe_filter(e: &mut Engine, this: Ptr<ListBox>, filter: u32) {
    let mut filtered_count = 0i32;
    let mut remembered = -1i32;
    static_trait(e, RECIPE_FILTER_TRAIT);
    e.set(this, ListBox::usNextIndex, 0);
    e.set(this, ListBox::fTotalListHeight, 0.0);
    let mut node = first_node(this);
    while node != 0 && node_item(e, node) != 0 {
        let filtered = filter != 0 && {
            let item = node_item(e, node);
            let data = e.mem.u32(item + 4);
            e.call(filter, &args![data]).bool()
        };
        let item = node_item(e, node);
        e.mem.set_u8(item + 8, u8::from(filtered));
        let item = node_item(e, node);
        if e.mem.u8(item + 8) == 0 {
            if remembered >= 0 && i32::from(e.get(this, ListBox::usNextIndex)) == remembered {
                let item = node_item(e, node);
                let tile = e.mem.u32(item);
                e.set(this, ListBox::pHighlightedItem, Ptr::new(tile));
            }
            let index = e.get(this, ListBox::usNextIndex);
            e.set(this, ListBox::usNextIndex, index.wrapping_add(1));
            let item = node_item(e, node);
            let tile = e.mem.u32(item);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(tile),
                    crate::word_as(0xfacu32),
                    crate::word_as(u32::from(index))
                )
            );
            let item = node_item(e, node);
            let tile = e.mem.u32(item);
            typed_call!(
                crate::interface::FAMILY,
                0x0072_69d0,
                crate::interface::menu_selection::list_box_init_tile_position(
                    e,
                    crate::word_as(this),
                    crate::word_as(tile)
                )
            );
        } else {
            let item = node_item(e, node);
            let tile = e.mem.u32(item);
            if tile == e.get(this, ListBox::pHighlightedItem).addr() {
                let item = node_item(e, node);
                let tile = e.mem.u32(item);
                remembered = tile_index(e, tile);
                e.set(this, ListBox::pHighlightedItem, Ptr::NULL);
            }
            let item = node_item(e, node);
            let tile = e.mem.u32(item);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(tile),
                    crate::word_as(0xfacu32),
                    crate::word_as(0xffff_ffffu32)
                )
            );
            filtered_count += 1;
        }
        node = node_next(e, node);
    }
    let num_filtered = e.mem.u32(RECIPE_FILTER_TRAIT.cache);
    let container = e.get(this, ListBox::pContainerRect);
    typed_call!(
        crate::interface::FAMILY,
        0x0071_5c60,
        crate::interface::interface_manager::fn_00715c60(
            e,
            crate::word_as(container),
            crate::word_as(num_filtered),
            crate::word_as(filtered_count)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0072_c000,
        crate::interface::menu_lists::recipe_set_total_list_height(e, crate::word_as(this))
    );
    if e.get(this, ListBox::pHighlightedItem).is_null() && remembered >= 0 {
        let tile = e.vcall(this.addr(), 0x14, &args![remembered, 0u32]).u32();
        e.set(this, ListBox::pHighlightedItem, Ptr::new(tile));
    }
    if e.get(this, ListBox::pHighlightedItem).is_null() && remembered >= 0 {
        let tile = typed_call!(
            crate::interface::FAMILY,
            0x0072_ba50,
            crate::interface::operations::recipemenu_query_slot(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        e.set(this, ListBox::pHighlightedItem, Ptr::new(tile));
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0072_bce0,
        crate::interface::menu_lists::recipe_update_highlight_box_pos(e, crate::word_as(this))
    );
}

// Typed from 0072a660
/// `ListBox<TESRecipe_P>::RestoreListState` (engine map; `RET 4`): with a container and a
/// scroll bar, gives the scroll bar `"_current_value"` (the saved scroll bar value, flag 0)
/// and pokes `"_SetInCode"` with `1.0`; takes the tile at index `FISTP(0040ebd0(
/// fSavedHighlightIndex, NumUnfiltered - 1.0))` (vtable +0x14 with 0), makes it the
/// interface's focus target (`00715860` with trait `0xfc3` and `focus`) and highlights it
/// (vtable +0). Unless `004b71d0` says so, also scrolls the container's menu to it (the
/// menu's vtable +0x14 with the tile's index trait `0xfaa` and the tile, when there is a
/// tile) and highlights nothing.
pub fn list_box_tes_recipe_restore_list_state(e: &mut Engine, this: Ptr<ListBox>, focus: u8) {
    if e.get(this, ListBox::pContainerRect).is_null() || e.get(this, ListBox::pScrollBar).is_null()
    {
        return;
    }
    let saved_value = e.mem.u32(this.addr() + 0x28);
    let current_value = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1860,
        crate::dispatch::text_traits::lookup(e, crate::word_as(CURRENT_VALUE_TEXT))
    )
    .into_ret()
    .u32();
    let scroll_bar = e.get(this, ListBox::pScrollBar);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(scroll_bar),
            crate::word_as(current_value),
            crate::word_as(x87_quiet_bits(saved_value)),
            crate::word_as(0u32)
        )
    );
    let set_in_code = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1860,
        crate::dispatch::text_traits::lookup(e, crate::word_as(SET_IN_CODE_TEXT))
    )
    .into_ret()
    .u32();
    let scroll_bar = e.get(this, ListBox::pScrollBar);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1290,
        crate::dispatch::tile::poke(
            e,
            crate::word_as(scroll_bar),
            crate::word_as(set_in_code),
            crate::word_as(1.0f32.to_bits())
        )
    );
    let count = typed_call!(
        crate::interface::FAMILY,
        0x0072_bab0,
        crate::interface::menu_lists::recipe_count_unfiltered(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let one: f64 = e.global(ONE_DOUBLE);
    let last = x87_store32(x87_sub(f64::from(count), one));
    let saved_index = e.mem.u32(this.addr() + 0x24);
    let index = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(
            e,
            crate::word_as(x87_quiet_bits(saved_index)),
            crate::word_as(x87_quiet_bits(last))
        )
    )
    .into_ret()
    .f64();
    let index = x87_fistp64_chop(X87Ext::from(index)) as u32;
    let tile = e.vcall(this.addr(), 0x14, &args![index, 0u32]).u32();
    let owner = typed_call!(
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
            crate::word_as(owner),
            crate::word_as(tile),
            crate::word_as(0xfc3u32),
            crate::word_as(u32::from(focus))
        )
    );
    e.vcall(this.addr(), 0, &args![tile]);
    if typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .bool()
    {
        return;
    }
    if tile != 0 {
        let container = e.get(this, ListBox::pContainerRect);
        let menu_tile = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3d40,
            crate::dispatch::tile_graph::get_menu_tile(e, crate::word_as(container))
        )
        .addr();
        let menu = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3c90,
            crate::dispatch::tile_graph::get_menu(e, crate::word_as(menu_tile))
        )
        .addr();
        let value = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfaau32))
        )
        .into_ret()
        .f64();
        let item_index = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, value)
        )
        .into_ret()
        .u32();
        e.vcall(menu, 0x14, &args![item_index, tile]);
    }
    e.vcall(this.addr(), 0, &args![0u32]);
}

// Typed from 0072a900
/// `ListBox<TESRecipeComponent_P>::AddItem` (engine map; `RET 0x10`): `list_box_add_item`.
pub fn list_box_tes_recipe_component_add_item(
    e: &mut Engine,
    this: Ptr<ListBox>,
    data: u32,
    text: u32,
    compare: u32,
    template: u32,
) -> u32 {
    list_box_add_item(e, this, COMPONENT_LIST_BOX, [data, text, compare, template])
}
// ---------------------------------------------------------------------------
// `RecipeMenu`.

/// `RecipeMenu::pMe` (Xbox PDB static): the open menu (`Create` stores the menu it reads,
/// the destructor clears it).
const RECIPE_MENU: u32 = 0x011d_8e90;
/// The recipe `DoEnter` selects (the recipe list's current item, `007a1910`), and the trait
/// ids the constructor looks up with `"_Title"`, `"_Value"` and `"_IsRecipeSelected"`.
const SELECTED_RECIPE_011D8E94: u32 = 0x011d_8e94;
/// Bytes: `DoIdle` refills the list when `011d8ea4` is 1 (`fn_00728a30` sets and clears
/// it); `011d8ea5` is set while the ingredient list has the focus; `011d8ea6` is the
/// direction of `DoIdle`'s fade.
const REFRESH_011D8EA4: u32 = 0x011d_8ea4;
const INGREDIENTS_FOCUSED_011D8EA5: u32 = 0x011d_8ea5;
const FADE_DOWN_011D8EA6: u32 = 0x011d_8ea6;
/// The number of the selected recipe that can be made (`fn_00727920` computes it; the
/// constructor clears it; `DoClick`'s quantity menu offers it).
const CAN_MAKE_011D8EA8: u32 = 0x011d_8ea8;
/// Two tiles `DoIdle` fades (`fn_00728da0` stores them), a third tile it stores, the faded
/// value (`float`) and the last time read (`00825c00`).
const FADE_TILE_011D8EAC: u32 = 0x011d_8eac;
const FADE_TILE_011D8EB0: u32 = 0x011d_8eb0;
const TILE_011D8EB4: u32 = 0x011d_8eb4;
const FADE_VALUE_011D8EB8: u32 = 0x011d_8eb8;
const LAST_TIME_011D8EBC: u32 = 0x011d_8ebc;
/// `DoIdle` fades only while this byte is set.
const FADING_0119FBF0: u32 = 0x0119_fbf0;
/// The category filter's index into the category array (-1: all categories).
const FILTER_INDEX_0119FBF4: u32 = 0x0119_fbf4;
/// The `BSSimpleArray<TESRecipeCategory *,1024>` the categories are kept in
/// (`fn_00726f10` returns it).
const CATEGORY_ARRAY: u32 = 0x011d_8f08;

/// `RecipeMenu` fields (Xbox PDB names; the PC code uses these offsets): `pTiles` (+0x28,
/// fourteen `Tile*`), `pCrafterRef`, `pCategory`, `eFilterSound`, `lbRecipeList`,
/// `plbCurrListbox`, `lbIngredientList`, `lbConditionalList`, `bTutorial`.
const TILES: u32 = 0x28;
const CRAFTER_REF: u32 = 0x60;
const CATEGORY: u32 = 0x64;
const FILTER_SOUND: u32 = 0x68;
const RECIPE_LIST: u32 = 0x6c;
const CURRENT_LIST: u32 = 0x9c;
const INGREDIENT_LIST: u32 = 0xa0;
const TUTORIAL: u32 = 0x100;
/// `0046fb20` (`thiscall` on the word at `011c3f2c`), `008454f0` (`thiscall`, `RET 4`: on
/// the category array, with 1).
const OWNER_011C3F2C: u32 = 0x011c_3f2c;
/// `Tile::GetMenuByClass` (`cdecl`), the tile reader of the interface manager (`00586150`),
/// `Tile::ReadFile` (`RET 4`), `Menu::SetMenuTile` (`RET 8`), `Tile::GetMaximumDepth` (no
/// arguments, `ST0`), `Menu::PrepForVisibility` (`RET 4`), `Menu::StartFadeOut`.
const TILE_GET_MENU_BY_CLASS: u32 = 0x00a0_9030;
const TILE_READER_00586150: u32 = 0x0058_6150;
const TILE_READ_FILE: u32 = 0x00a0_1b00;
const MENU_SET_MENU_TILE: u32 = 0x00a1_dc70;
const TILE_GET_MAXIMUM_DEPTH: u32 = 0x00a0_1530;
const MENU_PREP_FOR_VISIBILITY: u32 = 0x00a1_dc20;
/// The print function the menu reports problems with (`cdecl`, variable).
const PRINT_MESSAGE: u32 = 0x005b_5e40;
/// `DialogMenu::ServiceStart` (`cdecl`, none) and `DialogMenu::ServiceEnd` (`cdecl`, one
/// word).
const SERVICE_START: u32 = 0x0076_3ff0;
/// `ListBox<unsigned int>::Initialize` (`RET 8`: container, template).
const LIST_BOX_INITIALIZE: u32 = 0x0075_a0d0;
/// `00403df0` (`thiscall` on a game setting): the setting's string.
const SETTING_STRING: u32 = 0x0040_3df0;
/// `InterfaceManager::PlayMenuSound` (`cdecl`, one word), `Interface::PlayMenuSound`
/// (`00706f30`, `cdecl`, one word), `Interface::IsTopMenuID` (`cdecl`, one word).
const INTERFACE_MANAGER_PLAY_MENU_SOUND: u32 = 0x0071_7280;
const INTERFACE_PLAY_MENU_SOUND: u32 = 0x0070_6f30;
/// The tutorial manager at +0x4d4 of the interface manager: `00718840` (`RET 4`, a `bool`:
/// the tutorial was shown) and `007185e0` (`RET 4`).
const TUTORIAL_MANAGER_OFFSET: u32 = 0x4d4;
const TUTORIAL_SHOWN_00718840: u32 = 0x0071_8840;
const TUTORIAL_MARK_007185E0: u32 = 0x0071_85e0;
/// `TESForm::GetFormByEditorID` (`cdecl`, one word), `__RTDynamicCast` (`cdecl`, five
/// words), `TutorialMenu::Create` (`cdecl`, two words, `AL`).
const GET_FORM_BY_EDITOR_ID: u32 = 0x0048_3a00;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TUTORIAL_MENU_CREATE: u32 = 0x007e_8890;
/// The RTTI descriptors the casts use: the source (`01183028`) and the targets.
const RTTI_SOURCE: u32 = 0x0118_3028;
const RTTI_01186130: u32 = 0x0118_6130;
const RTTI_01183108: u32 = 0x0118_3108;
const RTTI_01183158: u32 = 0x0118_3158;
const RTTI_01183200: u32 = 0x0118_3200;
const RTTI_01183A34: u32 = 0x0118_3a34;
/// `QuantityMenu::Create` (`cdecl`: count, callback, maximum).
const QUANTITY_MENU_CREATE: u32 = 0x007a_ba00;
/// The player (`011dea3c`), `MiddleHighProcess::GetSavedAcquireObject`-named `008d8520`
/// (the reference's process), `PlayerCharacter::UpdatePlayer3d` (`00950030`).
const PLAYER: u32 = 0x011d_ea3c;
const ARRAY_AT: u32 = 0x006a_7ad0;
const ARRAY_FIND_00719B20: u32 = 0x0071_9b20;
const ARRAY_APPEND_007CB2E0: u32 = 0x007c_b2e0;
/// The compare function `00719b20` is given (`009a3830`).
const COMPARE_009A3830: u32 = 0x009a_3830;
/// A string object's text (`00408da0`, `thiscall`), the word at +0 (`00559450`).
const STRING_TEXT: u32 = 0x0040_8da0;
/// The string functions (`cdecl`): `00406d00` (format: buffer, size, format, words),
/// `00406d30` (copy: buffer, size, source), `00469880` (compare two strings),
/// `0044a670` (length), `00406f60` (format into a `BSString`).
const FORMAT: u32 = 0x0040_6d00;
const COPY: u32 = 0x0040_6d30;
const COMPARE_STRINGS: u32 = 0x0046_9880;
const STRING_LENGTH: u32 = 0x0044_a670;
const FORMAT_STRING_OBJECT: u32 = 0x0040_6f60;
/// The `BSString` constructor and destructor (`004037b0`, `004037d0`).
const STRING_OBJECT_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_OBJECT_DESTRUCT: u32 = 0x0040_37d0;
/// The recipe's methods (`thiscall`): the head of the recipe list of the object
/// (`004077e0` on the word at `011c3f2c`), the node's end test (`008256d0`, a `bool`),
/// `006a1b60` (a form the code compares with `pCategory`), `006286d0` (a form the code
/// keeps in the category array and names through its +0x18), `006a9540` (the conditions
/// given to `TESCondition::IsTrue`, `00680c30`, `RET 8`), `005d43c0` and `005a8080` (the
/// lists the code treats as outputs and inputs), `0059bb30` (an actor value, -1 for none),
/// `0045cd60` (the level that actor value needs),
/// `VATS::GetCount`-named `005ae380` (a list's count).
const RECIPE_LIST_HEAD_004077E0: u32 = 0x0040_77e0;
const RECIPE_CATEGORY_006A1B60: u32 = 0x006a_1b60;
const RECIPE_CATEGORY_KEY_006286D0: u32 = 0x0062_86d0;
const RECIPE_CONDITIONS_006A9540: u32 = 0x006a_9540;
const CONDITION_IS_TRUE: u32 = 0x0068_0c30;
const RECIPE_OUTPUTS_005D43C0: u32 = 0x005d_43c0;
const RECIPE_INPUTS_005A8080: u32 = 0x005a_8080;
const RECIPE_SKILL_0059BB30: u32 = 0x0059_bb30;
const LIST_COUNT_005AE380: u32 = 0x005a_e380;
/// `ActorValueOwner::GetClampedActorValue` (`RET 4`, on +0xa4 of an actor),
/// `ActorValue::GetActorValueName` (`cdecl`).
const GET_CLAMPED_ACTOR_VALUE: u32 = 0x0066_ef20;
const GET_ACTOR_VALUE_NAME: u32 = 0x0066_e950;
/// `TESObjectREFR::GetInventoryItem` (`RET 8`).
const GET_INVENTORY_ITEM: u32 = 0x0057_6260;
/// `007b5370` (`thiscall`, in `repairmenu.cpp`): the item's tile slot.
const ITEM_TILE_007B5370: u32 = 0x007b_5370;
/// `ListBox<StartMenu::Option_P>::GetTileFor` (`007a22d0`, `RET 4`), the list box's current
/// item (`007a1910`), `ListBox<BGSNote_P>::SaveListState` (`007312e0`; template code).
const LIST_BOX_GET_TILE_FOR: u32 = 0x007a_22d0;
const LIST_BOX_CURRENT_ITEM: u32 = 0x007a_1910;
const LIST_BOX_SAVE_LIST_STATE: u32 = 0x0073_12e0;
/// `00464f30` (`cdecl`, two words): the error item's data.
const ERROR_ITEM_00464F30: u32 = 0x0046_4f30;
/// `0048cee0` (`thiscall`), `00480f80` (`cdecl`, two words), `0087f4c0` (`thiscall` on the
/// player), `00481280` (`RET 4`): the item text of a selected recipe's output.
const FORM_0048CEE0: u32 = 0x0048_cee0;
const FORM_00480F80: u32 = 0x0048_0f80;
const PLAYER_0087F4C0: u32 = 0x0087_f4c0;
const FORM_00481280: u32 = 0x0048_1280;

/// `"Recipe menu called with NULL vendor!  Oh, noes!"`, the menu file, the creation
/// failure message, `"CM_list_template"`, `"HelpCrafting"`, the missing category text,
/// `"ERROR WITH CAST"`, `"%s (%d/%d)"`, `"%s (%d)"`, `"%s"`.
const NULL_VENDOR_TEXT: u32 = 0x0107_0568;
const MENU_FILE_TEXT: u32 = 0x0107_054c;
const CREATION_FAILED_TEXT: u32 = 0x0107_04f8;
const LIST_TEMPLATE_TEXT: u32 = 0x0107_04d4;
const HELP_CRAFTING_TEXT: u32 = 0x0101_8d5c;
const MISSING_CATEGORY_TEXT: u32 = 0x0107_05b4;
const ERROR_WITH_CAST_TEXT: u32 = 0x0107_0598;
const HAVE_OF_NEED_FORMAT: u32 = 0x0107_05a8;
const NAME_COUNT_FORMAT: u32 = 0x0106_eb00;
const ONE_STRING_FORMAT: u32 = 0x0101_9f08;
/// `"_Title"`, `"_Value"`, `"_IsRecipeSelected"`.
const TITLE_TEXT: u32 = 0x0106_ed20;
const VALUE_TEXT: u32 = 0x0106_ed18;
/// The `double`s `6006.0` and `102.0` (the stacking types the depth is set for), `20.0`.
const STACKING_TYPE_ONE: u32 = 0x0107_04f0;
const STACKING_TYPE_TWO: u32 = 0x0107_04e8;
const TWENTY_DOUBLE: u32 = 0x0102_fc70;

/// The game settings whose strings the menu shows (`00403df0` on each).
const SETTING_011D2088: u32 = 0x011d_2088;
const SETTING_011D2B08: u32 = 0x011d_2b08;
const SETTING_011D3090: u32 = 0x011d_3090;
const SETTING_011D50F8: u32 = 0x011d_50f8;
const SETTING_011D26F4: u32 = 0x011d_26f4;
const SETTING_011D33FC: u32 = 0x011d_33fc;

/// The open menu.
fn me(e: &Engine) -> u32 {
    e.global::<u32>(RECIPE_MENU)
}

/// `pTiles[index]` of the open menu, read the way the code reads it.
fn me_tile(e: &Engine, offset: u32) -> u32 {
    e.mem.u32(me(e).wrapping_add(offset))
}

/// The open menu's crafter when it is one the code accepts (vtable +0x100 true), else 0.
fn accepted_crafter(e: &mut Engine) -> u32 {
    if e.mem.u32(me(e).wrapping_add(CRAFTER_REF)) != 0 {
        let crafter = e.mem.u32(me(e).wrapping_add(CRAFTER_REF));
        if e.vcall(crafter, 0x100, &args![]).bool() {
            return e.mem.u32(me(e).wrapping_add(CRAFTER_REF));
        }
    }
    0
}

/// The setting's string set as trait `0xfc4` of `tile` (flag 1).
fn set_setting_text(e: &mut Engine, tile: u32, setting: u32) {
    let text = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile),
            crate::word_as(0xfc4u32),
            crate::word_as(text),
            crate::word_as(1u32)
        )
    );
}

/// `__RTDynamicCast(object, 0, 01183028, target, 0)`.
fn dynamic_cast(e: &mut Engine, object: u32, target: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            crate::word_as(0u32),
            crate::word_as(RTTI_SOURCE),
            crate::word_as(target),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32()
}

// Typed from 00726ff0
/// `RecipeMenu::Create` (Xbox PDB, `cdecl`: crafter, category). Without a crafter, prints
/// `"Recipe menu called with NULL vendor!..."` (with 0x12) and answers 0. Otherwise deletes
/// an open menu of the class, reads the menu file and takes its menu as `pMe` (clearing the
/// three tiles `011d8eac`, `011d8eb0`, `011d8eb4`). For a menu of this class: attaches the
/// tile, reports missing tiles (and goes on), sets the depth for the two stacking types,
/// starts the service (`DialogMenu::ServiceStart`), sets up the recipe and ingredient lists
/// (`"CM_list_template"` in the tiles at +0x34 and +0x40), gives six tiles their setting
/// strings, lowers the tiles at +0x44 and +0x48 by 20 (trait `0xfa1`), stores the crafter
/// and the category, plays sound `0x24`, shows the `"HelpCrafting"` tutorial once (the
/// result kept in `bTutorial`), prepares the menu for showing and fills the recipe list
/// (`fn_00727680`). Returns the root tile. A menu of another class is deleted (when it has
/// a tile) and the result is 0.
pub fn recipe_menu_create(e: &mut Engine, crafter: u32, category: u32) -> u32 {
    let interface = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    if crafter == 0 {
        e.call(PRINT_MESSAGE, &args![0x12u32, NULL_VENDOR_TEXT]);
        return 0;
    }
    let class = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_73e0,
        crate::interface::fields::recipemenu_return_constant_2(e)
    );
    let old = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(class))
    )
    .into_ret()
    .u32();
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    let reader = typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(interface))
    )
    .addr();
    let root = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1b00,
        crate::dispatch::tile_graph::read_file(
            e,
            crate::word_as(reader),
            crate::word_as(MENU_FILE_TEXT)
        )
    )
    .addr();
    let menu = if root != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3c90,
            crate::dispatch::tile_graph::get_menu(e, crate::word_as(root))
        )
        .addr()
    } else {
        0
    };
    e.set_global(RECIPE_MENU, menu);
    e.set_global(FADE_TILE_011D8EAC, 0u32);
    e.set_global(FADE_TILE_011D8EB0, 0u32);
    e.set_global(TILE_011D8EB4, 0u32);
    if me(e) != 0 {
        let class = e.vcall(me(e), 0x34, &args![]).u32();
        if class
            == engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0072_73e0,
                crate::interface::fields::recipemenu_return_constant_2(e)
            )
        {
            return finish_create(e, root, crafter, category);
        }
    }
    if me(e) != 0
        && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, me(e))) != 0
        && me(e) != 0
    {
        let menu = me(e);
        e.vcall(menu, 0, &args![1u32]);
    }
    0
}

/// The part of [`recipe_menu_create`] after the menu of the class was read.
fn finish_create(e: &mut Engine, root: u32, crafter: u32, category: u32) -> u32 {
    let menu = me(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc70,
        crate::dispatch::menu_archive::set_tile(
            e,
            crate::word_as(menu),
            crate::word_as(root),
            crate::word_as(0u32)
        )
    );
    if !typed_call!(
        crate::interface::FAMILY,
        0x0072_73f0,
        crate::interface::recipemenu::fn_007273f0(e, crate::word_as(Ptr::<()>::new(me(e))))
    )
    .into_ret()
    .bool()
    {
        e.call(PRINT_MESSAGE, &args![CREATION_FAILED_TEXT]);
    }
    // `FCOMP double; TEST AH,0x44`: equal (and ordered) to either stacking type.
    let kind = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(root), crate::word_as(0xfa7u32))
    )
    .into_ret()
    .f64();
    let matches = kind == e.global::<f64>(STACKING_TYPE_ONE) || {
        let again = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(root), crate::word_as(0xfa7u32))
        )
        .into_ret()
        .f64();
        again == e.global::<f64>(STACKING_TYPE_TWO)
    };
    if matches {
        let depth = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1530,
            crate::dispatch::tile_graph::get_maximum_depth(e)
        )
        .into_ret()
        .f64();
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(root),
                crate::word_as(0xfadu32),
                crate::word_as(x87_store32(depth)),
                crate::word_as(1u32)
            )
        );
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0076_3ff0,
        crate::interface::operations::dialog_menu_service_start(e)
    );
    for (list, container) in [(RECIPE_LIST, 0x34u32), (INGREDIENT_LIST, 0x40)] {
        let container = me_tile(e, container);
        let list = me(e).wrapping_add(list);
        typed_call!(
            crate::interface::FAMILY,
            0x0075_a0d0,
            crate::interface::methods::list_box_unsigned_int_initialize(
                e,
                crate::word_as(list),
                crate::word_as(container),
                crate::word_as(LIST_TEMPLATE_TEXT)
            )
        );
    }
    for (setting, offset) in [
        (SETTING_011D2088, 0x2cu32),
        (SETTING_011D2B08, 0x5c),
        (SETTING_011D3090, 0x54),
        (SETTING_011D50F8, 0x58),
        (SETTING_011D26F4, 0x44),
        (SETTING_011D33FC, 0x48),
    ] {
        let text = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(setting))
        )
        .into_ret()
        .u32();
        let tile = me_tile(e, offset);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile),
                crate::word_as(0xfc4u32),
                crate::word_as(text),
                crate::word_as(1u32)
            )
        );
    }
    for offset in [0x44u32, 0x48] {
        let tile = me_tile(e, offset);
        let value = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfa1u32))
        )
        .into_ret()
        .f64();
        let lowered = x87_store32(x87_sub(value, e.global::<f64>(TWENTY_DOUBLE)));
        let tile = me_tile(e, offset);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(tile),
                crate::word_as(0xfa1u32),
                crate::word_as(x87_quiet_bits(lowered)),
                crate::word_as(1u32)
            )
        );
    }
    let menu = me(e);
    e.mem.set_u32(menu + CRAFTER_REF, crafter);
    let menu = me(e);
    e.mem.set_u32(menu + CATEGORY, category);
    typed_call!(
        crate::interface::FAMILY,
        0x0071_7280,
        crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
            e,
            crate::word_as(0x24u32)
        )
    );
    let manager = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32()
        + TUTORIAL_MANAGER_OFFSET;
    if !typed_call!(
        crate::interface::FAMILY,
        0x0071_8840,
        crate::interface::menu_navigation::interfacemanager_get_tutorial_message_count(
            e,
            crate::word_as(manager),
            crate::word_as(0x26u32)
        )
    )
    .into_ret()
    .bool()
    {
        let form = e
            .call(GET_FORM_BY_EDITOR_ID, &args![HELP_CRAFTING_TEXT])
            .u32();
        let tutorial = dynamic_cast(e, form, RTTI_01186130);
        if tutorial != 0 {
            let shown = typed_call!(
                crate::interface::FAMILY,
                0x007e_8890,
                crate::interface::tutorialmenu::tutorial_menu_create(
                    e,
                    crate::word_as(tutorial),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u8();
            let menu = me(e);
            e.mem.set_u8(menu + TUTORIAL, shown);
            let manager = typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            )
            .into_ret()
            .u32()
                + TUTORIAL_MANAGER_OFFSET;
            typed_call!(
                crate::interface::FAMILY,
                0x0071_85e0,
                crate::interface::menu_navigation::interfacemanager_clear_tutorial_message_count(
                    e,
                    crate::word_as(manager),
                    crate::word_as(0x26u32)
                )
            );
        }
    }
    let menu = me(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc20,
        crate::dispatch::menu_archive::prepare_visibility(
            e,
            crate::word_as(menu),
            crate::word_as(0u32)
        )
    );
    let menu = me(e);
    typed_call!(
        crate::interface::FAMILY,
        0x0072_7680,
        crate::interface::recipemenu::fn_00727680(
            e,
            crate::word_as(Ptr::<()>::new(menu)),
            crate::word_as(0),
            crate::word_as(category)
        )
    );
    root
}

// Typed from 007274b0
/// `RecipeMenu::DoClick` (Xbox PDB; `RET 8`: id, tile). Without a tile, an id below 14
/// reads `pTiles[id]` (the code keeps it but does not use it). The switch (byte map
/// `0072766c`, table `0072765c`): ids 0 to 2, unless the ingredient list has the focus,
/// play the filter sound and move the category filter (id 0 back, 1 and 2 on; below -1 it
/// wraps to the last category, at or past the count (unsigned) to -1), show the
/// category's name (or the setting `011d2088`'s string for -1) in the tile at +0x2c,
/// highlight the recipe list's first tile, refresh it (vtable +0x10), save its state,
/// filter it with `fn_00728d60` and restore its state with the focus. Id 7 opens the
/// quantity menu (`CAN_MAKE_011D8EA8` items, callback `fn_007284f0`, maximum
/// `0x7fffffff`); id 8 clears the ingredient focus and closes the menu.
pub fn recipe_menu_do_click(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    let _tile = if tile == 0 && (0..0xe).contains(&id) {
        e.mem.u32(this.addr().wrapping_add(TILES + 4 * id as u32))
    } else {
        tile
    };
    // Seam (JIP LN NVSE's EnableImprovedRecipeMenu: the switch's bound at `0x7274E1` raised to
    // 15, the byte map's ids 9 to 15 and the jump table's entry for id 7 rewritten, so ids 7 and
    // 15 go to JIP's RecipeMenuAcceptHook): words: the menu, the id; an answer means JIP's code
    // ran in place of the switch. Asked only while JIP is installed.
    if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0
        && e.site(0x0072_74e1, &[this.addr(), id as u32]).is_some()
    {
        return;
    }
    match id {
        0..=2 => {
            if e.global::<u8>(INGREDIENTS_FOCUSED_011D8EA5) != 0 {
                return;
            }
            let sound = e.mem.u32(this.addr() + FILTER_SOUND);
            e.call(INTERFACE_PLAY_MENU_SOUND, &args![sound]);
            let step = if id != 0 { 1u32 } else { 0xffff_ffff };
            let index = e.global::<u32>(FILTER_INDEX_0119FBF4).wrapping_add(step);
            e.set_global(FILTER_INDEX_0119FBF4, index);
            if (e.global::<u32>(FILTER_INDEX_0119FBF4) as i32) < -1 {
                let array = engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0072_6f10,
                    crate::interface::fields::recipemenu_return_constant_1(e)
                );
                let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array));
                e.set_global(FILTER_INDEX_0119FBF4, count.wrapping_sub(1));
            } else {
                let array = engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0072_6f10,
                    crate::interface::fields::recipemenu_return_constant_1(e)
                );
                let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array));
                if e.global::<u32>(FILTER_INDEX_0119FBF4) >= count {
                    e.set_global(FILTER_INDEX_0119FBF4, 0xffff_ffffu32);
                }
            }
            if e.global::<u32>(FILTER_INDEX_0119FBF4) == 0xffff_ffff {
                let text = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3df0,
                    crate::game_update::readers::setting_string(
                        e,
                        crate::word_as(SETTING_011D2088)
                    )
                )
                .into_ret()
                .u32();
                let tile = e.mem.u32(this.addr() + 0x2c);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1350,
                    crate::dispatch::tile::set_string(
                        e,
                        crate::word_as(tile),
                        crate::word_as(0xfc4u32),
                        crate::word_as(text),
                        crate::word_as(1u32)
                    )
                );
            } else {
                let index = e.global::<u32>(FILTER_INDEX_0119FBF4);
                let array = engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0072_6f10,
                    crate::interface::fields::recipemenu_return_constant_1(e)
                );
                let entry = typed_call!(
                    crate::pathing::FAMILY,
                    0x006a_7ad0,
                    crate::pathing::search::element(
                        e,
                        crate::word_as(array),
                        crate::word_as(index)
                    )
                )
                .into_ret()
                .u32();
                let category = e.mem.u32(entry);
                let text = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_8da0,
                    crate::cell_refs::methods::mapmarkerdata_get_offset(
                        e,
                        crate::word_as(category + 0x18)
                    )
                )
                .into_ret()
                .u32();
                let tile = e.mem.u32(this.addr() + 0x2c);
                set_category_title(e, tile, text);
            }
            let list = this.addr() + RECIPE_LIST;
            let first = e.vcall(list, 0x14, &args![0u32, 0u32]).u32();
            e.vcall(list, 0, &args![first]);
            e.vcall(list, 0x10, &args![]);
            typed_call!(
                crate::interface::FAMILY,
                0x0073_12e0,
                crate::interface::map_menu::list_box_bgs_note_save_list_state(
                    e,
                    crate::word_as(list)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0072_9fe0,
                crate::interface::recipemenu::list_box_tes_recipe_filter(
                    e,
                    crate::word_as(Ptr::<()>::new(list)),
                    crate::word_as(FILTER_00728D60)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0072_a660,
                crate::interface::recipemenu::list_box_tes_recipe_restore_list_state(
                    e,
                    crate::word_as(Ptr::<()>::new(list)),
                    crate::word_as(1)
                )
            );
        }
        7 => {
            let count = e.global::<u32>(CAN_MAKE_011D8EA8);
            typed_call!(
                crate::interface::FAMILY,
                0x007a_ba00,
                crate::interface::quantity_menu::quantity_menu_create(
                    e,
                    crate::word_as(count),
                    crate::word_as(MAKE_CALLBACK_007284F0),
                    crate::word_as(0x7fff_ffffu32)
                )
            );
        }
        8 => {
            e.set_global(INGREDIENTS_FOCUSED_011D8EA5, 0u8);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0072_7430,
                crate::interface::operations::recipe_menu_close(e)
            );
        }
        _ => {}
    }
}

/// `fn_00728d60`'s and `fn_007284f0`'s addresses, as the code passes them.
const FILTER_00728D60: u32 = 0x0072_8d60;
const MAKE_CALLBACK_007284F0: u32 = 0x0072_84f0;
/// `fn_00728c10`'s, `fn_007278c0`'s and `fn_00728cd0`'s addresses, as the code passes them.
const COMPARE_00728C10: u32 = 0x0072_8c10;
const COMPARE_007278C0: u32 = 0x0072_78c0;
const COMPARE_00728CD0: u32 = 0x0072_8cd0;

// Typed from 00727680
/// Unnamed (`thiscall`, `RET 8`: an unused word, a category; the recipe menu): fills the
/// recipe list. For each recipe of the data handler's list (`004077e0` on the word at
/// `011c3f2c`, until the node's end test) of `category` (all when 0) whose conditions are
/// true for the crafter: when its category word (`006286d0`) is set and not yet in the
/// category array (`00719b20` with `009a3830`), appends it (`007cb2e0`); adds the recipe
/// to the list with its name, or `"%s (%d)"` with the output count when that is above 1,
/// formatted into a 0x100-byte stack buffer; and gives the item's tile alpha `0xfa9` 0xff
/// when `fn_00727920` says some can be made, else 0x7f. Then filters the list with
/// `fn_00728c10` (vtable +0x20) and sorts the category array with `fn_007278c0`.
pub fn fn_00727680(e: &mut Engine, this: Ptr, _unused_1: u32, category: u32) {
    let owner = e.global::<u32>(OWNER_011C3F2C);
    let _previous_category = 0;
    let mut node = typed_call!(
        crate::magic::FAMILY,
        0x0040_77e0,
        crate::magic::effect_setting::counter_effects_of(e, crate::word_as(owner))
    )
    .addr();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let recipe = node_item(e, node);
        node = node_next(e, node);
        let recipe_category = typed_call!(
            crate::pathing::FAMILY,
            0x006a_1b60,
            crate::pathing::navmesh::info_mesh(e, crate::word_as(recipe))
        )
        .into_ret()
        .u32();
        if category != 0 && category != recipe_category {
            continue;
        }
        let conditions = typed_call!(
            crate::pathing::FAMILY,
            0x006a_9540,
            crate::pathing::search::at_34(e, crate::word_as(recipe))
        )
        .into_ret()
        .u32();
        let crafter = me_tile(e, CRAFTER_REF);
        if !typed_call!(
            crate::scripts::FAMILY,
            0x0068_0c30,
            crate::scripts::condition::condition_is_true(
                e,
                crate::word_as(conditions),
                crate::word_as(crafter),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .bool()
        {
            continue;
        }
        let word = typed_call!(
            crate::ai::FAMILY,
            0x0062_86d0,
            crate::ai::methods::low_process_get_number_of_items_activated(
                e,
                crate::word_as(recipe)
            )
        )
        .into_ret()
        .u32();
        if word != 0 {
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), word);
                let array = engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0072_6f10,
                    crate::interface::fields::recipemenu_return_constant_1(e)
                );
                let index = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0071_9b20,
                    crate::dispatch::refs::array_find(
                        e,
                        crate::word_as(array),
                        crate::word_as(slot),
                        crate::word_as(0u32),
                        crate::word_as(COMPARE_009A3830)
                    )
                )
                .into_ret()
                .u32();
                let array = engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0072_6f10,
                    crate::interface::fields::recipemenu_return_constant_1(e)
                );
                let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array));
                if index >= count {
                    let array = engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0072_6f10,
                        crate::interface::fields::recipemenu_return_constant_1(e)
                    );
                    typed_call!(
                        crate::ai::FAMILY,
                        0x007c_b2e0,
                        crate::ai::components::hitdata_update_array_reserve_slot(
                            e,
                            crate::word_as(array),
                            crate::word_as(slot)
                        )
                    );
                }
            });
        }
        e.with_stack(0x100, |e, buffer| {
            let outputs = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(recipe)
                )
            )
            .into_ret()
            .u32();
            let output_count = |e: &mut Engine| {
                let outputs = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(recipe)
                    )
                )
                .into_ret()
                .u32();
                let first = node_item(e, outputs);
                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, first))
            };
            if node_item(e, outputs) != 0 && output_count(e) > 1 {
                let count = output_count(e);
                let name = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_8da0,
                    crate::cell_refs::methods::mapmarkerdata_get_offset(
                        e,
                        crate::word_as(recipe + 0x18)
                    )
                )
                .into_ret()
                .u32();
                e.call(
                    FORMAT,
                    &args![buffer, 0x100u32, NAME_COUNT_FORMAT, name, count],
                );
            } else {
                let name = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_8da0,
                    crate::cell_refs::methods::mapmarkerdata_get_offset(
                        e,
                        crate::word_as(recipe + 0x18)
                    )
                )
                .into_ret()
                .u32();
                e.call(FORMAT, &args![buffer, 0x100u32, ONE_STRING_FORMAT, name]);
            }
            let list = Ptr::<()>::new(this.addr() + RECIPE_LIST);
            let tile = typed_call!(
                crate::interface::FAMILY,
                0x0072_9ae0,
                crate::interface::recipemenu::fn_00729ae0(
                    e,
                    crate::word_as(list),
                    crate::word_as(recipe),
                    crate::word_as(buffer.addr()),
                    crate::word_as(0),
                    crate::word_as(0)
                )
            )
            .into_ret()
            .u32();
            let alpha = if typed_call!(
                crate::interface::FAMILY,
                0x0072_7920,
                crate::interface::recipemenu::fn_00727920(e, crate::word_as(recipe))
            )
            .into_ret()
            .u32()
                == 0
            {
                0x7fu32
            } else {
                0xff
            };
            set_item_alpha(e, tile, alpha);
        });
    }
    let list = this.addr() + RECIPE_LIST;
    e.vcall(list, 0x20, &args![COMPARE_00728C10]);
    typed_call!(
        crate::interface::FAMILY,
        0x0072_9970,
        crate::interface::lifecycle::recipemenu_invoke_qsort(
            e,
            crate::word_as(Ptr::<()>::new(CATEGORY_ARRAY)),
            crate::word_as(COMPARE_007278C0)
        )
    );
}

/// The call at `0x7275D0` (`DoClick`'s category title, `Tile::SetString` with `string` 0xFC4 and
/// reactions).
fn set_category_title(e: &mut Engine, tile: u32, text: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile),
            crate::word_as(0xfc4u32),
            crate::word_as(text),
            crate::word_as(1u32)
        )
    );
}

// Typed from 00727920
/// Unnamed (`cdecl`, a recipe): how many times the open menu's crafter can make it, also
/// kept in `CAN_MAKE_011D8EA8` (set to 100 first). 0 without a category or a category
/// word; 100 without an accepted crafter (vtable +0x100); 0 when the crafter's clamped
/// skill (`0059bb30`, when not -1) is below the required level or the recipe is not of the
/// menu's category; otherwise, for each input with a form of the cast's type, the
/// crafter's count of it (`GetInventoryItem`, the entry deleted) divided by the needed
/// count (unsigned), the smallest kept (signed); 0 when any count is short.
pub fn fn_00727920(e: &mut Engine, recipe: u32) -> u32 {
    let crafter = accepted_crafter(e);
    // Seam (JIP LN NVSE's UnlockRecipeMenuQuantity and EnableImprovedRecipeMenu:
    // `SafeWrite32(0x727975, ..)`, the 100 stored first): no words; an answer is the number
    // stored instead. Asked only while JIP is installed.
    let most = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(0x0072_7975, &[]).unwrap_or(100)
    } else {
        100
    };
    e.set_global(CAN_MAKE_011D8EA8, most);
    if typed_call!(
        crate::pathing::FAMILY,
        0x006a_1b60,
        crate::pathing::navmesh::info_mesh(e, crate::word_as(recipe))
    )
    .into_ret()
    .u32()
        == 0
        || typed_call!(
            crate::ai::FAMILY,
            0x0062_86d0,
            crate::ai::methods::low_process_get_number_of_items_activated(
                e,
                crate::word_as(recipe)
            )
        )
        .into_ret()
        .u32()
            == 0
    {
        return 0;
    }
    if crafter == 0 {
        return e.global::<u32>(CAN_MAKE_011D8EA8);
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0059_bb30,
        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(recipe))
    )
    .into_ret()
    .i32()
        > -1
    {
        let skill = typed_call!(
            crate::forms::FAMILY,
            0x0059_bb30,
            crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                e,
                crate::word_as(recipe)
            )
        )
        .into_ret()
        .u32();
        let value = typed_call!(
            crate::forms::FAMILY,
            0x0066_ef20,
            crate::forms::actorvalue::actor_value_owner_get_clamped_actor_value(
                e,
                crate::word_as(crafter + 0xa4),
                crate::word_as(skill)
            )
        )
        .into_ret()
        .i32();
        let level = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, recipe))
            .into_ret()
            .i32();
        if value < level {
            return 0;
        }
    }
    let recipe_category = typed_call!(
        crate::pathing::FAMILY,
        0x006a_1b60,
        crate::pathing::navmesh::info_mesh(e, crate::word_as(recipe))
    )
    .into_ret()
    .u32();
    if me_tile(e, CATEGORY) != recipe_category {
        return 0;
    }
    let mut node = typed_call!(
        crate::multibound::FAMILY,
        0x005a_8080,
        crate::multibound::getters::address_3c(e, crate::word_as(recipe))
    )
    .into_ret()
    .u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let input = node_item(e, node);
        let item = node_item(e, node);
        let form = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item));
        let object = dynamic_cast(e, form, RTTI_01183108);
        if object != 0 {
            let entry = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_6260,
                crate::cell_refs::components::tes_object_refr_get_inventory_item(
                    e,
                    crate::word_as(crafter),
                    crate::word_as(object),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            let have = if entry != 0 {
                typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry))
            } else {
                0
            };
            if entry != 0 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_59e0,
                    crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                        e,
                        crate::word_as(entry),
                        crate::word_as(1u32)
                    )
                );
            }
            let need = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, input));
            if have < need {
                return 0;
            }
            let need = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, input));
            let times = have / need;
            if (times as i32) < e.global::<i32>(CAN_MAKE_011D8EA8) {
                e.set_global(CAN_MAKE_011D8EA8, times);
            }
        }
        node = node_next(e, node);
    }
    e.global::<u32>(CAN_MAKE_011D8EA8)
}

/// Sets trait `0xfa9` (the alpha) of the tile `fn_00727680`'s and `DoEnter`'s items keep at
/// `007b5370(tile + 4)`.
fn set_item_alpha(e: &mut Engine, tile: u32, alpha: u32) {
    let slot = typed_call!(
        crate::dispatch::FAMILY,
        0x007b_5370,
        crate::dispatch::unplaced_a_011::list_tail_item_ptr(e, crate::word_as(tile + 4))
    )
    .into_ret()
    .u32();
    let item_tile = e.mem.u32(slot);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(item_tile),
            crate::word_as(0xfa9u32),
            crate::word_as(alpha)
        )
    );
}

// Typed from 00727b10
/// `RecipeMenu::DoEnter` (Xbox PDB; `RET 8`: id, tile; without a tile an id below 14 reads
/// `pTiles[id]`, unused). Id 3 moves the focus to tile 6 (vtable +0x14), saves the recipe
/// list's state, highlights nothing in the ingredient list and restores the recipe list.
/// Id 6 moves the focus to tile 3, highlights nothing in the recipe list, (with
/// `004b71d0`) highlights the ingredient list's first tile, marks the ingredient focus and
/// enters (vtable +0x10, id 0xF) the ingredient list's highlighted tile. Id 0xF shows the
/// selected item: with the ingredient focus, the ingredient list's current item; otherwise
/// it hides two tiles, takes the recipe list's current item as the selected recipe and, for
/// one, shows its category (or the missing category text), the inputs with the counts the
/// crafter has (or `"ERROR WITH CAST"`), the skill line, whether it can be made, and the
/// first output. The item shown goes to `fn_00728da0` with its form.
pub fn recipe_menu_do_enter(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    let _tile = if tile == 0 && (0..0xe).contains(&id) {
        e.mem.u32(this.addr().wrapping_add(TILES + 4 * id as u32))
    } else {
        tile
    };
    let base = this.addr();
    match id {
        3 => {
            e.vcall(base, 0x14, &args![6u32, 0u32]);
            typed_call!(
                crate::interface::FAMILY,
                0x0073_12e0,
                crate::interface::map_menu::list_box_bgs_note_save_list_state(
                    e,
                    crate::word_as(base + RECIPE_LIST)
                )
            );
            e.vcall(base + INGREDIENT_LIST, 0, &args![0u32]);
            typed_call!(
                crate::interface::FAMILY,
                0x0072_a660,
                crate::interface::recipemenu::list_box_tes_recipe_restore_list_state(
                    e,
                    crate::word_as(Ptr::<()>::new(base + RECIPE_LIST)),
                    crate::word_as(0)
                )
            );
        }
        6 => {
            e.vcall(base, 0x14, &args![3u32, 0u32]);
            e.vcall(base + RECIPE_LIST, 0, &args![0u32]);
            typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            );
            if typed_call!(
                crate::game_update::FAMILY,
                0x004b_71d0,
                crate::game_update::readers::platform_swap(e)
            )
            .into_ret()
            .bool()
            {
                let first = e
                    .vcall(base + INGREDIENT_LIST, 0x14, &args![0u32, 0u32])
                    .u32();
                e.vcall(base + INGREDIENT_LIST, 0, &args![first]);
            }
            e.set_global(INGREDIENTS_FOCUSED_011D8EA5, 1u8);
            let highlighted = e.vcall(base + INGREDIENT_LIST, 4, &args![]).u32();
            e.vcall(base, 0x10, &args![0xfu32, highlighted]);
        }
        0xf => show_selected(e, this),
        _ => {}
    }
}

/// `DoEnter`'s id 0xF.
fn show_selected(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut selected = 0u32;
    if e.global::<u8>(INGREDIENTS_FOCUSED_011D8EA5) != 0 {
        if typed_call!(
            crate::interface::FAMILY,
            0x007a_1910,
            crate::interface::map_menu::fn_007a1910(e, crate::word_as(base + INGREDIENT_LIST))
        )
        .into_ret()
        .u32()
            != 0
        {
            selected = typed_call!(
                crate::interface::FAMILY,
                0x007a_1910,
                crate::interface::map_menu::fn_007a1910(e, crate::word_as(base + INGREDIENT_LIST))
            )
            .into_ret()
            .u32();
        }
    } else {
        for offset in [0x50u32, 0x4c] {
            let tile = e.mem.u32(base + offset);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(tile),
                    crate::word_as(0xfa3u32),
                    crate::word_as(0u32)
                )
            );
        }
        let current = e.mem.u32(base + CURRENT_LIST);
        if typed_call!(
            crate::interface::FAMILY,
            0x007a_1910,
            crate::interface::map_menu::fn_007a1910(e, crate::word_as(current))
        )
        .into_ret()
        .u32()
            != 0
        {
            let current = e.mem.u32(base + CURRENT_LIST);
            let item = typed_call!(
                crate::interface::FAMILY,
                0x007a_1910,
                crate::interface::map_menu::fn_007a1910(e, crate::word_as(current))
            )
            .into_ret()
            .u32();
            e.set_global(SELECTED_RECIPE_011D8E94, item);
        }
        let crafter = accepted_crafter(e);
        if e.global::<u32>(SELECTED_RECIPE_011D8E94) != 0 {
            show_recipe(e, this, crafter, &mut selected);
        }
    }
    if selected == 0 {
        let tile = e.mem.u32(base + 0x4c);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(0xfa3u32),
                crate::word_as(0u32)
            )
        );
        return;
    }
    let holder = e.mem.u32(base + 0x50);
    let form = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, selected));
    typed_call!(
        crate::interface::FAMILY,
        0x0072_8da0,
        crate::interface::recipemenu::fn_00728da0(
            e,
            crate::word_as(this),
            crate::word_as(form),
            crate::word_as(holder)
        )
    );
    let tile = e.mem.u32(base + 0x50);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(0xfa3u32),
            crate::word_as(1u32)
        )
    );
    let form = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, selected));
    let first = dynamic_cast(e, form, RTTI_01183200);
    if first != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(e, crate::word_as(first))
        )
        .into_ret()
        .u32()
            != 0
    {
        let name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(first))
        )
        .into_ret()
        .u32();
        let tile = e.mem.u32(base + 0x4c);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile),
                crate::word_as(0xfccu32),
                crate::word_as(name),
                crate::word_as(1u32)
            )
        );
        let tile = e.mem.u32(base + 0x4c);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(0xfa3u32),
                crate::word_as(1u32)
            )
        );
        return;
    }
    let form = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, selected));
    let second = dynamic_cast(e, form, RTTI_01183A34);
    let player = e.global::<u32>(PLAYER);
    if second != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x0048_0f80,
            crate::forms::record_streams::tesbipedmodelform_query_offset_2(
                e,
                crate::word_as(second),
                crate::word_as(player)
            )
        )
        .into_ret()
        .u32()
            != 0
    {
        let player = e.global::<u32>(PLAYER);
        let value = typed_call!(
            crate::ai::FAMILY,
            0x0087_f4c0,
            crate::ai::actor_core_values::base_sex(e, crate::word_as(player))
        )
        .into_ret()
        .u32();
        let text = typed_call!(
            crate::forms::FAMILY,
            0x0048_1280,
            crate::forms::component_members::message_icon_text(
                e,
                crate::word_as(second + 0x70),
                crate::word_as(value)
            )
        )
        .into_ret()
        .u32();
        let tile = e.mem.u32(base + 0x4c);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile),
                crate::word_as(0xfccu32),
                crate::word_as(text),
                crate::word_as(1u32)
            )
        );
        let tile = e.mem.u32(base + 0x4c);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(0xfa3u32),
                crate::word_as(1u32)
            )
        );
    } else {
        let tile = e.mem.u32(base + 0x4c);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(0xfa3u32),
                crate::word_as(0u32)
            )
        );
    }
}

/// `show_selected` for a selected recipe (the menu's tiles through `pMe`).
fn show_recipe(e: &mut Engine, this: Ptr, crafter: u32, selected: &mut u32) {
    let base = this.addr();
    let mut single_output = false;
    let recipe = e.global::<u32>(SELECTED_RECIPE_011D8E94);
    let mut text = MISSING_CATEGORY_TEXT;
    if typed_call!(
        crate::pathing::FAMILY,
        0x006a_1b60,
        crate::pathing::navmesh::info_mesh(e, crate::word_as(recipe))
    )
    .into_ret()
    .u32()
        != 0
    {
        let category = typed_call!(
            crate::pathing::FAMILY,
            0x006a_1b60,
            crate::pathing::navmesh::info_mesh(e, crate::word_as(recipe))
        )
        .into_ret()
        .u32();
        text = typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(category + 0x18))
        )
        .into_ret()
        .u32();
    }
    let tile = me_tile(e, 0x38);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile),
            crate::word_as(0xfc4u32),
            crate::word_as(text),
            crate::word_as(1u32)
        )
    );
    let recipe = e.global::<u32>(SELECTED_RECIPE_011D8E94);
    let category = typed_call!(
        crate::pathing::FAMILY,
        0x006a_1b60,
        crate::pathing::navmesh::info_mesh(e, crate::word_as(recipe))
    )
    .into_ret()
    .u32();
    let alpha = if me_tile(e, CATEGORY) == category {
        0xffu32
    } else {
        0x7f
    };
    let tile = me_tile(e, 0x38);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(0xfa9u32),
            crate::word_as(alpha)
        )
    );
    let recipe = e.global::<u32>(SELECTED_RECIPE_011D8E94);
    let mut node = typed_call!(
        crate::multibound::FAMILY,
        0x005a_8080,
        crate::multibound::getters::address_3c(e, crate::word_as(recipe))
    )
    .into_ret()
    .u32();
    e.vcall(base + INGREDIENT_LIST, 0x1c, &args![]);
    let recipe = e.global::<u32>(SELECTED_RECIPE_011D8E94);
    let outputs = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(recipe))
    )
    .into_ret()
    .u32();
    *selected = node_item(e, outputs);
    let recipe = e.global::<u32>(SELECTED_RECIPE_011D8E94);
    let outputs = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(recipe))
    )
    .into_ret()
    .u32();
    let shows_output = typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(outputs))
    )
    .into_ret()
    .u32()
        > 1
        && {
            let recipe = e.global::<u32>(SELECTED_RECIPE_011D8E94);
            let inputs = typed_call!(
                crate::multibound::FAMILY,
                0x005a_8080,
                crate::multibound::getters::address_3c(e, crate::word_as(recipe))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::ai::FAMILY,
                0x005a_e380,
                crate::ai::vats::vats_get_count(e, crate::word_as(inputs))
            )
            .into_ret()
            .u32()
                == 1
        };
    if shows_output {
        let recipe = e.global::<u32>(SELECTED_RECIPE_011D8E94);
        node = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(recipe)
            )
        )
        .into_ret()
        .u32();
        let recipe = e.global::<u32>(SELECTED_RECIPE_011D8E94);
        let word = typed_call!(
            crate::ai::FAMILY,
            0x0062_86d0,
            crate::ai::methods::low_process_get_number_of_items_activated(
                e,
                crate::word_as(recipe)
            )
        )
        .into_ret()
        .u32();
        let name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(word + 0x18))
        )
        .into_ret()
        .u32();
        let tile = me_tile(e, 0x54);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile),
                crate::word_as(0xfc4u32),
                crate::word_as(name),
                crate::word_as(1u32)
            )
        );
        single_output = true;
    } else {
        set_setting_text(e, me_tile(e, 0x54), SETTING_011D3090);
    }
    e.with_stack(0x100, |e, buffer| {
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let item = node_item(e, node);
            let form = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item));
            let object = dynamic_cast(e, form, RTTI_01183158);
            if object != 0 && crafter != 0 {
                let item = node_item(e, node);
                let form = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item));
                let bound = dynamic_cast(e, form, RTTI_01183108);
                if bound != 0 {
                    let entry = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_6260,
                        crate::cell_refs::components::tes_object_refr_get_inventory_item(
                            e,
                            crate::word_as(crafter),
                            crate::word_as(bound),
                            crate::word_as(0u32)
                        )
                    )
                    .into_ret()
                    .u32();
                    let have = if entry == 0 {
                        0
                    } else {
                        typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry))
                    };
                    if entry != 0 {
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0044_59e0,
                            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                                e,
                                crate::word_as(entry),
                                crate::word_as(1u32)
                            )
                        );
                    }
                    if single_output {
                        let item = node_item(e, node);
                        let count =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
                        let name = typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0040_8da0,
                            crate::cell_refs::methods::mapmarkerdata_get_offset(
                                e,
                                crate::word_as(object)
                            )
                        )
                        .into_ret()
                        .u32();
                        e.call(
                            FORMAT,
                            &args![buffer, 0x100u32, NAME_COUNT_FORMAT, name, count],
                        );
                    } else {
                        let item = node_item(e, node);
                        let count =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
                        let name = typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0040_8da0,
                            crate::cell_refs::methods::mapmarkerdata_get_offset(
                                e,
                                crate::word_as(object)
                            )
                        )
                        .into_ret()
                        .u32();
                        e.call(
                            FORMAT,
                            &args![buffer, 0x100u32, HAVE_OF_NEED_FORMAT, name, have, count],
                        );
                    }
                    let item = node_item(e, node);
                    let tile = typed_call!(
                        crate::interface::FAMILY,
                        0x0072_a900,
                        crate::interface::recipemenu::list_box_tes_recipe_component_add_item(
                            e,
                            crate::word_as(Ptr::<()>::new(base + INGREDIENT_LIST)),
                            crate::word_as(item),
                            crate::word_as(buffer.addr()),
                            crate::word_as(0),
                            crate::word_as(0)
                        )
                    )
                    .into_ret()
                    .u32();
                    let item = node_item(e, node);
                    let count = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
                    if have < count && !single_output {
                        set_item_alpha(e, tile, 0x7f);
                    } else {
                        set_item_alpha(e, tile, 0xff);
                    }
                }
            } else {
                let error_text = e
                    .call(ERROR_ITEM_00464F30, &args![ERROR_WITH_CAST_TEXT, 0u32])
                    .u32();
                let item = node_item(e, node);
                typed_call!(
                    crate::interface::FAMILY,
                    0x0072_a900,
                    crate::interface::recipemenu::list_box_tes_recipe_component_add_item(
                        e,
                        crate::word_as(Ptr::<()>::new(base + INGREDIENT_LIST)),
                        crate::word_as(item),
                        crate::word_as(error_text),
                        crate::word_as(0),
                        crate::word_as(0)
                    )
                )
                .into_ret()
                .u32();
            }
            node = node_next(e, node);
        }
    });
    e.vcall(base + INGREDIENT_LIST, 0x20, &args![COMPARE_00728CD0]);
    if crafter != 0 {
        e.with_stack(0x100, |e, buffer| {
            e.mem.set_u8(buffer.addr(), 0);
            let recipe = e.global::<u32>(SELECTED_RECIPE_011D8E94);
            if typed_call!(
                crate::forms::FAMILY,
                0x0059_bb30,
                crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                    e,
                    crate::word_as(recipe)
                )
            )
            .into_ret()
            .i32()
                > -1
            {
                let recipe = e.global::<u32>(SELECTED_RECIPE_011D8E94);
                let level = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, recipe));
                let recipe = e.global::<u32>(SELECTED_RECIPE_011D8E94);
                let skill = typed_call!(
                    crate::forms::FAMILY,
                    0x0059_bb30,
                    crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                        e,
                        crate::word_as(recipe)
                    )
                )
                .into_ret()
                .u32();
                let value = typed_call!(
                    crate::forms::FAMILY,
                    0x0066_ef20,
                    crate::forms::actorvalue::actor_value_owner_get_clamped_actor_value(
                        e,
                        crate::word_as(crafter + 0xa4),
                        crate::word_as(skill)
                    )
                )
                .into_ret()
                .u32();
                let recipe = e.global::<u32>(SELECTED_RECIPE_011D8E94);
                let skill = typed_call!(
                    crate::forms::FAMILY,
                    0x0059_bb30,
                    crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                        e,
                        crate::word_as(recipe)
                    )
                )
                .into_ret()
                .u32();
                let name = typed_call!(
                    crate::forms::FAMILY,
                    0x0066_e950,
                    crate::forms::actorvalue::actor_value_get_actor_value_name(
                        e,
                        crate::word_as(skill)
                    )
                )
                .into_ret()
                .u32();
                e.call(
                    FORMAT,
                    &args![buffer, 0x100u32, HAVE_OF_NEED_FORMAT, name, value, level],
                );
            }
            let tile = me_tile(e, 0x3c);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1350,
                crate::dispatch::tile::set_string(
                    e,
                    crate::word_as(tile),
                    crate::word_as(0xfc4u32),
                    crate::word_as(buffer),
                    crate::word_as(1u32)
                )
            );
        });
        let recipe = e.global::<u32>(SELECTED_RECIPE_011D8E94);
        let short = typed_call!(
            crate::forms::FAMILY,
            0x0059_bb30,
            crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                e,
                crate::word_as(recipe)
            )
        )
        .into_ret()
        .i32()
            > -1
            && {
                let recipe = e.global::<u32>(SELECTED_RECIPE_011D8E94);
                let skill = typed_call!(
                    crate::forms::FAMILY,
                    0x0059_bb30,
                    crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                        e,
                        crate::word_as(recipe)
                    )
                )
                .into_ret()
                .u32();
                let value = typed_call!(
                    crate::forms::FAMILY,
                    0x0066_ef20,
                    crate::forms::actorvalue::actor_value_owner_get_clamped_actor_value(
                        e,
                        crate::word_as(crafter + 0xa4),
                        crate::word_as(skill)
                    )
                )
                .into_ret()
                .i32();
                let recipe = e.global::<u32>(SELECTED_RECIPE_011D8E94);
                let level = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, recipe))
                    .into_ret()
                    .i32();
                value < level
            };
        let alpha = if short { 0x7fu32 } else { 0xff };
        let tile = me_tile(e, 0x3c);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(0xfa9u32),
                crate::word_as(alpha)
            )
        );
    }
    let recipe = e.global::<u32>(SELECTED_RECIPE_011D8E94);
    let can_make = u32::from(
        typed_call!(
            crate::interface::FAMILY,
            0x0072_7920,
            crate::interface::recipemenu::fn_00727920(e, crate::word_as(recipe))
        )
        .into_ret()
        .u32()
            != 0,
    );
    let tile = me_tile(e, 0x44);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(0xfafu32),
            crate::word_as(can_make)
        )
    );
}

/// `MiscStatManager::ModVal` (`cdecl`, two words), `005f5950` (`cdecl`, seven words), the
/// form type (`00401170`), `Actor::GetCurrentWeapon` (`008a1710`),
/// `TESObjectWEAP::GetCurrentAmmo` (`00525980`, `RET 4`),
/// `Actor::GetItemCountinContainer` (`00575610`, `RET 4`), `Actor::UnEquipObject`
/// (`0088d7d0`, `RET 0x18`), `006ecd40` (`RET 4`), `004c0bf0` (`thiscall`, a `bool`),
/// `TESContainer::TESContainer` (`00481610`), its destructor (`00481680`), `004818e0`
/// (`RET 0xc`), `00482090` (`RET 4`, a `float`), `004821a0` (`RET 8`), `00574fa0`
/// (`RET 0xc`), `TESFullName::GetFullName` (`00482720`, `cdecl`), `Actor::GetPickUpSoundName`
/// (`008adcf0`, `RET 0xc`), `007052f0` (`cdecl`, six words: the message).
const MISC_STAT_MOD_VAL: u32 = 0x004d_5e10;
const RECIPE_EVENT_005F5950: u32 = 0x005f_5950;
const FORM_TYPE: u32 = 0x0040_1170;
const GET_CURRENT_WEAPON: u32 = 0x008a_1710;
const GET_CURRENT_AMMO: u32 = 0x0052_5980;
const GET_ITEM_COUNT_IN_CONTAINER: u32 = 0x0057_5610;
const UNEQUIP_OBJECT: u32 = 0x0088_d7d0;
const FORM_004C0BF0: u32 = 0x004c_0bf0;
const CONTAINER_CONSTRUCT: u32 = 0x0048_1610;
const CONTAINER_DESTRUCT: u32 = 0x0048_1680;
const CONTAINER_ADD_004818E0: u32 = 0x0048_18e0;
const CONTAINER_SCALE_00482090: u32 = 0x0048_2090;
const CONTAINER_GIVE_004821A0: u32 = 0x0048_21a0;
const ADD_ITEM_00574FA0: u32 = 0x0057_4fa0;
const GET_FULL_NAME: u32 = 0x0048_2720;
const GET_PICK_UP_SOUND_NAME: u32 = 0x008a_dcf0;
const SHOW_MESSAGE_007052F0: u32 = 0x0070_52f0;
/// The `float`s `01030ff0` (given to `00482090`) and `010162c0` (the message's
/// time), the settings `011d4e7c` and `011d3114`, the formats `"%i %s%s %s"` and
/// `"%s %s"`, the gift box icon path.
const CONTAINER_SCALE_01030FF0: u32 = 0x0103_0ff0;
const MESSAGE_TIME_010162C0: u32 = 0x0101_62c0;
const SETTING_011D4E7C: u32 = 0x011d_4e7c;
const SETTING_011D3114: u32 = 0x011d_3114;
const MANY_ADDED_FORMAT: u32 = 0x0101_c178;
const TWO_STRINGS_FORMAT: u32 = 0x0101_2058;
const GIFT_ICON_TEXT: u32 = 0x0101_c140;

/// The fix row's bit (JIP LN NVSE's game patches, step 3.9 GB-3).
fn jip_fixes(e: &Engine) -> bool {
    e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
}

/// `CALL 0x4C0BF0` on the crafted weapon (`0x72880D`): JIP LN NVSE's `IsDisposableWeaponHook`
/// (G100) answers there with the fix row on (the weapon's type above 9); otherwise, or with no
/// answer, the exe's call. One load while off.
fn jip_disposable_weapon(e: &mut Engine, weapon: u32) -> bool {
    if jip_fixes(e) {
        if let Some(answer) = e.site(0x0072_880d, &[weapon]) {
            return answer != 0;
        }
    }
    typed_call!(
        crate::forms::FAMILY,
        0x004c_0bf0,
        crate::forms::operations::inventorychanges_test_in_order(e, crate::word_as(weapon))
    )
    .into_ret()
    .bool()
}

/// After crafting ammunition (`0x728718`): the crafter's equipped ammunition entry (its process's
/// slot 0x14c) gets its count cleared (`006ecd40` with 0).
fn clear_crafter_ammo_count(e: &mut Engine, crafter: u32) {
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, crafter));
    let target = e.vcall(process, 0x14c, &args![]).u32();
    typed_call!(
        crate::ai::FAMILY,
        0x006e_cd40,
        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
            e,
            crate::word_as(target),
            crate::word_as(0u32)
        )
    );
}

// Typed from 007284f0
/// Unnamed (`cdecl`, a count; the quantity menu's callback for the recipe menu): makes the
/// selected recipe `count` times. Does nothing for 0. Takes away the inputs: the first
/// input's form goes to `005f5950(0xc, 1, form, 0, 0, 0, 0)` (a form of type 0x6c skips the
/// stat below); for each input, the last form that is one (vtable +0xe4) is removed from
/// the crafter (vtable +0x17c, its count times `count`), unequipping a single equipped
/// weapon first and, when the crafter's weapon's ammo was the form, restarting its
/// process's attack (`006ecd40`). Then `MiscStatManager::ModVal(0x20, count)` and, for
/// each output, the form is given to the crafter (through a `TESContainer` for weapons not
/// of `004c0bf0` and for armour, types 0x18 and 0x1a; else `00574fa0`) and a message with
/// the gift box icon is shown. Closes the menu.
pub fn fn_007284f0(e: &mut Engine, count: i32) {
    let current = me_tile(e, CURRENT_LIST);
    typed_call!(
        crate::interface::FAMILY,
        0x007a_22d0,
        crate::interface::lanes::list_box_get_tile_for(
            e,
            crate::word_as(current),
            crate::word_as(SELECTED_RECIPE_011D8E94)
        )
    );
    let recipe = e.global::<u32>(SELECTED_RECIPE_011D8E94);
    let mut node = typed_call!(
        crate::multibound::FAMILY,
        0x005a_8080,
        crate::multibound::getters::address_3c(e, crate::word_as(recipe))
    )
    .into_ret()
    .u32();
    let mut chosen = 0u32;
    if count == 0 {
        return;
    }
    let mut seen_first = false;
    let mut skip_stat = false;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = node_item(e, node);
        let form = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item));
        if !seen_first {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_5950,
                crate::forms::challenge::count_event(
                    e,
                    crate::word_as(0xcu32),
                    crate::word_as(1u32),
                    crate::word_as(form),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            if typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
            )
            .into_ret()
            .u32()
                == 0x6c
            {
                skip_stat = true;
            }
        }
        seen_first = true;
        let item = node_item(e, node);
        let needed = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item))
            .into_ret()
            .i32();
        if form != 0 && e.vcall(form, 0xe4, &args![]).bool() {
            chosen = form;
        }
        if chosen != 0 {
            let crafter = accepted_crafter(e);
            let mut was_ammo = false;
            if crafter != 0
                && typed_call!(
                    crate::ai::FAMILY,
                    0x008a_1710,
                    crate::ai::actor_update::current_weapon(e, crate::word_as(crafter))
                )
                .into_ret()
                .u32()
                    != 0
            {
                let player = e.global::<u32>(PLAYER);
                let weapon = typed_call!(
                    crate::ai::FAMILY,
                    0x008a_1710,
                    crate::ai::actor_update::current_weapon(e, crate::word_as(crafter))
                )
                .into_ret()
                .u32();
                let ammo = e.call(GET_CURRENT_AMMO, &args![weapon, player]).u32();
                let item = node_item(e, node);
                let form = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item));
                was_ammo = ammo == form;
            }
            if typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(chosen))
            )
            .into_ret()
            .u32()
                == 0x28
                && typed_call!(
                    crate::ai::FAMILY,
                    0x0057_5610,
                    crate::ai::actor_core::item_count_in_container(
                        e,
                        crate::word_as(crafter),
                        crate::word_as(chosen)
                    )
                )
                .into_ret()
                .u32()
                    == 1
                && chosen
                    == typed_call!(
                        crate::ai::FAMILY,
                        0x008a_1710,
                        crate::ai::actor_update::current_weapon(e, crate::word_as(crafter))
                    )
                    .into_ret()
                    .u32()
            {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0088_d7d0,
                    crate::ai::actor_p2_equip::un_equip_object(
                        e,
                        crate::word_as(crafter),
                        crate::word_as(chosen),
                        crate::word_as(1u32),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(1u32)
                    )
                );
            }
            let owner = me_tile(e, CRAFTER_REF);
            e.vcall(
                owner,
                0x17c,
                &args![
                    chosen,
                    0u32,
                    needed.wrapping_mul(count),
                    0u32,
                    0u32,
                    0u32,
                    0u32,
                    0u32,
                    1u32,
                    0u32
                ],
            );
            if was_ammo {
                clear_crafter_ammo_count(e, crafter);
            }
        }
        node = node_next(e, node);
    }
    if !skip_stat {
        typed_call!(
            crate::forms::FAMILY,
            0x004d_5e10,
            crate::forms::record_values::misc_stat_manager_mod_val(
                e,
                crate::word_as(0x20u32),
                crate::word_as(count)
            )
        );
    }
    let recipe = e.global::<u32>(SELECTED_RECIPE_011D8E94);
    let mut node = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(recipe))
    )
    .into_ret()
    .u32();
    let mut chosen = 0u32;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = node_item(e, node);
        let form = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item));
        let item = node_item(e, node);
        let made = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item))
            .into_ret()
            .i32();
        if form != 0 && e.vcall(form, 0xe4, &args![]).bool() {
            chosen = form;
        }
        if chosen != 0 {
            let total = made.wrapping_mul(count);
            let kind = typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(chosen))
            )
            .into_ret()
            .u32();
            let through_container = if kind == 0x28 {
                !jip_disposable_weapon(e, chosen)
            } else {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_1170,
                    crate::dispatch::form_words::byte_at_4(e, crate::word_as(chosen))
                )
                .into_ret()
                .u32()
                    == 0x18
                    || typed_call!(
                        crate::dispatch::FAMILY,
                        0x0040_1170,
                        crate::dispatch::form_words::byte_at_4(e, crate::word_as(chosen))
                    )
                    .into_ret()
                    .u32()
                        == 0x1a
            };
            if through_container {
                e.with_stack(0xc, |e, container| {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0048_1610,
                        crate::forms::lifecycle::tes_container_tes_container(
                            e,
                            crate::word_as(container)
                        )
                    );
                    if chosen != 0 {
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0048_18e0,
                            crate::forms::actor_inventory::merge_container_item(
                                e,
                                crate::word_as(container),
                                crate::word_as(chosen),
                                crate::word_as(total),
                                crate::word_as(0u32)
                            )
                        );
                    }
                    let value = x87_quiet_bits(e.global::<u32>(CONTAINER_SCALE_01030FF0));
                    e.call(CONTAINER_SCALE_00482090, &args![container, value]);
                    let crafter = me_tile(e, CRAFTER_REF);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0048_21a0,
                        crate::forms::actor_inventory::give_items(
                            e,
                            crate::word_as(container),
                            crate::word_as(crafter),
                            crate::word_as(0u32)
                        )
                    );
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0048_1680,
                        crate::forms::operations::tescontainer_destruct(
                            e,
                            crate::word_as(container)
                        )
                    );
                });
            } else {
                let crafter = me_tile(e, CRAFTER_REF);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0057_4fa0,
                    crate::forms::unplaced_a_005::inventory::ref_add_item(
                        e,
                        crate::word_as(crafter),
                        crate::word_as(chosen),
                        crate::word_as(0u32),
                        crate::word_as(total)
                    )
                );
            }
            // Seam (JIP LN NVSE's ToggleCraftingMessages: five bytes at `0x728933` made a jump
            // past the message, to `0x7289FC`, while crafting messages are off): no words; an
            // answer of 1 skips the message. Asked only while JIP is installed.
            let quiet = e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0
                && e.site(0x0072_8933, &[]).is_some_and(|answer| answer != 0);
            if !quiet {
                crafted_message(e, chosen, total);
            }
        }
        // The seam at the next output (`0x7289FF`, every pass, also with nothing chosen):
        // JIP LN NVSE's ItemCrafted hook runs the crafting events with the chosen form and
        // the count made times `count`. While the hook has no user: one load.
        if e.hook_users(engine_core::extend::Hook::ItemCrafted) != 0 {
            e.site(0x0072_89ff, &[chosen, made.wrapping_mul(count) as u32]);
        }
        node = node_next(e, node);
    }
    // Seam (JIP LN NVSE's EnableImprovedRecipeMenu: `WriteRelJump(0x728A0C, RecipeMenuCloseHook)`,
    // in place of the menu's close): words: the last form chosen; an answer means JIP's hook ran
    // (the menu stays open). Asked only while JIP is installed.
    if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0
        && e.site(0x0072_8a0c, &[chosen]).is_some()
    {
        return;
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_7430,
        crate::interface::operations::recipe_menu_close(e)
    );
}

/// The message `fn_007284f0` shows for an output given (`0x728933` to `0x7289FC`): "`name`
/// added" (or "`total` `name` added"), with the gift box icon and the item's pick-up sound.
fn crafted_message(e: &mut Engine, chosen: u32, total: i32) {
    e.with_stack(8, |e, text| {
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text))
        );
        if total > 1 {
            let first = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(SETTING_011D4E7C))
            )
            .into_ret()
            .u32();
            let second = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(SETTING_011D3114))
            )
            .into_ret()
            .u32();
            let name = typed_call!(
                crate::forms::FAMILY,
                0x0048_2720,
                crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(chosen))
            )
            .addr();
            e.call(
                FORMAT_STRING_OBJECT,
                &args![text, MANY_ADDED_FORMAT, total, name, second, first],
            );
        } else {
            let first = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(SETTING_011D4E7C))
            )
            .into_ret()
            .u32();
            let name = typed_call!(
                crate::forms::FAMILY,
                0x0048_2720,
                crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(chosen))
            )
            .addr();
            e.call(
                FORMAT_STRING_OBJECT,
                &args![text, TWO_STRINGS_FORMAT, name, first],
            );
        }
        let time = x87_quiet_bits(e.global::<u32>(MESSAGE_TIME_010162C0));
        let player = e.global::<u32>(PLAYER);
        let sound = typed_call!(
            crate::ai::FAMILY,
            0x008a_dcf0,
            crate::ai::actor_life_state::pick_up_sound_name(
                e,
                crate::word_as(player),
                crate::word_as(chosen),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        let message = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
        e.call(
            SHOW_MESSAGE_007052F0,
            &args![message, 0u32, GIFT_ICON_TEXT, sound, time, 0u32],
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(text))
        );
    });
}

/// `005330e0` (`cdecl`: a `float` pointer and two `float`s): keeps the value between them.
const CLAMP_005330E0: u32 = 0x0053_30e0;
/// `00825c00` (`thiscall` on `011f6394`): the current time.
const TIMER_011F6394: u32 = 0x011f_6394;
const TIMER_NOW_00825C00: u32 = 0x0082_5c00;
/// `DoIdle`'s `float`s: the fade's upper (`0106f49c`) and lower (`0106f498`) limits, its
/// rate (`0101622c`), the clamp limit `01023cd8`, and the `double` `0101e568`.
const FADE_UPPER: u32 = 0x0106_f49c;
const FADE_LOWER: u32 = 0x0106_f498;
const FADE_RATE: u32 = 0x0101_622c;
const ALPHA_LIMIT_01023CD8: u32 = 0x0102_3cd8;
const ALPHA_TOTAL_0101E568: u32 = 0x0101_e568;

// Typed from 00728a70
/// `RecipeMenu::DoIdle` (Xbox PDB): a pending refresh request runs (`fn_00728a30(1)`); while
/// `0119fbf0` is set, cross-fades the two tiles `011d8eb0` and `011d8eac` (alpha `0xfa9`:
/// the value clamped to `0..01023cd8`, and `0101e568` minus it, clamped the same way),
/// then moves the value by the elapsed time (`00825c00` minus the last time) times the
/// rate, down or up as `011d8ea6` says, clamps it to the limits and turns the direction
/// down at or above the upper limit and up at or below the lower one.
pub fn recipe_menu_do_idle(e: &mut Engine, _this: Ptr) {
    if e.global::<u8>(REFRESH_011D8EA4) == 1 {
        typed_call!(
            crate::interface::FAMILY,
            0x0072_8a30,
            crate::interface::operations::recipemenu_update_recipe_menu(e, crate::word_as(1u8))
        );
    }
    if e.global::<u8>(FADING_0119FBF0) == 0 {
        return;
    }
    let upper = x87_quiet_bits(e.global::<u32>(FADE_UPPER));
    let lower = x87_quiet_bits(e.global::<u32>(FADE_LOWER));
    let rate = x87_quiet_bits(e.global::<u32>(FADE_RATE));
    let value = x87_quiet_bits(e.global::<u32>(FADE_VALUE_011D8EB8));
    let (first, second) = e.with_stack(8, |e, slots| {
        let limit = x87_quiet_bits(e.global::<u32>(ALPHA_LIMIT_01023CD8));
        e.mem.set_u32(slots.addr(), value);
        typed_call!(
            crate::game_update::FAMILY,
            0x0053_30e0,
            crate::game_update::image_space::clamp(
                e,
                crate::word_as(slots),
                crate::word_as(0.0f32.to_bits()),
                crate::word_as(limit)
            )
        );
        let first = e.mem.u32(slots.addr());
        let total: f64 = e.global(ALPHA_TOTAL_0101E568);
        let other = x87_store32(x87_sub(total, x87_load32(first)));
        e.mem.set_u32(slots.addr() + 4, other);
        let limit = x87_quiet_bits(e.global::<u32>(ALPHA_LIMIT_01023CD8));
        typed_call!(
            crate::game_update::FAMILY,
            0x0053_30e0,
            crate::game_update::image_space::clamp(
                e,
                crate::word_as(slots.addr() + 4),
                crate::word_as(0.0f32.to_bits()),
                crate::word_as(limit)
            )
        );
        (first, e.mem.u32(slots.addr() + 4))
    });
    if e.global::<u32>(FADE_TILE_011D8EB0) != 0 && e.global::<u32>(FADE_TILE_011D8EAC) != 0 {
        let tile = e.global::<u32>(FADE_TILE_011D8EB0);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(tile),
                crate::word_as(0xfa9u32),
                crate::word_as(x87_quiet_bits(second)),
                crate::word_as(1u32)
            )
        );
        let tile = e.global::<u32>(FADE_TILE_011D8EAC);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(tile),
                crate::word_as(0xfa9u32),
                crate::word_as(x87_quiet_bits(first)),
                crate::word_as(1u32)
            )
        );
    }
    let now = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(TIMER_011F6394))
    )
    .into_ret()
    .u32();
    let elapsed = now.wrapping_sub(e.global::<u32>(LAST_TIME_011D8EBC));
    e.set_global(LAST_TIME_011D8EBC, now);
    let step = x87_mul(f64::from(elapsed), x87_m32(rate));
    let current = x87_m32(e.global::<u32>(FADE_VALUE_011D8EB8));
    let moved = if e.global::<u8>(FADE_DOWN_011D8EA6) != 0 {
        x87_sub(current, step)
    } else {
        x87_add(step, current)
    };
    e.set_global(FADE_VALUE_011D8EB8, x87_store32(moved));
    typed_call!(
        crate::game_update::FAMILY,
        0x0053_30e0,
        crate::game_update::image_space::clamp(
            e,
            crate::word_as(FADE_VALUE_011D8EB8),
            crate::word_as(lower),
            crate::word_as(upper)
        )
    );
    // `FLD value; FLD upper; FCOMPP; TEST AH,0x41; JP`: on when the upper limit is at or
    // below the value (ordered).
    let value = x87_load32(e.global::<u32>(FADE_VALUE_011D8EB8));
    if x87_load32(upper) <= value {
        e.set_global(FADE_DOWN_011D8EA6, 1u8);
    }
    // `FLD value; FLD lower; FCOMPP; TEST AH,1; JNZ`: on when the lower limit is not below
    // the value and they are ordered.
    let value = x87_load32(e.global::<u32>(FADE_VALUE_011D8EB8));
    if x87_load32(lower) >= value {
        e.set_global(FADE_DOWN_011D8EA6, 0u8);
    }
}

// Typed from 00728c10
/// Unnamed (`cdecl`: two list items; the recipe list's sort order): recipes that can be
/// made (`fn_00727920` above 0) come first; within each group, by name (+0x18 of the item's
/// data, `00469880`).
pub fn fn_00728c10(e: &mut Engine, first: u32, second: u32) -> i32 {
    let a = e.mem.u32(first + 4);
    let a_name = typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(a + 0x18))
    )
    .into_ret()
    .u32();
    let b = e.mem.u32(second + 4);
    let b_name = typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(b + 0x18))
    )
    .into_ret()
    .u32();
    let a = e.mem.u32(first + 4);
    let a_count = typed_call!(
        crate::interface::FAMILY,
        0x0072_7920,
        crate::interface::recipemenu::fn_00727920(e, crate::word_as(a))
    )
    .into_ret()
    .u32() as i32;
    let b = e.mem.u32(second + 4);
    let b_count = typed_call!(
        crate::interface::FAMILY,
        0x0072_7920,
        crate::interface::recipemenu::fn_00727920(e, crate::word_as(b))
    )
    .into_ret()
    .u32() as i32;
    if (a_count > 0 && b_count > 0) || (a_count <= 0 && b_count <= 0) {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0046_9880,
            crate::dispatch::forward::tesdatahandler_forward_mbscmp(
                e,
                crate::word_as(a_name),
                crate::word_as(b_name)
            )
        )
        .into_ret()
        .i32()
    } else if a_count > 0 {
        -1
    } else if b_count > 0 {
        1
    } else {
        // Not reachable (one of the two counts is above 0 here); the code compares again.
        typed_call!(
            crate::dispatch::FAMILY,
            0x0046_9880,
            crate::dispatch::forward::tesdatahandler_forward_mbscmp(
                e,
                crate::word_as(a_name),
                crate::word_as(b_name)
            )
        )
        .into_ret()
        .i32()
    }
}
/// `TESValueForm::GetFormValue` (`0048e8a0`, `cdecl`, one word), `00647c00` (`cdecl`: a
/// `float` and `1.0`, `ST0`), `004d1360` (`thiscall` on the player, `AL`),
/// `TESWeightForm::GetFormWeight` (`0048ebc0`, `cdecl`, two words, `ST0`), the tile array
/// iterator `00683520` (`RET 4`), `00663b60` (`thiscall`), `00645380` (`cdecl`, thirteen
/// words, `ST0`), `CombatFormulas::CalcWeaponDamageForDisplay` (`006450f0`, `cdecl`, four
/// words, `ST0`), `TESObjectWEAP::GetNumProjectiles` (`00525b20`, `RET 0xc`, `AL`),
/// `00663b40` (`thiscall`), `InventoryChanges::GetInventoryChanges` (`004bf220`, `cdecl`),
/// `InventoryChanges::GetObjectCount` (`004c8f30`, `RET 4`),
/// `TESObjectWEAP::GetAmmoRegenRate` (`00709430`, `RET 4`, `ST0`), `004be060` (`thiscall`,
/// `ST0`), `CombatFormulas::CalcArmorRating` (`00646360`, `cdecl`: a word and a `float`,
/// `ST0`), `00476b20` (`cdecl`, a `float`, `ST0`), `TESEnchantableForm::GetFormEnchanting`
/// (`004be330`, `cdecl`), `0040e210` (`RET 4`, a `bool`),
/// `EffectItemList::BuildMenuString` (`00406620`, `RET 8`).
const GET_FORM_VALUE: u32 = 0x0048_e8a0;
const VALUE_00647C00: u32 = 0x0064_7c00;
const PLAYER_004D1360: u32 = 0x004d_1360;
const GET_FORM_WEIGHT: u32 = 0x0048_ebc0;
const TILE_ARRAY_STEP_00683520: u32 = 0x0068_3520;
const WEAPON_00663B60: u32 = 0x0066_3b60;
const WEAPON_DAMAGE_00645380: u32 = 0x0064_5380;
const CALC_WEAPON_DAMAGE_FOR_DISPLAY: u32 = 0x0064_50f0;
const GET_NUM_PROJECTILES: u32 = 0x0052_5b20;
const AMMO_NAME_00663B40: u32 = 0x0066_3b40;
const GET_INVENTORY_CHANGES: u32 = 0x004b_f220;
const GET_OBJECT_COUNT: u32 = 0x004c_8f30;
const GET_AMMO_REGEN_RATE: u32 = 0x0070_9430;
const ARMOR_004BE060: u32 = 0x004b_e060;
const CALC_ARMOR_RATING: u32 = 0x0064_6360;
const ROUND_00476B20: u32 = 0x0047_6b20;
const GET_FORM_ENCHANTING: u32 = 0x004b_e330;
const FORM_FLAG_0040E210: u32 = 0x0040_e210;
const BUILD_MENU_STRING: u32 = 0x0040_6620;
/// `00503a70` (`thiscall` on an ammo form, `RET 8`: a buffer and its size): the ammo's effects
/// text, called only through JIP LN NVSE's G68.
const AMMO_MENU_STRING: u32 = 0x0050_3a70;
/// `"%d"`, `"%.1f"`, `"%.0f"`, `"%.1fx%d"`, `"%s (%i/%i)"`, `"--"`.
const INT_FORMAT: u32 = 0x0102_0764;
const ONE_DECIMAL_FORMAT: u32 = 0x0102_0768;
const NO_DECIMAL_FORMAT: u32 = 0x0106_ecc8;
const PER_PROJECTILE_FORMAT: u32 = 0x0106_ecf4;
const AMMO_COUNT_FORMAT: u32 = 0x0106_ece8;
const DASHES_TEXT: u32 = 0x0104_7008;
/// The `double`s `0.0`, `1.0` and `2.0`.
const TWO_DOUBLE: u32 = 0x0101_1590;
/// The settings whose strings title the item tiles.
const ITEM_TITLE_SETTINGS: [(usize, u32); 9] = [
    (0, 0x011d_20c4),
    (1, 0x011d_412c),
    (11, 0x011d_2c7c),
    (2, 0x011d_2aa8),
    (3, 0x011d_26a0),
    (4, 0x011d_4da4),
    (6, 0x011d_4edc),
    (7, 0x011d_4024),
    (10, 0x011d_330c),
];
/// The tiles whose visibility (trait `0xfa3`) follows a bit of the flags, in the code's
/// order.
const ITEM_TILE_BITS: [(usize, u32); 11] = [
    (0, 0x1),
    (1, 0x2),
    (11, 0x800),
    (2, 0x4),
    (3, 0x8),
    (4, 0x10),
    (5, 0x20),
    (6, 0x40),
    (7, 0x80),
    (8, 0x100),
    (9, 0x200),
];

/// A `float` (its bits) passed as a `double` (`FLD float; FSTP double`): the two words.
fn double_words(bits: u32) -> [u32; 2] {
    let value = x87_load32(bits).to_bits();
    [value as u32, (value >> 32) as u32]
}

/// `fn_00728da0`'s value and weight text: `"--"` at or below `0.0` (or NaN), `small` (`"%.1f"`)
/// below `1.0`, else `"%.0f"`, into the 16-byte buffer, then shown in `tile` (the value trait).
fn show_amount(
    e: &mut Engine,
    buffer: Ptr,
    (bits, small): (u32, u32),
    tile: u32,
    value_trait: u32,
) {
    let value = x87_load32(bits);
    let zero: f64 = e.global(ZERO_DOUBLE);
    let one: f64 = e.global(ONE_DOUBLE);
    if !above(value, zero) {
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(buffer),
                crate::word_as(0x10u32),
                crate::word_as(DASHES_TEXT)
            )
        );
    } else if matches!(
        value.partial_cmp(&one),
        Some(std::cmp::Ordering::Less) | None
    ) {
        let [low, high] = double_words(bits);
        e.call(FORMAT, &args![buffer, 0x10u32, small, low, high]);
    } else {
        let [low, high] = double_words(bits);
        e.call(
            FORMAT,
            &args![buffer, 0x10u32, NO_DECIMAL_FORMAT, low, high],
        );
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile),
            crate::word_as(value_trait),
            crate::word_as(buffer),
            crate::word_as(1u32)
        )
    );
}

// Typed from 00728da0
/// Unnamed (`thiscall`, `RET 8`: a form and the item tile holder; the recipe menu): fills
/// the item information tiles. Looks up `"_Title"` and `"_Value"`, computes the form's value
/// (`00647c00(GetFormValue, 1.0)`) and weight. With a form and a holder: takes up to twelve
/// tiles from the holder's array (+4; the rest 0). Armour (types 0x18 and 0x1a): the armour
/// rating in tile 0 (flags 0x1d). Weapons (0x28): the damage per second in tile 1 (kept in
/// `011d8eac`), the damage (or per projectile with `"%.1fx%d"`) in tile 11 (kept in
/// `011d8eb0`), `0040ebd0(1.0, 1.0)` as trait `0x1009` of tile 4, `00663b60`'s number in tile
/// 10 when there is one (kept in `011d8eb4`), the ammunition (`"--"`, its name, or
/// `"%s (%i/%i)"` with the player's count) as the title of tile 5 (flags 0xc3e). Anything
/// else: flags 0xc. The effects text (an enchantment's, an ingestible's or a book-like
/// form's list) goes to tile 6 (flag 0x40). The value and weight go to tiles 3 and 2; nine
/// tiles get their titles; eleven (twelve with tile 10, which also gets alpha 255) are shown
/// by the flags; the four tiles from 6 get their y (the holder's height / 2 - 20, doubled
/// with flag 0x10 or 0x20).
pub fn fn_00728da0(e: &mut Engine, _this: Ptr, form: u32, holder: u32) {
    let title_trait = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1860,
        crate::dispatch::text_traits::lookup(e, crate::word_as(TITLE_TEXT))
    )
    .into_ret()
    .u32();
    let value_trait = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1860,
        crate::dispatch::text_traits::lookup(e, crate::word_as(VALUE_TEXT))
    )
    .into_ret()
    .u32();
    let damage_trait = 0x1009u32;
    let offset_a = 0.0f32.to_bits();
    let offset_b = 0.0f32.to_bits();
    let price = typed_call!(
        crate::forms::FAMILY,
        0x0048_e8a0,
        crate::forms::inventory_updates::tes_value_form_get_form_value(e, crate::word_as(form))
    )
    .into_ret()
    .i32();
    // `0x728E10` (JIP LN NVSE's G13, an 8-byte NOP over `FSTP [esp]; CALL 0x647C00` with the fix
    // row on): the `FILD` of the value is stored as it is. One load while off.
    let value = if jip_fixes(e) && e.site(0x0072_8e10, &[]).is_some() {
        x87_store32(f64::from(price))
    } else {
        let value = e
            .call(
                VALUE_00647C00,
                &args![x87_store32(f64::from(price)), 1.0f32.to_bits()],
            )
            .f64();
        x87_store32(value)
    };
    let player = e.global::<u32>(PLAYER);
    let flag = typed_call!(
        crate::game_update::FAMILY,
        0x004d_1360,
        crate::game_update::readers::weight_mode_one(e, crate::word_as(player))
    )
    .into_ret()
    .u8();
    let weight = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ebc0,
        crate::forms::record_values::form_weight(
            e,
            crate::word_as(form),
            crate::word_as(u32::from(flag))
        )
    ))
    .f64();
    let weight = x87_store32(weight);
    if form == 0 || holder == 0 {
        return;
    }
    let mut tiles = [0u32; 12];
    let mut index = 0usize;
    e.with_stack(4, |e, cursor| {
        let first = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, holder + 4));
        e.mem.set_u32(cursor.addr(), first);
        while e.mem.u32(cursor.addr()) != 0 && index < 0xc {
            let slot = typed_call!(
                crate::magic::FAMILY,
                0x0068_3520,
                crate::magic::methods::bstempeffectdebris_get_step(
                    e,
                    crate::word_as(holder + 4),
                    crate::word_as(cursor)
                )
            )
            .into_ret()
            .u32();
            tiles[index] = e.mem.u32(slot);
            index += 1;
        }
    });
    let kind = typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    )
    .into_ret()
    .u32();
    let mut flags = if kind == 0x18 || kind == 0x1a {
        let base = typed_call!(
            crate::forms::FAMILY,
            0x004b_e060,
            crate::forms::operations::inventorychanges_query(e, crate::word_as(form))
        )
        .into_ret()
        .f64();
        let base = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, base)
        )
        .into_ret()
        .u32();
        let rating = e
            .call(CALC_ARMOR_RATING, &args![base, 1.0f32.to_bits()])
            .f64();
        let rounded = typed_call!(
            crate::forms::FAMILY,
            0x0047_6b20,
            crate::forms::impact_records::round_health_up(e, crate::word_as(x87_store32(rating)))
        )
        .into_ret()
        .f64();
        let whole = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, rounded)
        )
        .into_ret()
        .u32();
        e.with_stack(0x80, |e, buffer| {
            e.call(FORMAT, &args![buffer, 0x80u32, INT_FORMAT, whole]);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1350,
                crate::dispatch::tile::set_string(
                    e,
                    crate::word_as(tiles[0]),
                    crate::word_as(value_trait),
                    crate::word_as(buffer),
                    crate::word_as(1u32)
                )
            );
        });
        0x1d
    } else if kind == 0x28 {
        show_weapon(e, form, &tiles, [title_trait, value_trait, damage_trait]);
        0xc3e
    } else {
        0xc
    };
    let mut effects = 0u32;
    let object = dynamic_cast(e, form, RTTI_01183108);
    let enchantment = typed_call!(
        crate::forms::FAMILY,
        0x004b_e330,
        crate::forms::methods::tes_enchantable_form_get_form_enchanting(e, crate::word_as(object))
    )
    .into_ret()
    .u32();
    if enchantment != 0
        && !typed_call!(
            crate::magic::FAMILY,
            0x0040_e210,
            crate::magic::methods::spellitem_get_offset(
                e,
                crate::word_as(enchantment),
                crate::word_as(4u32)
            )
        )
        .into_ret()
        .bool()
    {
        effects = if enchantment != 0 {
            enchantment + 0x24
        } else {
            0
        };
    }
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    )
    .into_ret()
    .u32()
        == 0x1d
    {
        effects = if form != 0 { form + 0x3c } else { 0 };
    } else if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    )
    .into_ret()
    .u32()
        == 0x2f
    {
        effects = if object != 0 { object + 0x3c } else { 0 };
    } else {
        let enchantment = typed_call!(
            crate::forms::FAMILY,
            0x004b_e330,
            crate::forms::methods::tes_enchantable_form_get_form_enchanting(
                e,
                crate::word_as(form)
            )
        )
        .into_ret()
        .u32();
        if enchantment != 0
            && !typed_call!(
                crate::magic::FAMILY,
                0x0040_e210,
                crate::magic::methods::spellitem_get_offset(
                    e,
                    crate::word_as(enchantment),
                    crate::word_as(4u32)
                )
            )
            .into_ret()
            .bool()
        {
            effects = if enchantment != 0 {
                enchantment + 0x24
            } else {
                0
            };
        }
    }
    // `0x7294DC` (JIP LN NVSE's `RecipeMenuAmmoEffectsHook`, G68, with the fix row on): for
    // ammunition the text is built from the ammo (`00503a70`, `thiscall`, the buffer and 0x100),
    // whatever the effect list holds; anything else takes the exe's test. One load while off.
    let ammo = jip_fixes(e) && e.site(0x0072_94dc, &[form]).is_some();
    if ammo || (effects != 0 && node_item(e, effects + 4) != 0) {
        e.with_stack(0x100, |e, buffer| {
            if ammo {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0050_3a70,
                    crate::forms::record_values::tes_ammo_build_menu_string(
                        e,
                        crate::word_as(form),
                        crate::word_as(buffer),
                        crate::word_as(0x100u32)
                    )
                );
            } else {
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_6620,
                    crate::magic::effect_item_list::build_menu_string(
                        e,
                        crate::word_as(effects),
                        crate::word_as(buffer),
                        crate::word_as(0x100u32)
                    )
                );
            }
            if typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(buffer))
            )
            .into_ret()
            .u32()
                != 0
            {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1350,
                    crate::dispatch::tile::set_string(
                        e,
                        crate::word_as(tiles[6]),
                        crate::word_as(value_trait),
                        crate::word_as(buffer),
                        crate::word_as(1u32)
                    )
                );
                flags |= 0x40;
            } else {
                flags &= !0x40;
            }
        });
    } else {
        flags &= !0x40;
    }
    // `0x729616`, the weight's `"%.1f"` operand (JIP LN NVSE's G13 writes `"%.2f"` there, with the
    // fix row on: the seam answers the format). One load while off.
    let weight_format = if jip_fixes(e) {
        e.site(0x0072_9616, &[]).unwrap_or(ONE_DECIMAL_FORMAT)
    } else {
        ONE_DECIMAL_FORMAT
    };
    e.with_stack(0x10, |e, buffer| {
        show_amount(
            e,
            buffer,
            (value, ONE_DECIMAL_FORMAT),
            tiles[3],
            value_trait,
        );
        show_amount(e, buffer, (weight, weight_format), tiles[2], value_trait);
    });
    for (tile, setting) in ITEM_TITLE_SETTINGS {
        let text = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(setting))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tiles[tile]),
                crate::word_as(title_trait),
                crate::word_as(text),
                crate::word_as(1u32)
            )
        );
    }
    for (tile, bit) in ITEM_TILE_BITS {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tiles[tile]),
                crate::word_as(0xfa3u32),
                crate::word_as(u32::from(flags & bit != 0))
            )
        );
    }
    if tiles[10] != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tiles[10]),
                crate::word_as(0xfa3u32),
                crate::word_as(u32::from(flags & 0x400 != 0))
            )
        );
        let alpha = x87_quiet_bits(e.global::<u32>(ALPHA_LIMIT_01023CD8));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(tiles[10]),
                crate::word_as(0xfa9u32),
                crate::word_as(alpha),
                crate::word_as(1u32)
            )
        );
    }
    let height = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(holder), crate::word_as(0xfb0u32))
    )
    .into_ret()
    .f64();
    let half = x87_div(height, e.global::<f64>(TWO_DOUBLE));
    let mut y = x87_store32(x87_sub(half, e.global::<f64>(TWENTY_DOUBLE)));
    if flags & 0x10 != 0 || flags & 0x20 != 0 {
        y = x87_store32(x87_add(x87_load32(y), x87_load32(y)));
    }
    for tile in [tiles[6], tiles[7]] {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(tile),
                crate::word_as(0xfa2u32),
                crate::word_as(x87_quiet_bits(y)),
                crate::word_as(1u32)
            )
        );
    }
    for (tile, offset) in [(tiles[8], offset_a), (tiles[9], offset_b)] {
        let moved = x87_store32(x87_add(x87_load32(y), x87_m32(offset)));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(tile),
                crate::word_as(0xfa2u32),
                crate::word_as(x87_quiet_bits(moved)),
                crate::word_as(1u32)
            )
        );
    }
}

/// `fn_00728da0`'s weapon part (`traits`: title, value, the `0x1009` damage trait).
fn show_weapon(e: &mut Engine, weapon: u32, tiles: &[u32; 12], traits: [u32; 3]) {
    let [title_trait, value_trait, damage_trait] = traits;
    let number = typed_call!(
        crate::facegen::FAMILY,
        0x0066_3b60,
        crate::facegen::ninode::grouping(e, crate::word_as(weapon))
    )
    .into_ret()
    .u32();
    let multiplier = 1.0f32.to_bits();
    let player = e.global::<u32>(PLAYER);
    let owner = if player != 0 { player + 0xa4 } else { 0 };
    let per_second = typed_call!(
        crate::forms::FAMILY,
        0x0064_5380,
        crate::forms::unplaced_a_009::calculate_weapon_dps(
            e,
            crate::word_as(owner),
            crate::word_as(weapon),
            crate::word_as(multiplier),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0xffff_ffffu32),
            crate::word_as(0.0f32.to_bits()),
            crate::word_as(0.0f32.to_bits()),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .f64();
    let per_second = x87_store32(per_second);
    // `FCOMP double 0.0; TEST AH,0x41; JP`: the damage only when the multiplier is above
    // `0.0` (or NaN).
    let zero: f64 = e.global(ZERO_DOUBLE);
    let damage = if matches!(
        x87_load32(multiplier).partial_cmp(&zero),
        Some(std::cmp::Ordering::Greater) | None
    ) {
        let damage = typed_call!(
            crate::forms::FAMILY,
            0x0064_50f0,
            crate::forms::entry_conditions::combat_formulas_calc_weapon_damage_for_display(
                e,
                crate::word_as(weapon),
                crate::word_as(multiplier),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .f64();
        x87_store32(damage)
    } else {
        0.0f32.to_bits()
    };
    e.with_stack(0x80, |e, buffer| {
        let rounded = typed_call!(
            crate::forms::FAMILY,
            0x004b_d510,
            crate::forms::inventory_stacks::round_to_multiple(
                e,
                crate::word_as(x87_quiet_bits(per_second)),
                crate::word_as(1.0f32.to_bits())
            )
        )
        .into_ret()
        .f64();
        let whole = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, rounded)
        )
        .into_ret()
        .u32();
        e.call(FORMAT, &args![buffer, 0x80u32, INT_FORMAT, whole]);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tiles[1]),
                crate::word_as(value_trait),
                crate::word_as(buffer),
                crate::word_as(1u32)
            )
        );
        e.set_global(FADE_TILE_011D8EAC, tiles[1]);
        let projectiles = u32::from(
            e.call(GET_NUM_PROJECTILES, &args![weapon, 0u32, 0u32, 0u32])
                .u8(),
        );
        if projectiles > 1 {
            let each = x87_store32(x87_div(x87_m32(damage), f64::from(projectiles)));
            let [low, high] = double_words(each);
            e.call(
                FORMAT,
                &args![
                    buffer,
                    0x80u32,
                    PER_PROJECTILE_FORMAT,
                    low,
                    high,
                    projectiles
                ],
            );
        } else {
            let rounded = typed_call!(
                crate::forms::FAMILY,
                0x004b_d510,
                crate::forms::inventory_stacks::round_to_multiple(
                    e,
                    crate::word_as(x87_quiet_bits(damage)),
                    crate::word_as(1.0f32.to_bits())
                )
            )
            .into_ret()
            .f64();
            let whole = typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, rounded)
            )
            .into_ret()
            .u32();
            e.call(FORMAT, &args![buffer, 0x80u32, INT_FORMAT, whole]);
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tiles[11]),
                crate::word_as(value_trait),
                crate::word_as(buffer),
                crate::word_as(1u32)
            )
        );
        e.set_global(FADE_TILE_011D8EB0, tiles[11]);
        let scale = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(
                e,
                crate::word_as(x87_quiet_bits(multiplier)),
                crate::word_as(1.0f32.to_bits())
            )
        )
        .into_ret()
        .f64();
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(tiles[4]),
                crate::word_as(damage_trait),
                crate::word_as(x87_store32(scale)),
                crate::word_as(1u32)
            )
        );
        e.call(FORMAT, &args![buffer, 0x80u32, INT_FORMAT, number]);
        if tiles[10] != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1350,
                crate::dispatch::tile::set_string(
                    e,
                    crate::word_as(tiles[10]),
                    crate::word_as(value_trait),
                    crate::word_as(buffer),
                    crate::word_as(1u32)
                )
            );
        }
        e.set_global(TILE_011D8EB4, tiles[10]);
        if e.call(GET_CURRENT_AMMO, &args![weapon, 0u32]).u32() != 0 {
            let player = e.global::<u32>(PLAYER);
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
            e.vcall(process, 0x148, &args![]);
            let player = e.global::<u32>(PLAYER);
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
            e.vcall(process, 0x14c, &args![]);
            let ammo = e.call(GET_CURRENT_AMMO, &args![weapon, 0u32]).u32();
            let mut name = typed_call!(
                crate::facegen::FAMILY,
                0x0066_3b40,
                crate::facegen::ninode::accumulator(e, crate::word_as(ammo))
            )
            .into_ret()
            .u32();
            let ammo = e.call(GET_CURRENT_AMMO, &args![weapon, 0u32]).u32();
            let player = e.global::<u32>(PLAYER);
            let changes = typed_call!(
                crate::forms::FAMILY,
                0x004b_f220,
                crate::forms::component_queries::inventory_changes_get_inventory_changes(
                    e,
                    crate::word_as(player)
                )
            )
            .into_ret()
            .u32();
            let count = typed_call!(
                crate::dispatch::FAMILY,
                0x004c_8f30,
                crate::dispatch::refs::item_count(e, crate::word_as(changes), crate::word_as(ammo))
            )
            .into_ret()
            .u32();
            let loaded = 0u32;
            if name == 0 || e.mem.u8(name) == 0 {
                let ammo = e.call(GET_CURRENT_AMMO, &args![weapon, 0u32]).u32();
                name = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_8da0,
                    crate::cell_refs::methods::mapmarkerdata_get_offset(
                        e,
                        crate::word_as(ammo + 0x30)
                    )
                )
                .into_ret()
                .u32();
            }
            let rate = typed_call!(
                crate::interface::FAMILY,
                0x0070_9430,
                crate::interface::control::tes_object_weap_get_ammo_regen_rate(
                    e,
                    crate::word_as(weapon),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .f64();
            // `FCOMP double 0.0; TEST AH,0x44; JP`: regenerating unless equal to `0.0`.
            if rate != zero {
                e.call(FORMAT, &args![buffer, 0x80u32, ONE_STRING_FORMAT, name]);
            } else {
                e.call(
                    FORMAT,
                    &args![
                        buffer,
                        0x80u32,
                        AMMO_COUNT_FORMAT,
                        name,
                        loaded,
                        count.wrapping_sub(loaded)
                    ],
                );
            }
        } else {
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(0x80u32),
                    crate::word_as(DASHES_TEXT)
                )
            );
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tiles[5]),
                crate::word_as(title_trait),
                crate::word_as(buffer),
                crate::word_as(1u32)
            )
        );
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0072_6ff0, recipe_menu_create(u32, u32) -> u32),
        entry!(0x0072_73f0, fn_007273f0(Ptr) -> bool),
        entry!(0x0072_74b0, recipe_menu_do_click(Ptr, i32, u32)),
        entry!(0x0072_7680, fn_00727680(Ptr, u32, u32)),
        entry!(0x0072_7920, fn_00727920(u32) -> u32),
        entry!(0x0072_7b10, recipe_menu_do_enter(Ptr, i32, u32)),
        entry!(0x0072_84f0, fn_007284f0(i32)),
        entry!(0x0072_8a70, recipe_menu_do_idle(Ptr)),
        entry!(0x0072_8c10, fn_00728c10(u32, u32) -> i32),
        entry!(0x0072_8da0, fn_00728da0(Ptr, u32, u32)),
        entry!(
            0x0072_9ae0,
            fn_00729ae0(Ptr<ListBox>, u32, u32, u32, u32) -> u32
        ),
        entry!(0x0072_9fe0, list_box_tes_recipe_filter(Ptr<ListBox>, u32)),
        entry!(
            0x0072_a660,
            list_box_tes_recipe_restore_list_state(Ptr<ListBox>, u8)
        ),
        entry!(
            0x0072_a900,
            list_box_tes_recipe_component_add_item(Ptr<ListBox>, u32, u32, u32, u32) -> u32
        ),
    ]
}
