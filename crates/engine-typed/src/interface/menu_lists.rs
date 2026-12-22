use super::components::component_set_int_3 as set_int;
use super::control::{component_ftol as float_to_int, component_tile_value as tile_value};
use super::map_menu_p3::above;
use super::menu_manager_p2 as lists;
use crate::native::to_float;
use engine_core::prelude::*;
use engine_core::x87::x87_step;

const FIRST: u32 = 4;
const SECOND: u32 = 8;
const CONTAINER: u32 = 0xc;
const HIGHLIGHT: u32 = 0x10;
const SCROLLBAR: u32 = 0x14;
const TEMPLATE: u32 = 0x18;
const NEXT_INDEX: u32 = 0x1c;
const TOTAL_HEIGHT: u32 = 0x20;
const SAVED_HIGHLIGHT: u32 = 0x24;
const SAVED_SCROLL: u32 = 0x28;
const FLAGS: u32 = 0x2c;
const ITEM_FILTERED: u32 = 8;
const DELETE: u32 = 0;
const ITEM_AT: u32 = 0x14;

type ListBoxMethod = fn(&mut Engine, Ptr);
type ListBoxTest = fn(&mut Engine, Ptr) -> bool;
type ListBoxCount = fn(&mut Engine, Ptr) -> i32;

#[derive(Clone, Copy)]
struct StaticTrait {
    guard: u32,
    bit: u32,
    cache: u32,
    name: u32,
}
#[derive(Clone, Copy)]
struct RecipeListBox {
    vtable: u32,
    remove_all: ListBoxMethod,
    synchronize: ListBoxMethod,
    is_enabled: ListBoxTest,
    update_highlight_box_pos: ListBoxMethod,
    set_total_list_height: ListBoxMethod,
    num_unfiltered: ListBoxCount,
    enabled_trait: StaticTrait,

    highlight_y_trait: StaticTrait,
    selected_height_trait: StaticTrait,
    num_filtered_trait: StaticTrait,
}

const LIST_INDEX: u32 = 0xfac;
const LIST_HEIGHT: u32 = 0xfb0;
const LIST_VALUE: u32 = 0xfa2;
const USER_TRAIT: u32 = 0x7d0;

const BOTTOM_TEXT: u32 = 0x0106_f88c;
const COMPONENT_LIST_BOX: RecipeListBox = RecipeListBox {
    vtable: 0x0107_0610,
    remove_all: |e, list| {
        typed_call!(
            super::FAMILY,
            0x0072_aba0,
            recipe_component_remove_all(e, list)
        )
    },
    synchronize: |e, list| {
        typed_call!(
            super::FAMILY,
            0x0072_c130,
            recipe_component_synchronize(e, list)
        )
    },
    is_enabled: |e, list| {
        typed_call!(
            super::FAMILY,
            0x0072_c200,
            recipe_component_is_enabled(e, list)
        )
    },
    update_highlight_box_pos: |e, list| {
        typed_call!(
            super::FAMILY,
            0x0072_c2b0,
            recipe_component_update_highlight_box_pos(e, list)
        )
    },
    set_total_list_height: |e, list| {
        typed_call!(
            super::FAMILY,
            0x0072_c5d0,
            recipe_component_set_total_list_height(e, list)
        )
    },
    num_unfiltered: |e, list| {
        typed_call!(
            super::FAMILY,
            0x0072_ccd0,
            recipe_component_num_unfiltered(e, list)
        )
    },
    enabled_trait: COMPONENT_STATICS[0],
    highlight_y_trait: COMPONENT_STATICS[1],
    selected_height_trait: COMPONENT_STATICS[2],
    num_filtered_trait: COMPONENT_STATICS[3],
};
const COMPONENT_STATICS: [StaticTrait; 4] = statics([0x011d_8f6c, 0x011d_8f78, 0x011d_8f94]);
const CONDITION_LIST_BOX: RecipeListBox = RecipeListBox {
    vtable: 0x0107_0638,
    remove_all: |e, list| {
        typed_call!(
            super::FAMILY,
            0x0072_b350,
            condition_item_remove_all(e, list)
        )
    },
    synchronize: |e, list| {
        typed_call!(
            super::FAMILY,
            0x0072_c700,
            condition_item_synchronize(e, list)
        )
    },
    is_enabled: |e, list| {
        typed_call!(
            super::FAMILY,
            0x0072_c7d0,
            condition_item_is_enabled(e, list)
        )
    },
    update_highlight_box_pos: |e, list| {
        typed_call!(
            super::FAMILY,
            0x0072_c880,
            condition_item_update_highlight_box_pos(e, list)
        )
    },
    set_total_list_height: |e, list| {
        typed_call!(
            super::FAMILY,
            0x0072_cba0,
            condition_item_set_total_list_height(e, list)
        )
    },
    num_unfiltered: |e, list| {
        typed_call!(
            super::FAMILY,
            0x0072_cd80,
            condition_item_num_unfiltered(e, list)
        )
    },
    enabled_trait: CONDITION_STATICS[0],
    highlight_y_trait: CONDITION_STATICS[1],
    selected_height_trait: CONDITION_STATICS[2],
    num_filtered_trait: CONDITION_STATICS[3],
};
const CONDITION_STATICS: [StaticTrait; 4] = statics([0x011d_8f80, 0x011d_8f8c, 0x011d_8f9c]);
const DOWNLOADS_SET_ENABLED_TRAIT: StaticTrait =
    static_trait_of(0x011d_ac88, 1, 0x011d_ac84, ENABLED_TEXT);
const ENABLED_TEXT: u32 = 0x0107_0244;
const FILE_ENTRY_HIGHLIGHT_Y_TRAIT: StaticTrait =
    static_trait_of(0x011d_acd0, 1, 0x011d_accc, HIGHLIGHT_Y_TEXT);
const FILE_ENTRY_IS_ENABLED_TRAIT: StaticTrait =
    static_trait_of(0x011d_aca8, 1, 0x011d_aca4, ENABLED_TEXT);
const FILE_ENTRY_NUM_UNFILTERED_TRAIT: StaticTrait =
    static_trait_of(0x011d_ac98, 1, 0x011d_ac94, NUM_FILTERED_TEXT);
const FILE_ENTRY_SELECTED_HEIGHT_TRAIT: StaticTrait =
    static_trait_of(0x011d_acd0, 2, 0x011d_acc8, SELECTED_HEIGHT_TEXT);
const FILE_ENTRY_SELECT_TRAIT: StaticTrait =
    static_trait_of(0x011d_acc4, 1, 0x011d_acc0, TRAIT_NAME_SELECTED);
const FILE_ENTRY_SET_ENABLED_TRAIT: StaticTrait =
    static_trait_of(0x011d_aca0, 1, 0x011d_ac9c, ENABLED_TEXT);
const HIGHLIGHT_BOX_TEXT: u32 = 0x0106_f898;
const HIGHLIGHT_Y_TEXT: u32 = 0x0106_f8c0;
const KEEP_ITEM_TILES: u32 = 0x011d_8909;
const LEFT_TEXT: u32 = 0x0106_f884;
const LIST_ITEM_TILE: u32 = 0;
const NUMBER_OF_ITEMS_TEXT: u32 = 0x0106_f8f8;
const NUM_FILTERED_TEXT: u32 = 0x0106_f8d0;
const OPTION_HIGHLIGHT_Y_TRAIT: StaticTrait =
    static_trait_of(0x011d_acbc, 1, 0x011d_acb8, HIGHLIGHT_Y_TEXT);
const OPTION_IS_ENABLED_TRAIT: StaticTrait =
    static_trait_of(0x011d_ac78, 1, 0x011d_ac74, ENABLED_TEXT);
const OPTION_NUM_UNFILTERED_TRAIT: StaticTrait =
    static_trait_of(0x011d_acd8, 1, 0x011d_acd4, NUM_FILTERED_TEXT);
const OPTION_SELECTED_HEIGHT_TRAIT: StaticTrait =
    static_trait_of(0x011d_acbc, 2, 0x011d_acb4, SELECTED_HEIGHT_TEXT);
const OPTION_SELECT_TRAIT: StaticTrait =
    static_trait_of(0x011d_acb0, 1, 0x011d_acac, TRAIT_NAME_SELECTED);
const OPTION_SET_ENABLED_TRAIT: StaticTrait =
    static_trait_of(0x011d_ac70, 1, 0x011d_ac6c, ENABLED_TEXT);
const RECIPE_LIST_BOX: RecipeListBox = RecipeListBox {
    vtable: 0x0107_05d4,
    remove_all: |e, list| typed_call!(super::FAMILY, 0x0072_9d80, recipe_remove_all(e, list)),
    synchronize: |e, list| typed_call!(super::FAMILY, 0x0072_bb60, recipe_synchronize(e, list)),
    is_enabled: |e, list| typed_call!(super::FAMILY, 0x0072_bc30, recipe_is_enabled(e, list)),
    update_highlight_box_pos: |e, list| {
        typed_call!(
            super::FAMILY,
            0x0072_bce0,
            recipe_update_highlight_box_pos(e, list)
        )
    },
    set_total_list_height: |e, list| {
        typed_call!(
            super::FAMILY,
            0x0072_c000,
            recipe_set_total_list_height(e, list)
        )
    },
    num_unfiltered: |e, list| {
        typed_call!(super::FAMILY, 0x0072_bab0, recipe_count_unfiltered(e, list))
    },
    enabled_trait: RECIPE_STATICS[0],
    highlight_y_trait: RECIPE_STATICS[1],
    selected_height_trait: RECIPE_STATICS[2],
    num_filtered_trait: RECIPE_STATICS[3],
};
const RECIPE_STATICS: [StaticTrait; 4] = statics([0x011d_8f58, 0x011d_8f64, 0x011d_8f50]);
const RIGHT_TEXT: u32 = 0x0106_f87c;
const SCROLL_DELTA_TEXT: u32 = 0x0106_f90c;
const SELECTED_HEIGHT_TEXT: u32 = 0x0106_f8ac;
const TOP_TEXT: u32 = 0x0106_f894;
const TRAIT_NAME_SELECTED: u32 = 0x0107_1b64;
const ZERO_DOUBLE: u32 = 0x0101_2060;

fn static_trait(e: &mut Engine, which: StaticTrait) -> u32 {
    if e.mem.u32(which.guard) & which.bit == 0 {
        let guard = e.mem.u32(which.guard);
        e.mem.set_u32(which.guard, guard | which.bit);
        let id = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0940,
                crate::dispatch::tile_graph::add_user_trait(
                    e,
                    crate::word_as(which.name),
                    crate::word_as(u32::MAX)
                )
            )
            .to_ne_bytes(),
        );
        e.mem.set_u32(which.cache, id);
    }
    e.mem.u32(which.cache)
}

pub(crate) fn node_item(e: &mut Engine, node: u32) -> u32 {
    let node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(node)
}

pub(crate) fn node_next(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

fn tile_index(e: &mut Engine, tile: u32) -> i32 {
    let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(LIST_INDEX)); registers tile, LIST_INDEX).f64();
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    ))
    .i32()
}

fn tile_enabled(e: &mut Engine, tile: u32) -> bool {
    let enabled = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(ENABLED_TEXT),
                crate::word_as(u32::MAX)
            )
        )
        .to_ne_bytes(),
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(enabled))
    )
}

fn list_box_construct(e: &mut Engine, this: Ptr, kind: RecipeListBox) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_40c0,
        crate::interface::menu_manager_p2::fn_007240c0(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this.byte_add(FIRST).addr()))
    );
    e.mem.set_u32(this.addr(), kind.vtable);
    e.mem.set_u32(this.byte_add(SCROLLBAR).addr(), 0);
    e.mem.set_u32(this.byte_add(HIGHLIGHT).addr(), 0);
    e.mem.set_u32(this.byte_add(CONTAINER).addr(), 0);
    e.mem.set_u32(this.byte_add(TEMPLATE).addr(), 0);
    e.mem.set_u16(this.byte_add(FLAGS).addr(), 0);
    e.mem.set_u16(this.byte_add(NEXT_INDEX).addr(), 0);
    e.mem.set_f32(this.byte_add(SAVED_SCROLL).addr(), 0.0);
    e.mem.set_f32(this.byte_add(SAVED_HIGHLIGHT).addr(), 0.0);
    e.mem.set_f32(this.byte_add(TOTAL_HEIGHT).addr(), 0.0);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007a_1950, crate::interface::map_menu::fn_007a1950(e, crate::word_as(this), 0u8, 1u8); words this, 0u32, 1u32);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_1130,
        crate::interface::menu_manager_p2::fn_00721130(e, crate::word_as(this))
    );
    this
}

fn list_box_destruct(e: &mut Engine, this: Ptr, kind: RecipeListBox) {
    e.mem.set_u32(this.addr(), kind.vtable);
    (kind.remove_all)(e, this);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_11c0,
        crate::interface::menu_manager_p2::fn_007211c0(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.byte_add(FIRST).addr()))
    );
}

fn list_box_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
    run_destructor: ListBoxMethod,
) -> Ptr {
    run_destructor(e, this);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

fn delete_item(e: &mut Engine, this: Ptr, read_entry: impl Fn(&mut Engine) -> u32) {
    if e.global::<u8>(KEEP_ITEM_TILES) == 0 {
        let entry = read_entry(e);
        let tile = e.mem.u32(entry);
        if tile != 0 {
            e.vcall(tile, DELETE, &args![1u32]);
        }
    }
    release_item(e, this, read_entry);
}

fn release_item(e: &mut Engine, this: Ptr, read_entry: impl Fn(&mut Engine) -> u32) {
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_42c0,
        crate::interface::menu_manager_p2::fn_007242c0(e, crate::word_as(this), 1u32)
    ) {
        let entry = read_entry(e);
        let data = e.mem.u32(entry + 4);
        if data != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_59e0,
                crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                    e,
                    crate::word_as(data),
                    1u32
                )
            );
        }
    }
    let entry = read_entry(e);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(entry))
    );
}

fn list_box_remove_all(e: &mut Engine, this: Ptr, kind: RecipeListBox) {
    clear_list_items(e, this);
    (kind.set_total_list_height)(e, this);
    e.mem.set_u32(this.byte_add(HIGHLIGHT).addr(), 0);
    (kind.update_highlight_box_pos)(e, this);
}

fn clear_list_items(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    loop {
        let second = e.mem.u32(base.wrapping_add(SECOND));
        if second == 0 || node_item(e, second) == 0 {
            break;
        }
        let second = e.mem.u32(base.wrapping_add(SECOND));
        let next = node_next(e, second);
        delete_item(e, this, |e| {
            let node = e.mem.u32(base.wrapping_add(SECOND));
            node_item(e, node)
        });
        let second = e.mem.u32(base.wrapping_add(SECOND));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x006e_cd40,
            crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                e,
                crate::word_as(second),
                0u32
            )
        );
        let second = e.mem.u32(base.wrapping_add(SECOND));
        if second != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_02f0,
                crate::scene::containers::list_delete(e, crate::word_as(second), 1u32)
            );
        }
        e.mem.set_u32(base.wrapping_add(SECOND), next);
    }
    if e.mem.u32(base.wrapping_add(FIRST)) != 0 {
        delete_item(e, this, |e| e.mem.u32(base.wrapping_add(FIRST)));
    }
    e.mem.set_u32(base.wrapping_add(FIRST), 0);
    e.mem.set_u16(this.byte_add(NEXT_INDEX).addr(), 0);
    e.mem.set_f32(this.byte_add(TOTAL_HEIGHT).addr(), 0.0);
    if !Ptr::<()>::new(e.mem.u32(this.byte_add(CONTAINER).addr())).is_null() {
        let num_filtered = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(NUM_FILTERED_TEXT))
            )
            .to_ne_bytes(),
        );
        let container = Ptr::<()>::new(e.mem.u32(this.byte_add(CONTAINER).addr()));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(container), crate::word_as(num_filtered), crate::word_as(0.0f32.to_bits()), 1u8); words container, num_filtered, 0.0f32.to_bits(), 1u32);
    }
}

fn list_box_sort(e: &mut Engine, this: Ptr, kind: RecipeListBox, compare: u32) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0083_fd60,
        crate::dispatch::unplaced_b_g1::vats_camera::bs_simple_list_sort(
            e,
            this.byte_add(FIRST),
            compare
        )
    );
    (kind.synchronize)(e, this);
}

fn list_box_highlight(e: &mut Engine, this: Ptr, kind: RecipeListBox, tile: u32) -> bool {
    if !(kind.is_enabled)(e, this) {
        return false;
    }
    if tile != 0 {
        if !engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_42f0,
            crate::interface::menu_manager_p2::fn_007242f0(
                e,
                crate::word_as(this),
                crate::word_as(tile)
            )
        ) {
            return false;
        }
        if !tile_enabled(e, tile) {
            return false;
        }
    }
    e.mem.set_u32(this.byte_add(HIGHLIGHT).addr(), tile);
    (kind.update_highlight_box_pos)(e, this);
    true
}

fn page_step(e: &mut Engine, this: Ptr, negate: bool) -> i32 {
    let container = Ptr::<()>::new(e.mem.u32(this.byte_add(CONTAINER).addr()));
    if container.is_null() {
        return 0;
    }
    let extent = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(container), crate::word_as(LIST_HEIGHT)); registers container, LIST_HEIGHT).f64();
    let numerator = if negate { -extent } else { extent };
    let scroll_delta = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(SCROLL_DELTA_TEXT))
        )
        .to_ne_bytes(),
    );
    let container = Ptr::<()>::new(e.mem.u32(this.byte_add(CONTAINER).addr()));
    let delta = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(container), crate::word_as(scroll_delta)); registers container, scroll_delta)
        .f64();
    let step = x87_store32(x87_div(numerator, delta));
    let rounded = e
        .call(0x004b_d510, &args![x87_quiet_bits(step), 1.0f32.to_bits()])
        .f64();
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, rounded)
    ))
    .i32()
}

fn list_box_get_highlight_target(
    e: &mut Engine,
    this: Ptr,
    kind: RecipeListBox,
    direction: u32,
) -> u32 {
    let mut target = 0u32;
    let step = match direction {
        1 => -1,
        2 => 1,
        0xf => page_step(e, this, true),
        0x10 => page_step(e, this, false),
        _ => 0,
    };
    if (kind.is_enabled)(e, this) && step != 0 && e.mem.u16(this.byte_add(NEXT_INDEX).addr()) != 0 {
        let last = i32::from(e.mem.u16(this.byte_add(NEXT_INDEX).addr())) - 1;
        let mut index = if !Ptr::<()>::new(e.mem.u32(this.byte_add(HIGHLIGHT).addr())).is_null() {
            let highlighted = Ptr::<()>::new(e.mem.u32(this.byte_add(HIGHLIGHT).addr())).addr();
            let moved = tile_index(e, highlighted).wrapping_add(step);
            if moved < 0 {
                0
            } else if moved > last {
                last
            } else {
                moved
            }
        } else if step > 0 {
            0
        } else {
            last
        };
        'search: loop {
            let mut node = lists::first_node(this.addr());
            while target == 0 && node != 0 && node_item(e, node) != 0 {
                let item = node_item(e, node);
                let tile = e.mem.u32(item);
                let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(LIST_INDEX)); registers tile, LIST_INDEX).f64();
                if f64::from(index) == value {
                    let item = node_item(e, node);
                    target = e.mem.u32(item);
                }
                node = node_next(e, node);
            }
            if target == 0 || tile_enabled(e, target) {
                break;
            }
            target = 0;
            if step > 0 {
                index = index.wrapping_add(1);
                if index > last {
                    index = last - 1;
                    loop {
                        if target != 0 && tile_enabled(e, target) {
                            break 'search;
                        }
                        if index < 0 {
                            break 'search;
                        }
                        target = e.vcall(this.addr(), ITEM_AT, &args![index, 0u32]).u32();
                        index -= 1;
                    }
                }
            } else if step < 0 {
                index = index.wrapping_sub(1);
                if index < 0 {
                    index = 1;
                    loop {
                        if target != 0 && tile_enabled(e, target) {
                            break 'search;
                        }
                        if index > last {
                            break 'search;
                        }
                        target = e.vcall(this.addr(), ITEM_AT, &args![index, 0u32]).u32();
                        index += 1;
                    }
                }
            }
        }
    }
    if target != Ptr::<()>::new(e.mem.u32(this.byte_add(HIGHLIGHT).addr())).addr() {
        target
    } else {
        0
    }
}

fn list_box_synchronize(e: &mut Engine, this: Ptr, kind: RecipeListBox) {
    renumber_visible(e, this);
    (kind.set_total_list_height)(e, this);
    (kind.update_highlight_box_pos)(e, this);
}

fn renumber_visible(e: &mut Engine, this: Ptr) {
    e.mem.set_u16(this.byte_add(NEXT_INDEX).addr(), 0);
    e.mem.set_f32(this.byte_add(TOTAL_HEIGHT).addr(), 0.0);
    let mut node = lists::first_node(this.addr());
    while node != 0 && node_item(e, node) != 0 {
        let item = node_item(e, node);
        if e.mem.u8(item.wrapping_add(ITEM_FILTERED)) == 0 {
            let index = e.mem.u16(this.byte_add(NEXT_INDEX).addr());
            e.mem
                .set_u16(this.byte_add(NEXT_INDEX).addr(), index.wrapping_add(1));
            let item = node_item(e, node);
            let tile = e.mem.u32(item);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(tile),
                    crate::word_as(LIST_INDEX),
                    crate::word_as(u32::from(index))
                )
            );
            let item = node_item(e, node);
            let tile = e.mem.u32(item);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0072_69d0,
                crate::interface::menu_selection::list_box_init_tile_position(
                    e,
                    crate::word_as(this),
                    crate::word_as(tile)
                )
            );
        }
        node = node_next(e, node);
    }
}

fn list_box_is_enabled(e: &mut Engine, this: Ptr, kind: RecipeListBox) -> bool {
    static_trait(e, kind.enabled_trait);
    if Ptr::<()>::new(e.mem.u32(this.byte_add(CONTAINER).addr())).is_null() {
        return false;
    }
    let enabled = e.mem.u32(kind.enabled_trait.cache);
    let container = Ptr::<()>::new(e.mem.u32(this.byte_add(CONTAINER).addr()));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(container), crate::word_as(enabled))
    )
}

fn list_box_update_highlight_box_pos(e: &mut Engine, this: Ptr, kind: RecipeListBox) {
    static_trait(e, kind.highlight_y_trait);
    static_trait(e, kind.selected_height_trait);
    if Ptr::<()>::new(e.mem.u32(this.byte_add(CONTAINER).addr())).is_null() {
        return;
    }
    if Ptr::<()>::new(e.mem.u32(this.byte_add(HIGHLIGHT).addr())).is_null() {
        let y_trait = e.mem.u32(kind.highlight_y_trait.cache);
        let container = Ptr::<()>::new(e.mem.u32(this.byte_add(CONTAINER).addr()));
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(container),
                crate::word_as(y_trait),
                crate::word_as(u32::MAX)
            )
        );
        let height_trait = e.mem.u32(kind.selected_height_trait.cache);
        let container = Ptr::<()>::new(e.mem.u32(this.byte_add(CONTAINER).addr()));
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(container),
                crate::word_as(height_trait),
                crate::word_as(0u32)
            )
        );
        return;
    }
    let y_trait = e.mem.u32(kind.highlight_y_trait.cache);
    let container = Ptr::<()>::new(e.mem.u32(this.byte_add(CONTAINER).addr()));
    let y_value = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0f30,
        crate::dispatch::tile::get_value(e, crate::word_as(container), crate::word_as(y_trait))
    )
    .addr();
    let height_trait = e.mem.u32(kind.selected_height_trait.cache);
    let container = Ptr::<()>::new(e.mem.u32(this.byte_add(CONTAINER).addr()));
    let height_value = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0f30,
        crate::dispatch::tile::get_value(
            e,
            crate::word_as(container),
            crate::word_as(height_trait)
        )
    )
    .addr();
    let highlighted = Ptr::<()>::new(e.mem.u32(this.byte_add(HIGHLIGHT).addr()));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9130,
        crate::dispatch::tile_graph::add_reference_action(
            e,
            crate::word_as(y_value),
            crate::word_as(USER_TRAIT),
            crate::word_as(highlighted),
            crate::word_as(LIST_VALUE)
        )
    );
    e.call(0x00a0_9410, &args![y_value, 0u32]);
    let highlighted = Ptr::<()>::new(e.mem.u32(this.byte_add(HIGHLIGHT).addr()));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9130,
        crate::dispatch::tile_graph::add_reference_action(
            e,
            crate::word_as(height_value),
            crate::word_as(USER_TRAIT),
            crate::word_as(highlighted),
            crate::word_as(LIST_HEIGHT)
        )
    );
    e.call(0x00a0_9410, &args![height_value, 0u32]);
    let highlighted = Ptr::<()>::new(e.mem.u32(this.byte_add(HIGHLIGHT).addr()));
    let flag = u8::from(
        (engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_aa80,
            crate::interface::item_list_box::fn_0071aa80(e, crate::word_as(highlighted))
        ) != 0),
    );
    let container = Ptr::<()>::new(e.mem.u32(this.byte_add(CONTAINER).addr()));
    let box_tile = e
        .call(0x00a0_8b20, &args![container, HIGHLIGHT_BOX_TEXT])
        .u32();
    if box_tile == 0 {
        return;
    }
    let top = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3da0,
        crate::dispatch::tile::child_by_name(e, crate::word_as(box_tile), crate::word_as(TOP_TEXT))
    )
    .addr();
    if top != 0 {
        lists::mark_tile(e, top, flag);
        for name in [BOTTOM_TEXT, LEFT_TEXT, RIGHT_TEXT] {
            let edge = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_3da0,
                crate::dispatch::tile::child_by_name(
                    e,
                    crate::word_as(box_tile),
                    crate::word_as(name)
                )
            )
            .addr();
            lists::mark_tile(e, edge, flag);
        }
    }
    lists::mark_tile(e, box_tile, flag);
}

fn list_box_set_total_list_height(e: &mut Engine, this: Ptr, kind: RecipeListBox) {
    let container = Ptr::<()>::new(e.mem.u32(this.byte_add(CONTAINER).addr()));
    if container.is_null() {
        return;
    }
    let visible = x87_store32(engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(container), crate::word_as(LIST_HEIGHT)); registers container, LIST_HEIGHT).f64());
    let mut steps = 1i32;
    let zero: f64 = e.global(ZERO_DOUBLE);
    let total_bits = e.mem.u32(this.byte_add(TOTAL_HEIGHT).addr());
    if above(x87_load32(total_bits), zero) && above(x87_load32(visible), zero) {
        let total_bits = e.mem.u32(this.byte_add(TOTAL_HEIGHT).addr());
        if x87_load32(visible) < x87_load32(total_bits) {
            let count = (kind.num_unfiltered)(e, this) as u32;
            let total_bits = e.mem.u32(this.byte_add(TOTAL_HEIGHT).addr());
            let difference = x87_sub(x87_load32(total_bits), x87_m32(visible));
            let product = x87_mul(f64::from(count), difference);
            let total_bits = e.mem.u32(this.byte_add(TOTAL_HEIGHT).addr());
            let ratio = x87_store32(x87_div(product, x87_m32(total_bits)));
            let rounded = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004e_4430, crate::cell_refs::operations::teswater_query(e, crate::word_as(x87_quiet_bits(ratio))); registers x87_quiet_bits(ratio)).f64();
            let whole = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, rounded)
            ))
            .i32();
            steps = e
                .call(0x0064_7b70, &args![whole.wrapping_add(1), 2i32])
                .i32();
        }
        if steps > 1 {
            let total_bits = e.mem.u32(this.byte_add(TOTAL_HEIGHT).addr());
            let difference = x87_sub(x87_load32(total_bits), x87_m32(visible));
            let delta = x87_store32(x87_div(difference, f64::from(steps - 1)));
            let scroll_delta = u32::from_ne_bytes(
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1860,
                    crate::dispatch::text_traits::lookup(e, crate::word_as(SCROLL_DELTA_TEXT))
                )
                .to_ne_bytes(),
            );
            let container = Ptr::<()>::new(e.mem.u32(this.byte_add(CONTAINER).addr()));
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(container), crate::word_as(scroll_delta), crate::word_as(x87_quiet_bits(delta)), 1u8); words container, scroll_delta, x87_quiet_bits(delta), 1u32);
        }
    }
    if !Ptr::<()>::new(e.mem.u32(this.byte_add(SCROLLBAR).addr())).is_null() {
        let number_of_items = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(NUMBER_OF_ITEMS_TEXT))
            )
            .to_ne_bytes(),
        );
        let scroll_bar = Ptr::<()>::new(e.mem.u32(this.byte_add(SCROLLBAR).addr()));
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(scroll_bar),
                crate::word_as(number_of_items),
                crate::word_as(steps)
            )
        );
    }
}

fn list_box_num_unfiltered(e: &mut Engine, this: Ptr, kind: RecipeListBox) -> i32 {
    static_trait(e, kind.num_filtered_trait);
    let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_6c40,
        crate::interface::small_units::fn_00726c40(e, crate::word_as(this))
    ))
    .i32();
    let num_filtered = e.mem.u32(kind.num_filtered_trait.cache);
    let container = Ptr::<()>::new(e.mem.u32(this.byte_add(CONTAINER).addr()));
    let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(container), crate::word_as(num_filtered)); registers container, num_filtered)
        .f64();
    let filtered = super::low_dword_signed(x87_fistp64_chop(X87Ext::from(value)));
    count.wrapping_sub(filtered)
}

fn user_trait(e: &mut Engine, name: u32) -> u32 {
    u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(name),
                crate::word_as(-1i32)
            )
        )
        .to_ne_bytes(),
    )
}

fn list_tile_at(e: &mut Engine, list: Ptr, index: i32) -> u32 {
    e.vcall(list.addr(), ITEM_AT, &args![index, 0u32]).u32()
}

fn cached_trait(e: &mut Engine, which: StaticTrait) -> u32 {
    let guard = e.mem.u32(which.guard);
    if guard & which.bit == 0 {
        e.mem.set_u32(which.guard, guard | which.bit);
        let id = user_trait(e, which.name);
        e.mem.set_u32(which.cache, id);
    }
    e.mem.u32(which.cache)
}

fn tile_is_true(e: &mut Engine, tile: Ptr, trait_id: u32) -> bool {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(trait_id))
    )
}

fn node_tile(e: &mut Engine, node: u32) -> u32 {
    let item = node_item(e, node);
    e.mem.u32(item + LIST_ITEM_TILE)
}

fn set_enabled(e: &mut Engine, this: Ptr, which: StaticTrait, enabled: u8) {
    let id = cached_trait(e, which);
    let container = Ptr::<()>::new(e.mem.u32(this.byte_add(CONTAINER).addr()));
    set_int(e, container, id, i32::from(enabled));
}

fn choice_enabled(e: &mut Engine, this: Ptr, which: StaticTrait) -> bool {
    let id = cached_trait(e, which);
    let container = Ptr::<()>::new(e.mem.u32(this.byte_add(CONTAINER).addr()));
    !container.is_null() && tile_is_true(e, container, id)
}

fn highlight_choice(
    e: &mut Engine,
    this: Ptr,
    tile: Ptr,
    can_choose: ListBoxTest,
    place_cursor: ListBoxMethod,
) -> bool {
    if !can_choose(e, this) {
        return false;
    }
    if !tile.is_null() {
        if !engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_42f0,
            crate::interface::menu_manager_p2::fn_007242f0(
                e,
                crate::word_as(this),
                crate::word_as(tile)
            )
        ) {
            return false;
        }
        let id = user_trait(e, ENABLED_TEXT);
        if !tile_is_true(e, tile, id) {
            return false;
        }
    }
    e.mem.set_u32(this.byte_add(HIGHLIGHT).addr(), tile.addr());
    place_cursor(e, this);
    true
}

fn choice_highlight_target(
    e: &mut Engine,
    this: Ptr,
    direction: u32,
    can_choose: ListBoxTest,
) -> u32 {
    let step: i32 = match direction {
        1 => -1,
        2 => 1,
        0xf => page_step(e, this, true),
        0x10 => page_step(e, this, false),
        _ => 0,
    };
    let mut found = 0u32;
    let count = i32::from(e.mem.u16(this.byte_add(NEXT_INDEX).addr()));
    if can_choose(e, this) && step != 0 && count != 0 {
        let last = count - 1;
        let highlighted = Ptr::<()>::new(e.mem.u32(this.byte_add(HIGHLIGHT).addr()));
        let mut index = if !highlighted.is_null() {
            let current_value = tile_value(e, highlighted, LIST_INDEX);
            let current = float_to_int(e, current_value);
            let moved = current.wrapping_add(step);
            if moved < 0 {
                0
            } else if moved > last {
                last
            } else {
                moved
            }
        } else if step > 0 {
            0
        } else {
            last
        };
        loop {
            let mut node = lists::first_node(this.addr());
            while found == 0 && node != 0 {
                if node_item(e, node) == 0 {
                    break;
                }
                let tile = node_tile(e, node);
                let value = tile_value(e, Ptr::new(tile), LIST_INDEX);
                if value == f64::from(index) {
                    found = node_tile(e, node);
                }
                node = node_next(e, node);
            }
            if found == 0 {
                break;
            }
            let id = user_trait(e, ENABLED_TEXT);
            if tile_is_true(e, Ptr::new(found), id) {
                break;
            }
            found = 0;
            if step > 0 {
                index += 1;
                if index > last {
                    index = last - 1;
                    loop {
                        if found != 0 {
                            let id = user_trait(e, ENABLED_TEXT);
                            if tile_is_true(e, Ptr::new(found), id) {
                                break;
                            }
                        }
                        if index < 0 {
                            break;
                        }
                        found = list_tile_at(e, this, index);
                        index -= 1;
                    }
                    break;
                }
            } else {
                index -= 1;
                if index < 0 {
                    index = 1;
                    loop {
                        if found != 0 {
                            let id = user_trait(e, ENABLED_TEXT);
                            if tile_is_true(e, Ptr::new(found), id) {
                                break;
                            }
                        }
                        if index > last {
                            break;
                        }
                        found = list_tile_at(e, this, index);
                        index += 1;
                    }
                    break;
                }
            }
        }
    }
    if found != Ptr::<()>::new(e.mem.u32(this.byte_add(HIGHLIGHT).addr())).addr() {
        found
    } else {
        0
    }
}

fn select_choice(
    e: &mut Engine,
    this: Ptr,
    tile: Ptr,
    mode: u32,
    (can_choose, which): (ListBoxTest, StaticTrait),
) -> bool {
    if !can_choose(e, this) || tile.is_null() {
        return false;
    }
    if !engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_42f0,
        crate::interface::menu_manager_p2::fn_007242f0(
            e,
            crate::word_as(this),
            crate::word_as(tile)
        )
    ) {
        return false;
    }
    let id = cached_trait(e, which);
    let selected = tile_is_true(e, tile, id);
    match mode {
        0 if !selected => {
            set_int(e, tile, id, 1);
            true
        }
        1 if selected => {
            set_int(e, tile, id, 0);
            true
        }
        2 => {
            set_int(e, tile, id, i32::from(!selected));
            true
        }
        _ => false,
    }
}

fn deselect_all(
    e: &mut Engine,
    this: Ptr,
    skip_filtered: u8,
    clear_choice: impl Fn(&mut Engine, Ptr, u32),
) {
    let mut node = lists::first_node(this.addr());
    while node != 0 {
        if node_item(e, node) == 0 {
            break;
        }
        let skip = skip_filtered != 0 && {
            let item = node_item(e, node);
            e.mem.u8(item + ITEM_FILTERED) != 0
        };
        if !skip {
            let tile = node_tile(e, node);
            clear_choice(e, this, tile);
        }
        node = node_next(e, node);
    }
}

fn choice_count(e: &mut Engine, this: Ptr, which: StaticTrait) -> i32 {
    let id = cached_trait(e, which);
    let items = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_6c40,
        crate::interface::small_units::fn_00726c40(e, crate::word_as(this))
    ))
    .i32();
    let container = Ptr::<()>::new(e.mem.u32(this.byte_add(CONTAINER).addr()));
    let value = tile_value(e, container, id);
    let filtered = super::low_dword_signed(x87_fistp64_chop(X87Ext::from(value)));
    items.wrapping_sub(filtered)
}

fn update_choice_highlight(
    e: &mut Engine,
    this: Ptr,
    (y_static, height_static): (StaticTrait, StaticTrait),
) {
    let y_trait = cached_trait(e, y_static);
    let height_trait = cached_trait(e, height_static);
    let container = Ptr::<()>::new(e.mem.u32(this.byte_add(CONTAINER).addr()));
    if container.is_null() {
        return;
    }
    let highlighted = Ptr::<()>::new(e.mem.u32(this.byte_add(HIGHLIGHT).addr()));
    if highlighted.is_null() {
        set_int(e, container, y_trait, -1);
        set_int(e, container, height_trait, 0);
        return;
    }
    let y_value = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0f30,
        crate::dispatch::tile::get_value(e, crate::word_as(container), crate::word_as(y_trait))
    )
    .addr();
    let height_value = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0f30,
        crate::dispatch::tile::get_value(
            e,
            crate::word_as(container),
            crate::word_as(height_trait)
        )
    )
    .addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9130,
        crate::dispatch::tile_graph::add_reference_action(
            e,
            crate::word_as(y_value),
            crate::word_as(USER_TRAIT),
            crate::word_as(highlighted),
            crate::word_as(LIST_VALUE)
        )
    );
    e.call(0x00a0_9410, &args![y_value, 0u32]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9130,
        crate::dispatch::tile_graph::add_reference_action(
            e,
            crate::word_as(height_value),
            crate::word_as(USER_TRAIT),
            crate::word_as(highlighted),
            crate::word_as(LIST_HEIGHT)
        )
    );
    e.call(0x00a0_9410, &args![height_value, 0u32]);
    let flag = u8::from(
        (engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_aa80,
            crate::interface::item_list_box::fn_0071aa80(e, crate::word_as(highlighted))
        ) != 0),
    );
    let box_tile = e
        .call(0x00a0_8b20, &args![container, HIGHLIGHT_BOX_TEXT])
        .u32();
    if box_tile == 0 {
        return;
    }
    let top = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3da0,
        crate::dispatch::tile::child_by_name(e, crate::word_as(box_tile), crate::word_as(TOP_TEXT))
    )
    .addr();
    if top != 0 {
        lists::mark_tile(e, top, flag);
        for name in [BOTTOM_TEXT, LEFT_TEXT, RIGHT_TEXT] {
            let edge = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_3da0,
                crate::dispatch::tile::child_by_name(
                    e,
                    crate::word_as(box_tile),
                    crate::word_as(name)
                )
            )
            .addr();
            lists::mark_tile(e, edge, flag);
        }
    }
    lists::mark_tile(e, box_tile, flag);
}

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

const fn static_trait_of(guard: u32, bit: u32, cache: u32, name: u32) -> StaticTrait {
    StaticTrait {
        guard,
        bit,
        cache,
        name,
    }
}

// Typed from 007299a0
pub fn construct_recipe_list(e: &mut Engine, this: Ptr) -> Ptr {
    list_box_construct(e, this, RECIPE_LIST_BOX)
}

// Typed from 00729a70
pub fn destroy_recipe_list(e: &mut Engine, this: Ptr) {
    list_box_destruct(e, this, RECIPE_LIST_BOX);
}

// Typed from 00729d80
pub fn recipe_remove_all(e: &mut Engine, this: Ptr) {
    list_box_remove_all(e, this, RECIPE_LIST_BOX);
}

// Typed from 00729fb0
pub fn recipe_sort(e: &mut Engine, this: Ptr, compare: u32) {
    list_box_sort(e, this, RECIPE_LIST_BOX, compare);
}

// Typed from 0072a250
pub fn recipe_highlight(e: &mut Engine, this: Ptr, tile: u32) -> bool {
    list_box_highlight(e, this, RECIPE_LIST_BOX, tile)
}

// Typed from 0072a2c0
pub fn recipe_get_highlight_target(e: &mut Engine, this: Ptr, direction: u32) -> u32 {
    list_box_get_highlight_target(e, this, RECIPE_LIST_BOX, direction)
}

// Typed from 0072a7c0
pub fn construct_component_list(e: &mut Engine, this: Ptr) -> Ptr {
    list_box_construct(e, this, COMPONENT_LIST_BOX)
}

// Typed from 0072a890
pub fn destroy_component_list(e: &mut Engine, this: Ptr) {
    list_box_destruct(e, this, COMPONENT_LIST_BOX);
}

// Typed from 0072aba0
pub fn recipe_component_remove_all(e: &mut Engine, this: Ptr) {
    list_box_remove_all(e, this, COMPONENT_LIST_BOX);
}

// Typed from 0072add0
pub fn recipe_component_sort(e: &mut Engine, this: Ptr, compare: u32) {
    list_box_sort(e, this, COMPONENT_LIST_BOX, compare);
}

// Typed from 0072ae00
pub fn recipe_component_highlight(e: &mut Engine, this: Ptr, tile: u32) -> bool {
    list_box_highlight(e, this, COMPONENT_LIST_BOX, tile)
}

// Typed from 0072ae70
pub fn recipe_component_get_highlight_target(e: &mut Engine, this: Ptr, direction: u32) -> u32 {
    list_box_get_highlight_target(e, this, COMPONENT_LIST_BOX, direction)
}

// Typed from 0072b210
pub fn construct_condition_list(e: &mut Engine, this: Ptr) -> Ptr {
    list_box_construct(e, this, CONDITION_LIST_BOX)
}

// Typed from 0072b2e0
pub fn destroy_condition_list(e: &mut Engine, this: Ptr) {
    list_box_destruct(e, this, CONDITION_LIST_BOX);
}

// Typed from 0072b350
pub fn condition_item_remove_all(e: &mut Engine, this: Ptr) {
    list_box_remove_all(e, this, CONDITION_LIST_BOX);
}

// Typed from 0072b580
pub fn condition_item_sort(e: &mut Engine, this: Ptr, compare: u32) {
    list_box_sort(e, this, CONDITION_LIST_BOX, compare);
}

// Typed from 0072b5b0
pub fn condition_item_highlight(e: &mut Engine, this: Ptr, tile: u32) -> bool {
    list_box_highlight(e, this, CONDITION_LIST_BOX, tile)
}

// Typed from 0072b620
pub fn condition_item_get_highlight_target(e: &mut Engine, this: Ptr, direction: u32) -> u32 {
    list_box_get_highlight_target(e, this, CONDITION_LIST_BOX, direction)
}

// Typed from 0072b9c0
pub fn recipe_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    list_box_deleting_destructor(e, this, flags, |e, list| {
        typed_call!(super::FAMILY, 0x0072_9a70, destroy_recipe_list(e, list))
    })
}

// Typed from 0072b9f0
pub fn recipe_component_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    list_box_deleting_destructor(e, this, flags, |e, list| {
        typed_call!(super::FAMILY, 0x0072_a890, destroy_component_list(e, list))
    })
}

// Typed from 0072ba20
pub fn condition_item_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    list_box_deleting_destructor(e, this, flags, |e, list| {
        typed_call!(super::FAMILY, 0x0072_b2e0, destroy_condition_list(e, list))
    })
}

// Typed from 0072bab0
pub fn recipe_count_unfiltered(e: &mut Engine, this: Ptr) -> i32 {
    list_box_num_unfiltered(e, this, RECIPE_LIST_BOX)
}

// Typed from 0072bb60
pub fn recipe_synchronize(e: &mut Engine, this: Ptr) {
    list_box_synchronize(e, this, RECIPE_LIST_BOX);
}

// Typed from 0072bc30
pub fn recipe_is_enabled(e: &mut Engine, this: Ptr) -> bool {
    list_box_is_enabled(e, this, RECIPE_LIST_BOX)
}

// Typed from 0072bce0
pub fn recipe_update_highlight_box_pos(e: &mut Engine, this: Ptr) {
    list_box_update_highlight_box_pos(e, this, RECIPE_LIST_BOX);
}

// Typed from 0072c000
pub fn recipe_set_total_list_height(e: &mut Engine, this: Ptr) {
    list_box_set_total_list_height(e, this, RECIPE_LIST_BOX);
}

// Typed from 0072c130
pub fn recipe_component_synchronize(e: &mut Engine, this: Ptr) {
    list_box_synchronize(e, this, COMPONENT_LIST_BOX);
}

// Typed from 0072c200
pub fn recipe_component_is_enabled(e: &mut Engine, this: Ptr) -> bool {
    list_box_is_enabled(e, this, COMPONENT_LIST_BOX)
}

// Typed from 0072c2b0
pub fn recipe_component_update_highlight_box_pos(e: &mut Engine, this: Ptr) {
    list_box_update_highlight_box_pos(e, this, COMPONENT_LIST_BOX);
}

// Typed from 0072c5d0
pub fn recipe_component_set_total_list_height(e: &mut Engine, this: Ptr) {
    list_box_set_total_list_height(e, this, COMPONENT_LIST_BOX);
}

// Typed from 0072c700
pub fn condition_item_synchronize(e: &mut Engine, this: Ptr) {
    list_box_synchronize(e, this, CONDITION_LIST_BOX);
}

// Typed from 0072c7d0
pub fn condition_item_is_enabled(e: &mut Engine, this: Ptr) -> bool {
    list_box_is_enabled(e, this, CONDITION_LIST_BOX)
}

// Typed from 0072c880
pub fn condition_item_update_highlight_box_pos(e: &mut Engine, this: Ptr) {
    list_box_update_highlight_box_pos(e, this, CONDITION_LIST_BOX);
}

// Typed from 0072cba0
pub fn condition_item_set_total_list_height(e: &mut Engine, this: Ptr) {
    list_box_set_total_list_height(e, this, CONDITION_LIST_BOX);
}

// Typed from 0072ccd0
pub fn recipe_component_num_unfiltered(e: &mut Engine, this: Ptr) -> i32 {
    list_box_num_unfiltered(e, this, COMPONENT_LIST_BOX)
}

// Typed from 0072cd80
pub fn condition_item_num_unfiltered(e: &mut Engine, this: Ptr) -> i32 {
    list_box_num_unfiltered(e, this, CONDITION_LIST_BOX)
}

// Typed from 007d74f0
pub fn option_set_enabled(e: &mut Engine, this: Ptr, enabled: u8) {
    set_enabled(e, this, OPTION_SET_ENABLED_TRAIT, enabled);
}

// Typed from 007d7580
pub fn option_is_enabled(e: &mut Engine, this: Ptr) -> bool {
    choice_enabled(e, this, OPTION_IS_ENABLED_TRAIT)
}

// Typed from 007d7670
pub fn option_highlight(e: &mut Engine, this: Ptr, tile: Ptr) -> bool {
    highlight_choice(
        e,
        this,
        tile,
        |e, list| typed_call!(super::FAMILY, 0x007d_7580, option_is_enabled(e, list)),
        |e, list| {
            typed_call!(
                super::FAMILY,
                0x007d_9140,
                option_update_highlight_box_pos(e, list)
            )
        },
    )
}

// Typed from 007d76e0
pub fn option_get_highlight_target(e: &mut Engine, this: Ptr, direction: u32) -> u32 {
    choice_highlight_target(e, this, direction, |e, list| {
        typed_call!(super::FAMILY, 0x007d_7580, option_is_enabled(e, list))
    })
}

// Typed from 007d7b50
pub fn option_deselect_all(e: &mut Engine, this: Ptr, skip_filtered: u8) {
    deselect_all(e, this, skip_filtered, |e, list, selected| {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_8fe0,
            crate::interface::operations::startmenu_test_3(
                e,
                crate::word_as(list),
                crate::word_as(selected)
            )
        );
    });
}

// Typed from 007d7bd0
pub fn int_set_enabled(e: &mut Engine, this: Ptr, enabled: u8) {
    set_enabled(e, this, DOWNLOADS_SET_ENABLED_TRAIT, enabled);
}

// Typed from 007d8700
pub fn file_entry_count_unfiltered(e: &mut Engine, this: Ptr) -> i32 {
    choice_count(e, this, FILE_ENTRY_NUM_UNFILTERED_TRAIT)
}

// Typed from 007d8810
pub fn file_entry_set_enabled(e: &mut Engine, this: Ptr, enabled: u8) {
    set_enabled(e, this, FILE_ENTRY_SET_ENABLED_TRAIT, enabled);
}

// Typed from 007d88a0
pub fn file_entry_is_enabled(e: &mut Engine, this: Ptr) -> bool {
    choice_enabled(e, this, FILE_ENTRY_IS_ENABLED_TRAIT)
}

// Typed from 007d8950
pub fn file_entry_highlight(e: &mut Engine, this: Ptr, tile: Ptr) -> bool {
    highlight_choice(
        e,
        this,
        tile,
        |e, list| typed_call!(super::FAMILY, 0x007d_88a0, file_entry_is_enabled(e, list)),
        |e, list| {
            typed_call!(
                super::FAMILY,
                0x007d_97a0,
                file_entry_update_highlight_box_pos(e, list)
            )
        },
    )
}

// Typed from 007d89c0
pub fn file_entry_get_highlight_target(e: &mut Engine, this: Ptr, direction: u32) -> u32 {
    choice_highlight_target(e, this, direction, |e, list| {
        typed_call!(super::FAMILY, 0x007d_88a0, file_entry_is_enabled(e, list))
    })
}

// Typed from 007d8da0
pub fn file_entry_deselect_all(e: &mut Engine, this: Ptr, skip_filtered: u8) {
    deselect_all(e, this, skip_filtered, |e, list, selected| {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_8d80,
            crate::interface::operations::startmenu_test_2(
                e,
                crate::word_as(list),
                crate::word_as(selected)
            )
        );
    });
}

// Typed from 007d9000
pub fn select_option(e: &mut Engine, this: Ptr, tile: Ptr, mode: u32) -> bool {
    select_choice(
        e,
        this,
        tile,
        mode,
        (
            |e, list| typed_call!(super::FAMILY, 0x007d_7580, option_is_enabled(e, list)),
            OPTION_SELECT_TRAIT,
        ),
    )
}

// Typed from 007d9660
pub fn select_file_entry(e: &mut Engine, this: Ptr, tile: Ptr, mode: u32) -> bool {
    select_choice(
        e,
        this,
        tile,
        mode,
        (
            |e, list| typed_call!(super::FAMILY, 0x007d_88a0, file_entry_is_enabled(e, list)),
            FILE_ENTRY_SELECT_TRAIT,
        ),
    )
}

// Typed from 007d9ee0
pub fn option_num_unfiltered(e: &mut Engine, this: Ptr) -> i32 {
    choice_count(e, this, OPTION_NUM_UNFILTERED_TRAIT)
}

// Typed from 007d9140
pub fn option_update_highlight_box_pos(e: &mut Engine, this: Ptr) {
    update_choice_highlight(
        e,
        this,
        (OPTION_HIGHLIGHT_Y_TRAIT, OPTION_SELECTED_HEIGHT_TRAIT),
    );
}

// Typed from 007d97a0
pub fn file_entry_update_highlight_box_pos(e: &mut Engine, this: Ptr) {
    update_choice_highlight(
        e,
        this,
        (
            FILE_ENTRY_HIGHLIGHT_Y_TRAIT,
            FILE_ENTRY_SELECTED_HEIGHT_TRAIT,
        ),
    );
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0072_99a0, construct_recipe_list(Ptr) -> Ptr),
        entry!(0x0072_9a70, destroy_recipe_list(Ptr)),
        entry!(0x0072_9d80, recipe_remove_all(Ptr)),
        entry!(0x0072_9fb0, recipe_sort(Ptr, u32)),
        entry!(0x0072_a250, recipe_highlight(Ptr, u32) -> bool),
        entry!(0x0072_a2c0, recipe_get_highlight_target(Ptr, u32) -> u32),
        entry!(0x0072_a7c0, construct_component_list(Ptr) -> Ptr),
        entry!(0x0072_a890, destroy_component_list(Ptr)),
        entry!(0x0072_aba0, recipe_component_remove_all(Ptr)),
        entry!(0x0072_add0, recipe_component_sort(Ptr, u32)),
        entry!(0x0072_ae00, recipe_component_highlight(Ptr, u32) -> bool),
        entry!(0x0072_ae70, recipe_component_get_highlight_target(Ptr, u32) -> u32),
        entry!(0x0072_b210, construct_condition_list(Ptr) -> Ptr),
        entry!(0x0072_b2e0, destroy_condition_list(Ptr)),
        entry!(0x0072_b350, condition_item_remove_all(Ptr)),
        entry!(0x0072_b580, condition_item_sort(Ptr, u32)),
        entry!(0x0072_b5b0, condition_item_highlight(Ptr, u32) -> bool),
        entry!(0x0072_b620, condition_item_get_highlight_target(Ptr, u32) -> u32),
        entry!(0x0072_b9c0, recipe_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0072_b9f0, recipe_component_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0072_ba20, condition_item_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0072_bab0, recipe_count_unfiltered(Ptr) -> i32),
        entry!(0x0072_bb60, recipe_synchronize(Ptr)),
        entry!(0x0072_bc30, recipe_is_enabled(Ptr) -> bool),
        entry!(0x0072_bce0, recipe_update_highlight_box_pos(Ptr)),
        entry!(0x0072_c000, recipe_set_total_list_height(Ptr)),
        entry!(0x0072_c130, recipe_component_synchronize(Ptr)),
        entry!(0x0072_c200, recipe_component_is_enabled(Ptr) -> bool),
        entry!(0x0072_c2b0, recipe_component_update_highlight_box_pos(Ptr)),
        entry!(0x0072_c5d0, recipe_component_set_total_list_height(Ptr)),
        entry!(0x0072_c700, condition_item_synchronize(Ptr)),
        entry!(0x0072_c7d0, condition_item_is_enabled(Ptr) -> bool),
        entry!(0x0072_c880, condition_item_update_highlight_box_pos(Ptr)),
        entry!(0x0072_cba0, condition_item_set_total_list_height(Ptr)),
        entry!(0x0072_ccd0, recipe_component_num_unfiltered(Ptr) -> i32),
        entry!(0x0072_cd80, condition_item_num_unfiltered(Ptr) -> i32),
        entry!(0x007d_74f0, option_set_enabled(Ptr, u8)),
        entry!(0x007d_7580, option_is_enabled(Ptr) -> bool),
        entry!(0x007d_7670, option_highlight(Ptr, Ptr) -> bool),
        entry!(0x007d_76e0, option_get_highlight_target(Ptr, u32) -> u32),
        entry!(0x007d_7b50, option_deselect_all(Ptr, u8)),
        entry!(0x007d_7bd0, int_set_enabled(Ptr, u8)),
        entry!(0x007d_8700, file_entry_count_unfiltered(Ptr) -> i32),
        entry!(0x007d_8810, file_entry_set_enabled(Ptr, u8)),
        entry!(0x007d_88a0, file_entry_is_enabled(Ptr) -> bool),
        entry!(0x007d_8950, file_entry_highlight(Ptr, Ptr) -> bool),
        entry!(0x007d_89c0, file_entry_get_highlight_target(Ptr, u32) -> u32),
        entry!(0x007d_8da0, file_entry_deselect_all(Ptr, u8)),
        entry!(0x007d_9000, select_option(Ptr, Ptr, u32) -> bool),
        entry!(0x007d_7aa0,option_selected(Ptr,Ptr)->bool),
        entry!(0x007d_87b0,file_visible_rows(Ptr)->i32),
        entry!(0x007d_8f10, option_synchronize(Ptr)),
        entry!(0x007d_9460, option_height(Ptr)),
        entry!(0x007d_9590, file_entry_synchronize(Ptr)),
        entry!(0x007d_9d50, file_entry_height(Ptr)),
        entry!(0x007d_7290, option_remove_all(Ptr)),
        entry!(0x007d_81f0, file_entry_remove_all(Ptr)),
        entry!(0x007d_8040,remove_file_tile(Ptr,u32)->bool),
        entry!(0x007d_80f0,remove_file_at(Ptr,u32,u8)->bool),
        entry!(0x007d_9ac0,remove_file_node(Ptr,u32,u32)->bool),
        entry!(0x007d_8450, filter_files(Ptr, u32)),
        entry!(0x007d_6ff0,option_add_item(Ptr,u32,u32,u32,u32)->Ptr),
        entry!(0x007d_7da0,file_entry_add_item(Ptr,u32,u32,u32,u32)->Ptr),
        entry!(0x007d_9140, option_update_highlight_box_pos(Ptr)),
        entry!(0x007d_9660, select_file_entry(Ptr, Ptr, u32) -> bool),
        entry!(0x007d_97a0, file_entry_update_highlight_box_pos(Ptr)),
        entry!(0x007d_9ee0, option_num_unfiltered(Ptr) -> i32),
    ]
}

// Typed from 007d7aa0
/// Resolve the selected trait even when the highlighted tile is absent.
pub fn option_selected(e: &mut Engine, _list: Ptr, tile: Ptr) -> bool {
    const SELECTED: StaticTrait = static_trait_of(0x011d_ac80, 1, 0x011d_ac7c, TRAIT_NAME_SELECTED);
    let id = static_trait(e, SELECTED);
    if id == 0 || tile.is_null() {
        return false;
    }
    tile_is_true(e, tile, id)
}

// Typed from 007d87b0
/// Read the save list's visible row limit with the guest's truncating conversion.
pub fn file_visible_rows(e: &mut Engine, list: Ptr) -> i32 {
    let container = Ptr::<()>::new(e.mem.u32(list.addr() + CONTAINER));
    if container.is_null() {
        return 0;
    }
    let id = user_trait(e, 0x0106_f860);
    let rows=typed_call!(crate::dispatch::FAMILY,0x00a0_11b0,crate::dispatch::tile::get_float(e,crate::word_as(container),crate::word_as(id));registers container,id).f64();
    super::low_dword_signed(x87_fistp64_chop(X87Ext::from(rows)))
}

/// Keep the original container and height across the count and trait callbacks.
fn start_scroll_steps(e: &mut Engine, list: Ptr, count: ListBoxCount) {
    let container = Ptr::<()>::new(e.mem.u32(list.addr() + CONTAINER));
    if container.is_null() {
        return;
    }
    let visible=to_float(typed_call!(crate::dispatch::FAMILY,0x00a0_11b0,crate::dispatch::tile::get_float(e,crate::word_as(container),crate::word_as(LIST_HEIGHT));registers container,LIST_HEIGHT).f64());
    let total = f64::from(e.mem.f32(list.addr() + TOTAL_HEIGHT));
    let zero: f64 = e.global(ZERO_DOUBLE);
    let visible = f64::from(visible);
    let mut steps = 1i32;
    if total > zero && visible > zero && visible < total {
        let n = crate::word_as::<u32>(count(e, list));
        let ratio = (x87_step(f64::from(n)) * (x87_step(total) - visible) / total).single();
        let bits = ratio.to_bits();
        let rounded=typed_call!(crate::cell_refs::FAMILY,0x004e_4430,crate::cell_refs::operations::teswater_query(e,crate::word_as(bits));registers bits).f32();
        let whole = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, f64::from(rounded))
        ))
        .i32();
        steps = e
            .call(0x0064_7b70, &args![whole.wrapping_add(1), 2i32])
            .i32();
        if steps > 1 {
            let delta = ((x87_step(total) - visible) / f64::from(steps - 1)).single();
            let id = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1860, crate::dispatch::text_traits::lookup(e, crate::word_as(SCROLL_DELTA_TEXT)); registers SCROLL_DELTA_TEXT).u32();
            typed_call!(crate::dispatch::FAMILY,0x00a0_12d0,crate::dispatch::tile::set_float(e,crate::word_as(container),crate::word_as(id),crate::word_as(delta),1u8);words container,id,delta,1u32);
        }
    }
    let bar = e.mem.u32(list.addr() + SCROLLBAR);
    if bar != 0 {
        let id = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1860, crate::dispatch::text_traits::lookup(e, crate::word_as(NUMBER_OF_ITEMS_TEXT)); registers NUMBER_OF_ITEMS_TEXT).u32();
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(bar),
                crate::word_as(id),
                crate::word_as(steps)
            )
        );
    }
}

// Typed from 007d8f10
pub fn option_synchronize(e: &mut Engine, list: Ptr) {
    renumber_visible(e, list);
    typed_call!(
        crate::interface::FAMILY,
        0x007d_9460,
        option_height(e, list)
    );
    typed_call!(
        crate::interface::FAMILY,
        0x007d_9140,
        option_update_highlight_box_pos(e, list)
    );
}

// Typed from 007d9460
pub fn option_height(e: &mut Engine, list: Ptr) {
    start_scroll_steps(e, list, |e, list| {
        typed_call!(
            crate::interface::FAMILY,
            0x007d_9ee0,
            option_num_unfiltered(e, list)
        )
    });
}

// Typed from 007d9590
pub fn file_entry_synchronize(e: &mut Engine, list: Ptr) {
    renumber_visible(e, list);
    typed_call!(
        crate::interface::FAMILY,
        0x007d_9d50,
        file_entry_height(e, list)
    );
    typed_call!(
        crate::interface::FAMILY,
        0x007d_97a0,
        file_entry_update_highlight_box_pos(e, list)
    );
}

// Typed from 007d9d50
pub fn file_entry_height(e: &mut Engine, list: Ptr) {
    start_scroll_steps(e, list, |e, list| {
        typed_call!(
            crate::interface::FAMILY,
            0x007d_8700,
            file_entry_count_unfiltered(e, list)
        )
    });
}

// Typed from 007d7290
pub fn option_remove_all(e: &mut Engine, list: Ptr) {
    clear_list_items(e, list);
    typed_call!(
        crate::interface::FAMILY,
        0x007d_9460,
        option_height(e, list)
    );
    e.mem.set_u32(list.addr() + HIGHLIGHT, 0);
    typed_call!(
        crate::interface::FAMILY,
        0x007d_9140,
        option_update_highlight_box_pos(e, list)
    );
}

// Typed from 007d81f0
pub fn file_entry_remove_all(e: &mut Engine, list: Ptr) {
    clear_list_items(e, list);
    typed_call!(
        crate::interface::FAMILY,
        0x007d_9d50,
        file_entry_height(e, list)
    );
    e.mem.set_u32(list.addr() + HIGHLIGHT, 0);
    typed_call!(
        crate::interface::FAMILY,
        0x007d_97a0,
        file_entry_update_highlight_box_pos(e, list)
    );
}
fn find_file_node(
    e: &mut Engine,
    list: Ptr,
    mut matches: impl FnMut(&mut Engine, u32, u32) -> bool,
) -> bool {
    if typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, list.byte_add(FIRST))
    ) {
        return false;
    }
    let mut node = list.addr() + FIRST;
    let mut previous = node;
    let mut index = 0u32;
    while node != 0 && !matches(e, node, index) {
        previous = node;
        node = node_next(e, node);
        index = index.wrapping_add(1);
    }
    typed_call!(
        crate::interface::FAMILY,
        0x007d_9ac0,
        remove_file_node(e, list, node, previous)
    )
}

// Typed from 007d8040
/// Locate the save row by tile identity.
pub fn remove_file_tile(e: &mut Engine, list: Ptr, tile: u32) -> bool {
    tile != 0 && find_file_node(e, list, |e, node, _| node_tile(e, node) == tile)
}

// Typed from 007d80f0
/// Select by physical position or by the displayed index after filtering.
pub fn remove_file_at(e: &mut Engine, list: Ptr, key: u32, position: u8) -> bool {
    find_file_node(e, list, |e, node, index| {
        if position != 0 {
            return key == index;
        }
        let tile = node_tile(e, node);
        tile_value(e, Ptr::new(tile), LIST_INDEX) == f64::from(key)
    })
}

fn set_next(e: &mut Engine, node: u32, next: u32) {
    typed_call!(
        crate::ai::FAMILY,
        0x006e_cd40,
        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(e, crate::word_as(node), next)
    );
}

// Typed from 007d9ac0
/// Transfer focus before destroying the row. The embedded head stays in the
/// list and inherits its successor's contents when the first row is removed.
pub fn remove_file_node(e: &mut Engine, list: Ptr, node: u32, previous: u32) -> bool {
    if node == 0 {
        return false;
    }
    let focus = list.addr() + HIGHLIGHT;
    if node_tile(e, node) == e.mem.u32(focus) {
        let selected = if node_next(e, node) != 0 {
            let next = node_next(e, node);
            node_tile(e, next)
        } else if previous != 0 && previous != node {
            node_tile(e, previous)
        } else {
            0
        };
        e.mem.set_u32(focus, selected);
        if selected != 0 {
            let manager = typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            );
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_5860,
                crate::interface::interface_manager::interface_manager_set_current_focus_target(
                    e,
                    crate::word_as(manager),
                    crate::word_as(selected),
                    crate::word_as(0xfc3u32),
                    crate::word_as(1u32)
                )
            );
        }
    }
    if e.mem.u32(list.addr() + CONTAINER) != 0 {
        let item = node_item(e, node);
        if e.mem.u8(item + ITEM_FILTERED) != 0 {
            let container = Ptr::<()>::new(e.mem.u32(list.addr() + CONTAINER));
            let id = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1860, crate::dispatch::text_traits::lookup(e, crate::word_as(NUM_FILTERED_TEXT)); registers NUM_FILTERED_TEXT).u32();
            let value = tile_value(e, container, id);
            let lowered = (x87_step(value) - e.global::<f64>(0x0101_2070)).single();
            let id = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1860, crate::dispatch::text_traits::lookup(e, crate::word_as(NUM_FILTERED_TEXT)); registers NUM_FILTERED_TEXT).u32();
            typed_call!(crate::dispatch::FAMILY,0x00a0_12d0,crate::dispatch::tile::set_float(e,crate::word_as(container),crate::word_as(id),lowered,1u8);words container,id,lowered,1u32);
        }
    }
    let tile = node_tile(e, node);
    if tile != 0 {
        e.vcall(tile, DELETE, &args![1u32]);
    }
    release_item(e, list, |e| node_item(e, node));
    let detached = if node == list.addr() + FIRST {
        let second = e.mem.u32(list.addr() + SECOND);
        if second != 0 {
            let tail = node_next(e, second);
            e.mem.set_u32(list.addr() + SECOND, tail);
            let entry = node_item(e, second);
            e.mem.set_u32(node, entry);
        } else {
            e.mem.set_u32(node, 0);
        }
        second
    } else {
        let next = node_next(e, node);
        set_next(e, previous, next);
        node
    };
    if detached != 0 {
        set_next(e, detached, 0);
        typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(detached), 1u32)
        );
    }
    if typed_call!(
        crate::interface::FAMILY,
        0x0072_42c0,
        crate::interface::menu_manager_p2::fn_007242c0(e, crate::word_as(list), 0u32)
    ) {
        typed_call!(
            crate::interface::FAMILY,
            0x007d_9590,
            file_entry_synchronize(e, list)
        );
    }
    true
}

// Typed from 007d8450
/// Reindex visible saves. If the selected save disappears, prefer the row
/// taking its index, then the last available row.
pub fn filter_files(e: &mut Engine, list: Ptr, predicate: u32) {
    let id = static_trait(
        e,
        static_trait_of(0x011d_ac90, 1, 0x011d_ac8c, NUM_FILTERED_TEXT),
    );
    let focus = list.addr() + HIGHLIGHT;
    let counter = list.addr() + NEXT_INDEX;
    e.mem.set_u16(counter, 0);
    e.mem.set_f32(list.addr() + TOTAL_HEIGHT, 0.);
    let mut target = -1;
    let mut hidden = 0i32;
    let mut node = list.addr() + FIRST;
    while node != 0 && node_item(e, node) != 0 {
        let skip = predicate != 0 && {
            let item = node_item(e, node);
            let value = e.mem.u32(item + 4);
            e.call(predicate, &args![value]).bool()
        };
        let item = node_item(e, node);
        e.mem.set_u8(item + ITEM_FILTERED, u8::from(skip));
        let current = node_item(e, node);
        if e.mem.u8(current + ITEM_FILTERED) != 0 {
            if node_tile(e, node) == e.mem.u32(focus) {
                let tile = node_tile(e, node);
                let value = tile_value(e, Ptr::new(tile), LIST_INDEX);
                target = float_to_int(e, value);
                e.mem.set_u32(focus, 0);
            }
            let tile = node_tile(e, node);
            set_int(e, Ptr::new(tile), LIST_INDEX, -1);
            hidden += 1;
        } else {
            if target >= 0 && target == i32::from(e.mem.u16(counter)) {
                let tile = node_tile(e, node);
                e.mem.set_u32(focus, tile);
            }
            let index = e.mem.u16(counter);
            e.mem.set_u16(counter, index.wrapping_add(1));
            let tile = node_tile(e, node);
            set_int(e, Ptr::new(tile), LIST_INDEX, i32::from(index));
            let tile = node_tile(e, node);
            typed_call!(
                crate::interface::FAMILY,
                0x0072_69d0,
                crate::interface::menu_selection::list_box_init_tile_position(
                    e,
                    crate::word_as(list),
                    crate::word_as(tile)
                )
            );
        }
        node = node_next(e, node);
    }
    let container = e.mem.u32(list.addr() + CONTAINER);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5c60,
        crate::interface::interface_manager::fn_00715c60(
            e,
            crate::word_as(container),
            crate::word_as(id),
            crate::word_as(hidden)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x007d_9d50,
        file_entry_height(e, list)
    );
    if e.mem.u32(focus) == 0 && target >= 0 {
        let tile = list_tile_at(e, list, target);
        e.mem.set_u32(focus, tile);
    }
    if e.mem.u32(focus) == 0 && target >= 0 {
        let last = typed_call!(
            crate::interface::FAMILY,
            0x007d_8ee0,
            crate::interface::components::startmenu_query(e, list)
        );
        e.mem.set_u32(focus, last);
    }
    typed_call!(
        crate::interface::FAMILY,
        0x007d_97a0,
        file_entry_update_highlight_box_pos(e, list)
    );
}
/// On the first row the container's height becomes an expression of the
/// rendered tile's height and the requested number of visible rows.
fn bind_row_height(e: &mut Engine, container: Ptr, tile: Ptr) {
    let id = user_trait(e, 0x0106_f860);
    let rows = tile_value(e, container, id);
    if above(rows, e.global::<f64>(ZERO_DOUBLE)) {
        let value = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0e90,
            crate::dispatch::tile::get_value_q(e, container, 0xfb0i32)
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_9200,
            crate::dispatch::tile::clear_actions(e, value)
        );
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_9130, crate::dispatch::tile_graph::add_reference_action(e, crate::word_as(value), crate::word_as(0x7d0u32), crate::word_as(tile), crate::word_as(LIST_HEIGHT)); words value, 0x7d0u32, tile, LIST_HEIGHT);
        let id = user_trait(e, 0x0106_f860);
        let amount = to_float(tile_value(e, container, id));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_9080, crate::dispatch::tile_graph::value_add_action(e, crate::word_as(value), crate::word_as(0x7d3u32), crate::word_as(amount)); words value, 0x7d3u32, amount);
        e.call(0x00a0_9410, &args![value, 0u32]);
    }
}

fn add_start_row(
    e: &mut Engine,
    list: Ptr,
    data: u32,
    text: u32,
    position: u32,
    template: u32,
    refresh: ListBoxMethod,
) -> Ptr {
    let container = Ptr::<()>::new(e.mem.u32(list.addr() + CONTAINER));
    if container.is_null() {
        return Ptr::NULL;
    }
    let fallback = e.mem.u32(list.addr() + TEMPLATE);
    let name = if template == 0 { fallback } else { template };
    if name == 0 {
        return Ptr::NULL;
    }
    let menu = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_3c90, crate::dispatch::tile_graph::get_menu(e, crate::word_as(container)); registers container).u32();
    let tile = e
        .call(0x00a1_ddb0, &args![menu, container, name, 0u32])
        .ptr::<()>();
    let id = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0f30,
        crate::dispatch::tile::get_value(e, tile, 0xfaai32)
    );
    if id.is_null() {
        set_int(e, tile, 0xfaa, -1);
    }
    if text != 0 {
        super::framed::component_set_string(e, tile, 0xfc4, text, true);
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 12u32)
    );
    let row = if block.is_null() {
        0
    } else {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), data);
            typed_call!(
                crate::interface::FAMILY,
                0x007a_62e0,
                crate::interface::map_menu::fn_007a62e0(e, block, tile.addr(), slot.addr())
            )
            .addr()
        })
    };
    let head = list.byte_add(FIRST);
    if position == 0 {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), row);
            typed_call!(
                crate::ai::FAMILY,
                0x0090_5820,
                crate::ai::actor_state::highprocess_update_operator_new(e, head, slot)
            );
        });
    } else {
        typed_call!(
            crate::magic::FAMILY,
            0x007a_7eb0,
            crate::magic::active_effect::bs_simple_list_active_effect_insert(
                e, head, row, position
            )
        );
    }
    if typed_call!(
        crate::interface::FAMILY,
        0x0072_42c0,
        crate::interface::menu_manager_p2::fn_007242c0(e, list, 0u32)
    ) {
        if position == 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0072_69d0,
                crate::interface::menu_selection::list_box_init_tile_position(
                    e,
                    crate::word_as(list),
                    tile
                )
            );
        }
        refresh(e, list);
    }
    if position == 0 {
        let index = e.mem.u16(list.addr() + NEXT_INDEX);
        e.mem
            .set_u16(list.addr() + NEXT_INDEX, index.wrapping_add(1));
        set_int(e, tile, LIST_INDEX, i32::from(index));
    }
    if typed_call!(
        crate::interface::FAMILY,
        0x0072_6c40,
        crate::interface::small_units::fn_00726c40(e, list)
    ) == 1
    {
        bind_row_height(e, container, tile);
    }
    tile
}

// Typed from 007d6ff0
pub fn option_add_item(
    e: &mut Engine,
    list: Ptr,
    data: u32,
    text: u32,
    position: u32,
    template: u32,
) -> Ptr {
    let refresh: ListBoxMethod = if position == 0 {
        |e, l| typed_call!(crate::interface::FAMILY, 0x007d_9460, option_height(e, l))
    } else {
        |e, l| {
            typed_call!(
                crate::interface::FAMILY,
                0x007d_8f10,
                option_synchronize(e, l)
            )
        }
    };
    add_start_row(e, list, data, text, position, template, refresh)
}

// Typed from 007d7da0
pub fn file_entry_add_item(
    e: &mut Engine,
    list: Ptr,
    data: u32,
    text: u32,
    position: u32,
    template: u32,
) -> Ptr {
    let refresh: ListBoxMethod = if position == 0 {
        |e, l| {
            typed_call!(
                crate::interface::FAMILY,
                0x007d_9d50,
                file_entry_height(e, l)
            )
        }
    } else {
        |e, l| {
            typed_call!(
                crate::interface::FAMILY,
                0x007d_9590,
                file_entry_synchronize(e, l)
            )
        }
    };
    add_start_row(e, list, data, text, position, template, refresh)
}
