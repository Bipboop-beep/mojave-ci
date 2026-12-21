//! The repair menu unit (the Xbox PDB's `fallout/interface/menus/repairmenu` source): the menu's
//! constructor and destructor, its class and tile attaching, the all-tiles check, the error
//! message, the leave and gamepad button, the reset and the entry set-up. The translation is
//! engine-fallout-interface's `repairmenu.rs`, which these functions replace at the same
//! addresses.
//!
//! **Native.** The menu singleton, the item being repaired, the four trait ids and the knob
//! index are read and written in place, as are the words at +0, +4 and +8 of an entry, a form's
//! type byte, a setting's text and float address, the menu constructor and the list node's item.
//!
//! **Floats.** The main thread's precision: plain `f32`; the x87 steps of the longer functions
//! go through engine-core's helpers in the exe's order.

use super::hotkeys_wheel::set_trait_from_int as set_int;
use super::interface_cpp::in_place;
use super::interface_cpp_p2::interface_play_menu_sound;
use super::item_mod_menu::get_float;
use super::item_mod_menu::set_float;
use super::lock_pick_menu::float_min;
use super::lock_pick_menu::setting_float as setting_value;
use super::{item_list_box, map_menu};
use crate::dispatch;
use engine_core::prelude::*;
use engine_core::typed_call;

/// `RepairMenu::pMe` (Xbox PDB static): the menu singleton.
const REPAIR_MENU: u32 = 0x011d_a75c;
/// The menu class number.
const REPAIR_MENU_CLASS: u32 = 0x40b;
/// `RepairMenu`'s vtable.
const REPAIR_MENU_VTABLE: u32 = 0x0107_5c5c;
/// The four trait ids the constructor looks up (`iUT_Title`, `iUT_Value`, `iUT_Enabled` and
/// `iUT_IsRepairItem`; which address is which is not confirmed).
const TITLE_TRAIT: u32 = 0x011d_a74c;
const VALUE_TRAIT: u32 = 0x011d_a754;
const ENABLED_TRAIT: u32 = 0x011d_a750;
const IS_REPAIR_ITEM_TRAIT: u32 = 0x011d_a748;
/// `RepairMenu::pBrokenItem` (Xbox PDB static): the `ItemChange` being repaired.
const BROKEN_ITEM: u32 = 0x011d_a760;
/// Offset of `lbRepairList` (Xbox PDB).
const REPAIR_LIST: u32 = 0x5c;
/// Tile traits.
const TRAIT_0XFA9: i32 = 0xfa9;

/// The print function the menu reports a missing tile with (cdecl).
const PRINT_MESSAGE: u32 = 0x005b_5e40;
/// Reads a float trait of a tile (`this`, trait; result in ST0).
const GET_FLOAT_TRAIT: u32 = 0x00a0_11b0;
/// The menu file name, the missing-tile message and the list template.
const MENU_FILE: u32 = 0x0107_5d14;
const MISSING_TILE_MESSAGE: u32 = 0x0107_5cc0;
const ITEM_TEMPLATE_NAME: u32 = 0x0107_5ca4;
/// The `double` stacking types the depth is set for.
const STACKING_TYPE_ONE: u32 = 0x0107_04f0;
const STACKING_TYPE_TWO: u32 = 0x0107_04e8;
const TRAIT_STACKING_TYPE: i32 = 0xfa7;
const TRAIT_DEPTH: i32 = 0xfad;

const PLAYER: u32 = 0x011d_ea3c;
const GET_CLAMPED_ACTOR_VALUE: u32 = 0x0066_ef20;
/// The `double`s `0.0`, `0.6`, `100.0` and `255.0`.
const ZERO_DOUBLE: u32 = 0x0101_2060;
const SIX_TENTHS_DOUBLE: u32 = 0x0102_90b8;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
const TWO_FIFTY_FIVE_DOUBLE: u32 = 0x0101_e568;

/// The `float`s the error message's fade control is given: `255.0`, `64.0`, `2.0`.
const FULL_ALPHA_FLOAT: u32 = 0x0102_3cd8;
const SIXTY_FOUR_FLOAT: u32 = 0x0101_e6ec;
const TWO_FLOAT: u32 = 0x0101_62c0;

// Callees and data of the clicked, repaired and entered menu.
const PLAY_MENU_SOUND: u32 = 0x0071_7280;
/// The audio object (`BSAudio::GetInstance`), the sound lookup and play.
const AUDIO_OBJECT: u32 = 0x011f_6d98;
const GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
const HAS_MOD_EFFECT_ACTIVE: u32 = 0x004b_da70;
const WEAPON_GET_FORM_HEALTH: u32 = 0x004b_cf00;
const GET_OBJECT_IN_LIST: u32 = 0x004b_fba0;
const EXTRA_COMPARE_FOR_CONTAINER: u32 = 0x0041_26c0;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_BOUND_OBJECT: u32 = 0x0118_3108;
const TYPE_TES_OBJECT_WEAP: u32 = 0x0118_3998;
const FORMAT: u32 = 0x0040_6d00;
const CALC_WEAPON_DAMAGE_FOR_DISPLAY: u32 = 0x0064_50f0;
const ROUND_FLOAT: u32 = 0x004b_d510;
const CALC_ARMOR_RATING: u32 = 0x0064_6360;
const KNOB_INDEX: u32 = 0x011d_a7d8;
const GET_REPAIR_ITEM_GROUP: u32 = 0x004d_4bd0;
const VALUE_CALCULATE: u32 = 0x00a0_9410;
const TILE_GET_CHILD_BY_NAME: u32 = 0x00a0_3da0;
const ENGLISH_TEXT: u32 = 0x0101_8348;
const HEADLINE_TITLE_TEXT: u32 = 0x0107_5d48;
const LANGUAGE_SETTING: u32 = 0x011c_3cb4;
const HEADLINE_SETTING: u32 = 0x011d_4378;
const CONDITION_TITLE_SETTING: u32 = 0x011d_4030;
const VALUE_TITLE_SETTING: u32 = 0x011d_4da4;
const VALUE_CAPTION_SETTING: u32 = 0x011d_29f4;
/// Formats and texts.
const PERCENT_TEXT: u32 = 0x0101_2320;
const PERCENT_FORMAT: u32 = 0x0107_34b0;
const DASHES_TEXT: u32 = 0x0104_7008;
const LINE_ALPHA_TEXT: u32 = 0x0107_27cc;
const REPAIR_SOUND_TEXT: u32 = 0x0107_5d38;
/// The doubles and floats.
const NINETY_NINE_DOUBLE: u32 = 0x0107_5d30;
const HALF_DOUBLE: u32 = 0x0101_1588;
const TEN_DOUBLE: u32 = 0x0102_0758;
const FIFTY_FLOAT: u32 = 0x0101_b268;
const SEVENTY_FIVE_FLOAT: u32 = 0x0102_f0f8;
const HALF_ALPHA_FLOAT: u32 = 0x0101_e704;
/// The menu settings the entered line reads.
const WEAPON_DAMAGE_TITLE: u32 = 0x011d_2c7c;
const DAMAGE_RATING_TITLE: u32 = 0x011d_396c;
const ARMOR_RATING_TITLE: u32 = 0x011d_20c4;
const ITEM_GOOD_SHAPE_TEXT: u32 = 0x011d_3dcc;
const ITEM_BAD_SHAPE_TEXT: u32 = 0x011d_1f2c;
const CANNOT_REPAIR_ITSELF_TEXT: u32 = 0x011d_270c;
const REPAIR_COST_TOO_HIGH_FORMAT: u32 = 0x011d_4ee8;
const REPAIR_CONDITION_LIMIT: u32 = 0x011d_018c;
const REPAIR_COST_FORMAT: u32 = 0x011d_2b20;
const KNOB_STEP_SETTING: u32 = 0x011d_b2f0;
const KNOB_SPEED_SETTING: u32 = 0x011d_b358;

fn me(e: &Engine) -> u32 {
    e.global::<u32>(REPAIR_MENU)
}

/// The tile word at `offset` of the open menu.
pub(crate) fn menu_tile(e: &Engine, offset: u32) -> u32 {
    e.mem.u32(me(e).wrapping_add(offset))
}

// Typed from 007b5400
pub fn repair_menu_repair_menu(e: &mut Engine, this: Ptr) -> Ptr {
    super::menu_manager::menu_base(e, this.addr());
    e.mem.set_u32(this.addr(), REPAIR_MENU_VTABLE);
    typed_call!(
        crate::interface::FAMILY,
        0x0073_0810,
        crate::interface::barter_menu::list_box_item_change_list_box(
            e,
            crate::word_as(this.byte_add(REPAIR_LIST))
        )
    );
    for (name, slot) in [
        (0x0106_ed20u32, TITLE_TRAIT),
        (0x0106_ed18, VALUE_TRAIT),
        (0x0107_0244, ENABLED_TRAIT),
        (0x0107_5c44, IS_REPAIR_ITEM_TRAIT),
    ] {
        let id = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(name))
            )
            .to_ne_bytes(),
        );
        e.set_global(slot, id);
    }
    this
}

// Typed from 007b54b0
/// `RepairMenu::GetClass` (Xbox PDB): the class number `0x40b`.
pub fn repair_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    REPAIR_MENU_CLASS
}

// Typed from 007b54c0
pub fn repair_menu_attach_tile_by_id(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    if (0..0xd).contains(&id) {
        e.mem.set_u32(this.addr() + 0x28 + 4 * id as u32, tile);
    }
}

// Typed from 007b54f0
pub fn repair_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x007b_5770, fn_007b5770(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 007b5720
/// The menu class number `0x40b`, without an object (no `this`).
pub fn fn_007b5720(_e: &mut Engine) -> u32 {
    REPAIR_MENU_CLASS
}

// Typed from 007b5730
/// Whether all thirteen tiles of `pTiles` are set.
pub fn fn_007b5730(e: &mut Engine, this: Ptr) -> bool {
    (0..0xd).all(|i| e.mem.u32(this.addr() + 0x28 + 4 * i) != 0)
}

// Typed from 007b5770
pub fn fn_007b5770(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), REPAIR_MENU_VTABLE);
    let tile = e.mem.u32(this.addr().wrapping_add(0x48));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7dc0,
        crate::dispatch::tile_graph::remove_fade_control(
            e,
            crate::word_as(tile),
            crate::word_as(TRAIT_0XFA9)
        )
    );
    e.set_global(REPAIR_MENU, 0u32);
    typed_call!(
        crate::interface::FAMILY,
        0x0073_08e0,
        crate::interface::barter_menu::fn_007308e0(e, crate::word_as(this.byte_add(REPAIR_LIST)))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c520,
        crate::dispatch::menu_lifetime::destroy(e, crate::word_as(this))
    );
}

// Typed from 007b5520
/// `RepairMenu::Create` (Xbox PDB, cdecl, no arguments): deletes an open menu of the class,
/// reads the menu file and takes its menu as `pMe`. For a menu of this class: attaches the tile,
/// marks it rendered, checks all thirteen tiles (else prints a message and answers 0), sets the
/// depth for the two stacking types, sets up the repair list on the tile at +0x2c, calls
/// `007a1930(list, 0)`, pokes 1.0 into the trait of the tiles at +0x3c and +0x50 and prepares the
/// menu for showing (flag 1). Returns the root tile. A menu of another class is deleted (when it
/// has a tile) and the result is 0.
pub fn repair_menu_create(e: &mut Engine) -> u32 {
    let interface = in_place::manager(e);
    let class = typed_call!(super::FAMILY, 0x007b_5720, fn_007b5720(e));
    let old = in_place::menu_by_class(e, class as i32);
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    let reader = in_place::menus_root(e, interface);
    let root = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1b00,
        crate::dispatch::tile_graph::read_file(
            e,
            crate::word_as(reader),
            crate::word_as(MENU_FILE)
        )
    )
    .addr();
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(root))
    )
    .addr();
    e.set_global(REPAIR_MENU, menu);
    if me(e) != 0 {
        let class = e.vcall(me(e), 0x34, &args![]).u32();
        if class == typed_call!(super::FAMILY, 0x007b_5720, fn_007b5720(e)) {
            return finish_create(e, root);
        }
    }
    if me(e) != 0 && e.mem.u32(me(e).wrapping_add(4)) != 0 {
        let menu = me(e);
        e.vcall(menu, 0, &args![1u32]);
    }
    0
}

/// The part of [`repair_menu_create`] after the menu of the class was read.
fn finish_create(e: &mut Engine, root: u32) -> u32 {
    let menu = me(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc70,
        crate::dispatch::menu_archive::set_tile(
            e,
            crate::word_as(menu),
            crate::word_as(root),
            crate::word_as(0u32)
        );
        words menu, root, 0u32
    );
    let menu = me(e);
    typed_call!(
        crate::save::FAMILY,
        0x0086_7a20,
        crate::save::calendar::fn_00867a20(e, crate::word_as(menu))
    );
    if !typed_call!(super::FAMILY, 0x007b_5730, fn_007b5730(e, Ptr::new(me(e)))) {
        e.call(PRINT_MESSAGE, &args![MISSING_TILE_MESSAGE]);
        return 0;
    }
    let kind = e
        .call(GET_FLOAT_TRAIT, &args![root, TRAIT_STACKING_TYPE])
        .f64();
    let matches = kind == e.global::<f64>(STACKING_TYPE_ONE) || {
        let again = e
            .call(GET_FLOAT_TRAIT, &args![root, TRAIT_STACKING_TYPE])
            .f64();
        again == e.global::<f64>(STACKING_TYPE_TWO)
    };
    if matches {
        let depth = f64::from(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1530,
            crate::dispatch::tile_graph::get_maximum_depth(e)
        ));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(root),
                crate::word_as(TRAIT_DEPTH),
                crate::word_as(x87_store32(depth)),
                crate::word_as(true)
            )
        );
    }
    let container = e.mem.u32(me(e).wrapping_add(0x2c));
    let list = me(e).wrapping_add(REPAIR_LIST);
    typed_call!(
        crate::interface::FAMILY,
        0x0075_a0d0,
        crate::interface::methods::list_box_unsigned_int_initialize(
            e,
            crate::word_as(list),
            crate::word_as(container),
            crate::word_as(ITEM_TEMPLATE_NAME)
        )
    );
    let list = me(e).wrapping_add(REPAIR_LIST);
    typed_call!(
        crate::interface::FAMILY,
        0x007a_1930,
        crate::interface::map_menu::fn_007a1930(e, crate::word_as(list), 0u8)
    );
    for offset in [0x3cu32, 0x50] {
        let trait_id = e.global::<u32>(VALUE_TRAIT);
        let tile = e.mem.u32(me(e).wrapping_add(offset));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1290,
            crate::dispatch::tile::poke(e, crate::word_as(tile), crate::word_as(trait_id), 1.0f32)
        );
    }
    let menu = me(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc20,
        crate::dispatch::menu_archive::prepare_visibility(
            e,
            crate::word_as(menu),
            crate::word_as(1u32)
        );
        words menu, 1u32
    );
    root
}

// Typed from 007b6970
pub fn repair_menu_show_error_message(e: &mut Engine, this: Ptr, text: u32) {
    let base = this.addr();
    let tile = e.mem.u32(base + 0x48);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile),
            crate::word_as(0xfc4u32),
            crate::word_as(text),
            1u8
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
            crate::word_as(0u32)
        )
    );
    let tile = e.mem.u32(base + 0x48);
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
    let tile = e.mem.u32(base + 0x48);
    if !engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7ed0,
        crate::dispatch::tile_graph::has_fade_control(
            e,
            crate::word_as(tile),
            crate::word_as(0xfa9u32)
        )
    ) {
        let full = x87_quiet_bits(e.global::<u32>(FULL_ALPHA_FLOAT));
        let low = x87_quiet_bits(e.global::<u32>(SIXTY_FOUR_FLOAT));
        let period = x87_quiet_bits(e.global::<u32>(TWO_FLOAT));
        let tile = e.mem.u32(base + 0x48);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7c60,
            crate::dispatch::tile_graph::add_fade_control(
                e,
                crate::word_as(tile),
                crate::word_as(0xfa9u32),
                crate::word_as(full),
                crate::word_as(low),
                crate::word_as(period),
                crate::word_as(1u32)
            )
        );
    }
}

// Typed from 007b6a00
pub fn repair_menu_do_leave(e: &mut Engine, this: Ptr, id: i32, _tile: u32) {
    if id != 0xe {
        return;
    }
    let base = this.addr();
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
    if engine_core::abi::RetVal::into_ret(typed_call!(
        crate::interface::FAMILY,
        0x0071_ae60,
        crate::interface::item_list_box::list_box_num_unfiltered(
            e,
            crate::word_as(base + REPAIR_LIST)
        )
    ))
    .u32()
        > 1
    {
        let tile = e.mem.u32(base + 0x48);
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

// Typed from 007b6a50
pub fn repair_menu_do_gamepad_up_event(
    e: &mut Engine,
    this: Ptr,
    code: u32,
    _unused_2: u32,
) -> bool {
    if code == 6 || code == 0xa {
        typed_call!(super::FAMILY, 0x0070_6f30, interface_play_menu_sound(e, 3));
        e.vcall(this.addr(), 0xc, &args![0xcu32, 0u32]);
    }
    false
}

// Typed from 007b6fb0
pub fn repair_menu_reset_menu(e: &mut Engine) {
    let list = me(e) + REPAIR_LIST;
    e.vcall(list, 0x1c, &args![]);
    e.set_global(BROKEN_ITEM, 0u32);
    let menu = me(e);
    e.vcall(menu, 0x14, &args![0xeu32, 0u32]);
    let tile = menu_tile(e, 0x48);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7dc0,
        crate::dispatch::tile_graph::remove_fade_control(
            e,
            crate::word_as(tile),
            crate::word_as(TRAIT_0XFA9)
        )
    );
    let tile = menu_tile(e, 0x48);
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

// Typed from 007b57f0
pub fn repair_menu_init_func(e: &mut Engine, tile: u32, item: u32) {
    if tile == 0 || item == 0 {
        return;
    }
    let health = x87_store32(f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_cdb0,
        crate::forms::component_queries::item_change_get_item_health(
            e,
            crate::word_as(item),
            crate::word_as(1u32)
        )
    )));
    set_int(e, tile, 0xfaa, 0xe);
    let index = f64::from(get_float(e, tile, 0xfac));
    let zero: f64 = e.global(ZERO_DOUBLE);
    // `FCOMP double 0.0; TEST AH,1; JNZ`: hidden when below `0.0` or NaN.
    let shown = !matches!(
        index.partial_cmp(&zero),
        Some(std::cmp::Ordering::Less) | None
    );
    set_int(e, tile, 0xfa3, i32::from(shown));
    let factor: f64 = e.global(SIX_TENTHS_DOUBLE);
    let bar = x87_store32(x87_mul(x87_m32(health), factor));
    let child = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3eb0,
        crate::dispatch::tile_graph::get_child_by_id(
            e,
            crate::word_as(tile),
            crate::word_as(0xfu32)
        )
    )
    .addr();
    set_float(e, child, 0xfb1, x87_quiet_bits(bar));
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_ddd0,
        crate::forms::record_streams::item_change_get_worn(
            e,
            crate::word_as(item),
            crate::word_as(0u32)
        )
    ) {
        // `00559450` and `006317a0` (in place): the tile list's head node, then its item.
        let node = e.mem.u32(tile.wrapping_add(4));
        let worn = e.mem.u32(node.wrapping_add(8));
        set_int(e, worn, 0xfa3, 1);
    }
    let broken = broken(e);
    let broken_health = x87_store32(f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_cdb0,
        crate::forms::component_queries::item_change_get_item_health(
            e,
            crate::word_as(broken),
            crate::word_as(1u32)
        )
    )));
    // `0x7B58DB` (JIP LN NVSE's `SetRepairListValuesHook`, O2, with `bEnableFO3Repair`): JIP's
    // repair amount from the two healths replaces the condition below (to `0x7B592A`). One load
    // while off.
    let jip = if e.jip_patches() & engine_core::extend::jip_patches::ENABLE_FO3_REPAIR != 0 {
        e.site(0x007b_58db, &[health, broken_health])
    } else {
        None
    };
    let limited = match jip {
        Some(bits) => f64::from(f32::from_bits(bits)),
        None => repaired_limit(e, health, broken_health),
    };
    set_float(e, tile, 0x1004, x87_store32(limited));
}

/// The menu singleton.
fn broken(e: &Engine) -> u32 {
    e.global::<u32>(BROKEN_ITEM)
}

/// [`repair_menu_init_func`]'s condition the broken item (health `broken_health`) would reach
/// repaired with an item of health `health`: `GetRepairedCondition / 100`, at most 1.
fn repaired_limit(e: &mut Engine, health: u32, broken_health: u32) -> f64 {
    let fraction = e.with_stack(4, |e, extra| {
        e.mem.set_u32(extra.addr(), 0xffff_ffff);
        let player = e.global::<u32>(PLAYER);
        let skill = e
            .call(GET_CLAMPED_ACTOR_VALUE, &args![player + 0xa4, 0x27u32])
            .u32();
        let condition = f64::from(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_8090,
            crate::forms::forms_016::game_play_formulas_get_repaired_condition(
                e,
                crate::word_as(skill),
                crate::word_as(broken_health),
                crate::word_as(health),
                crate::word_as(extra)
            )
        ));
        let hundred: f64 = e.global(HUNDRED_DOUBLE);
        x87_store32(x87_div(condition, hundred))
    });
    // `0040ebd0` (in place): the smaller of the two floats, 1.0 as its bits.
    float_min(fraction, 1.0f32.to_bits())
}

/// [`fn_007b5950`]'s "below full alpha": the alpha (`0xfa9`) of the item's tile below `255.0`
/// (`FCOMP; TEST AH,5; JP`: ordered).
fn below_full_alpha(e: &mut Engine, tile: u32) -> bool {
    // `007b5370` (in place): the slot `[tile + 4 + 4] + 8`.
    let slot = e.mem.u32(tile.wrapping_add(8)).wrapping_add(8);
    let item_tile = e.mem.u32(slot);
    let alpha = f64::from(get_float(e, item_tile, 0xfa9));
    alpha < e.global::<f64>(TWO_FIFTY_FIVE_DOUBLE)
}

/// The health order of two `ItemChange`s as the compare functions read it: 1 when the second's
/// health is above the first's, -1 when below, 0 otherwise (or unordered).
fn health_order(e: &mut Engine, first: u32, second: u32, flag: u32) -> i32 {
    let a = {
        let word_0 = first;
        let word_1 = flag;
        f64::from(
            engine_core::typed_call!(crate::forms::FAMILY, 0x004b_cdb0, crate::forms::component_queries::item_change_get_item_health(e, crate::word_as(word_0), crate::word_as(word_1)); words word_0, word_1),
        )
    };
    let b = {
        let word_0 = second;
        let word_1 = flag;
        f64::from(
            engine_core::typed_call!(crate::forms::FAMILY, 0x004b_cdb0, crate::forms::component_queries::item_change_get_item_health(e, crate::word_as(word_0), crate::word_as(word_1)); words word_0, word_1),
        )
    };
    if b > a {
        return 1;
    }
    let a = {
        let word_0 = first;
        let word_1 = flag;
        f64::from(
            engine_core::typed_call!(crate::forms::FAMILY, 0x004b_cdb0, crate::forms::component_queries::item_change_get_item_health(e, crate::word_as(word_0), crate::word_as(word_1)); words word_0, word_1),
        )
    };
    let b = {
        let word_0 = second;
        let word_1 = flag;
        f64::from(
            engine_core::typed_call!(crate::forms::FAMILY, 0x004b_cdb0, crate::forms::component_queries::item_change_get_item_health(e, crate::word_as(word_0), crate::word_as(word_1)); words word_0, word_1),
        )
    };
    if b < a {
        -1
    } else {
        0
    }
}

// Typed from 007b5950
/// Unnamed (`cdecl`: two list items; the repair list's sort order): items whose tile has
/// `iUT_IsRepairItem`-like trait set come first, then items at full alpha; then by health
/// (higher first, the order reversed when both are below full alpha); then worn items first.
pub fn fn_007b5950(e: &mut Engine, first: u32, second: u32) -> i32 {
    let trait_id = e.global::<u32>(IS_REPAIR_ITEM_TRAIT);
    let first_tile = e.mem.u32(first);
    let first_set = set_true(e, first_tile, trait_id);
    let trait_id = e.global::<u32>(IS_REPAIR_ITEM_TRAIT);
    let second_tile = e.mem.u32(second);
    let second_set = set_true(e, second_tile, trait_id);
    let first_tile = e.mem.u32(first);
    let first_dim = below_full_alpha(e, first_tile);
    let second_tile = e.mem.u32(second);
    let second_dim = below_full_alpha(e, second_tile);
    if first_set && !second_set {
        return -1;
    }
    if !first_set && second_set {
        return 1;
    }
    if first_dim && !second_dim {
        return 1;
    }
    if !first_dim && second_dim {
        return -1;
    }
    let first_item = e.mem.u32(first + 4);
    let second_item = e.mem.u32(second + 4);
    let mut order = health_order(e, first_item, second_item, 1);
    if first_dim && second_dim {
        order = order.wrapping_neg();
    }
    if order == 0 {
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_ddd0,
            crate::forms::record_streams::item_change_get_worn(
                e,
                crate::word_as(first_item),
                crate::word_as(0u32)
            )
        ) {
            order = -1;
        } else if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_ddd0,
            crate::forms::record_streams::item_change_get_worn(
                e,
                crate::word_as(second_item),
                crate::word_as(0u32)
            )
        ) {
            order = 1;
        }
    }
    order
}

/// `Tile::IsTrue` (the dispatch family's).
fn set_true(e: &mut Engine, tile: u32, trait_id: u32) -> bool {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_1230,
        dispatch::tile::is_true(e, Ptr::new(tile), trait_id as i32)
    )
}

// Typed from 007b5b40
/// `RepairMenu::DoClick` (Xbox PDB; `RET 8`: id, tile; without a tile an id below 13 takes
/// `pTiles[id]`). Id 0xc plays sound `0x24` and shows the inventory menu again. Id 0xe, when
/// the tile's item is at full alpha, is not the broken item and the tile at +0x4c is shown:
/// repairs the broken item with the list's current item, removes that item from the player,
/// plays the repair sound, removes it from the list, then clicks 0xc when the list has one item
/// left or the broken item is at or above `99.0`, else sets the menu up again; a worn item
/// updates the player and the inventory menu.
pub fn repair_menu_do_click(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    let tile = if tile == 0 && (0..0xd).contains(&id) {
        e.mem.u32(this.addr().wrapping_add(0x28 + 4 * id as u32))
    } else {
        tile
    };
    let base = this.addr();
    if id == 0xc {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_7280,
            crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
                e,
                crate::word_as(0x24u32)
            )
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0070_48f0,
            crate::interface::interface_cpp::interface_set_inventory_menu_visible(e, 1u8, 0u8, 0u8)
        );
        return;
    }
    if id != 0xe {
        return;
    }
    // `007b5370` (in place): the item's tile slot `[tile + 4 + 4] + 8`.
    let slot = e.mem.u32(tile.wrapping_add(8)).wrapping_add(8);
    let item_tile = e.mem.u32(slot);
    let alpha = f64::from(get_float(e, item_tile, 0xfa9));
    if alpha < e.global::<f64>(TWO_FIFTY_FIVE_DOUBLE) {
        return;
    }
    let current = typed_call!(
        super::FAMILY,
        0x007a_1910,
        map_menu::fn_007a1910(e, Ptr::new(base + REPAIR_LIST))
    );
    if current == broken_item(e) {
        return;
    }
    let shown_tile = e.mem.u32(base + 0x4c);
    if !set_true(e, shown_tile, 0xfa3) {
        return;
    }
    let item = typed_call!(
        super::FAMILY,
        0x007a_1910,
        map_menu::fn_007a1910(e, Ptr::new(base + REPAIR_LIST))
    );
    let extra = first_extra_list(e, item);
    typed_call!(
        super::FAMILY,
        0x007b_5d80,
        repair_menu_repair_item(e, this, item)
    );
    let form = e.mem.u32(item.wrapping_add(8));
    let player = e.global::<u32>(PLAYER);
    e.vcall(
        player,
        0x17c,
        &args![form, extra, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
    );
    // The seam at the sound's play (`0x007B5CAC`, ADR-0016): the script extender's OnRepair.
    e.site(0x007b_5cac, &[]);
    play_sound(e, REPAIR_SOUND_TEXT);
    let selected = e.vcall(base + REPAIR_LIST, 4, &args![]).u32();
    typed_call!(
        super::FAMILY,
        0x0071_a5c0,
        item_list_box::list_box_remove_item(e, Ptr::new(base + REPAIR_LIST), Ptr::new(selected))
    );
    // `FCOMP double 99.0; TEST AH,1; JNZ`: set up again when below `99.0` (or NaN).
    let last = typed_call!(
        super::FAMILY,
        0x0071_ae60,
        item_list_box::list_box_num_unfiltered(e, Ptr::new(base + REPAIR_LIST))
    ) == 1;
    // `0x7B5CED` (JIP LN NVSE's `RepairMenuClickHook`, O2, with `bEnableFO3Repair`; JIP's `JBE`
    // at `0x7B5D05`): JIP's answer (1: set up again) replaces the 99 test. One load while off.
    let again =
        if !last && e.jip_patches() & engine_core::extend::jip_patches::ENABLE_FO3_REPAIR != 0 {
            e.site(0x007b_5ced, &[])
        } else {
            None
        };
    let done = last
        || again.map(|a| a == 0).unwrap_or_else(|| {
            let broken = broken_item(e);
            let health = f64::from(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_cdb0,
                crate::forms::component_queries::item_change_get_item_health(
                    e,
                    crate::word_as(broken),
                    crate::word_as(1u32)
                )
            ));
            !matches!(
                health.partial_cmp(&e.global::<f64>(NINETY_NINE_DOUBLE)),
                Some(std::cmp::Ordering::Less) | None
            )
        });
    if done {
        e.vcall(base, 0xc, &args![0xcu32, 0u32]);
    } else {
        typed_call!(
            super::FAMILY,
            0x007b_7020,
            repair_menu_init_repair_menu(e, 0)
        );
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_ddd0,
        crate::forms::record_streams::item_change_get_worn(
            e,
            crate::word_as(item),
            crate::word_as(0u32)
        )
    ) {
        let player = e.global::<u32>(PLAYER);
        e.vcall(player, 0x3c4, &args![]);
        engine_core::typed_call!(crate::interface::FAMILY, 0x0078_2a90, crate::interface::inventory_dialog::inventory_menu_update_inventory_menu(e); registers );
    }
}

/// An `ItemChange`'s first extra data list: 0 without a list, else the first node's item.
fn first_extra_list(e: &mut Engine, item: u32) -> u32 {
    if e.mem.u32(item) == 0 {
        return 0;
    }
    let list = e.mem.u32(item);
    e.mem.u32(list)
}

/// The repaired condition fraction: `0040ebd0(GetRepairedCondition(player's skill 0x27,
/// broken item's health, item's health, extra) / 100, 1.0)`, as a `float`.
fn repaired_fraction(e: &mut Engine, item: u32, extra: u32) -> u32 {
    let item_health = x87_store32(f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_cdb0,
        crate::forms::component_queries::item_change_get_item_health(
            e,
            crate::word_as(item),
            crate::word_as(1u32)
        )
    )));
    let broken = broken_item(e);
    let broken_health = x87_store32(f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_cdb0,
        crate::forms::component_queries::item_change_get_item_health(
            e,
            crate::word_as(broken),
            crate::word_as(1u32)
        )
    )));
    let player = e.global::<u32>(PLAYER);
    let skill = e
        .call(GET_CLAMPED_ACTOR_VALUE, &args![player + 0xa4, 0x27u32])
        .u32();
    let condition = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_8090,
        crate::forms::forms_016::game_play_formulas_get_repaired_condition(
            e,
            crate::word_as(skill),
            crate::word_as(broken_health),
            crate::word_as(item_health),
            crate::word_as(extra)
        )
    ));
    let hundred: f64 = e.global(HUNDRED_DOUBLE);
    let fraction = x87_store32(x87_div(condition, hundred));
    let limited = float_min(x87_quiet_bits(fraction), 1.0f32.to_bits());
    x87_store32(limited)
}

/// The broken item.
fn broken_item(e: &Engine) -> u32 {
    e.global::<u32>(BROKEN_ITEM)
}

/// Plays the named sound: the sound handle looked up and played; the handle's empty destructor
/// is done in place.
fn play_sound(e: &mut Engine, name: u32) {
    e.with_stack(0xc, |e, handle| {
        let audio = e.mem.u32(AUDIO_OBJECT);
        let found = e
            .call(
                GET_SOUND_HANDLE_BY_NAME,
                &args![audio, handle, name, 0x121u32],
            )
            .u32();
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(found), crate::word_as(0u32))
        );
    });
}

// Typed from 007b5d80
/// `RepairMenu::RepairItem` (Xbox PDB; `RET 4`: the `ItemChange` used up). Computes the
/// repaired condition fraction times the broken item's full health, builds a new extra data
/// list (a copy of the broken item's first, count 1, that health), counts the stat `0x22`,
/// calls `0063f7b0` on the broken item's lists and lowers the old list's count. A matching stack
/// in the player's inventory entry gets one more (and the new list goes into the broken item's
/// lists); otherwise the new list is added to both lists, or (for a single item) the old list
/// takes the new health and goes into the broken item's lists. The new list is deleted when a
/// stack took it or for a single item; a single item's old list is removed from the entry's
/// lists when a stack took it.
pub fn repair_menu_repair_item(e: &mut Engine, _this: Ptr, item: u32) {
    // `0x7B5DAD` (JIP LN NVSE's `DoRepairItemHook`, O2, with `bEnableFO3Repair`): JIP's repair
    // amount replaces the condition (to `0x7B5E0B`). One load while off.
    let jip = if e.jip_patches() & engine_core::extend::jip_patches::ENABLE_FO3_REPAIR != 0 {
        e.site(0x007b_5dad, &[item])
    } else {
        None
    };
    let mut fraction = match jip {
        Some(bits) => bits,
        None => repaired_fraction(e, item, 0),
    };
    let broken = broken_item(e);
    let form = e.mem.u32(broken.wrapping_add(8));
    let weapon = e
        .call(
            RT_DYNAMIC_CAST,
            &args![form, 0u32, TYPE_BOUND_OBJECT, TYPE_TES_OBJECT_WEAP, 0u32],
        )
        .u32();
    if weapon != 0 {
        let broken = broken_item(e);
        let effect = e.call(HAS_MOD_EFFECT_ACTIVE, &args![broken, 0xau32]).u8();
        let health = e
            .call(WEAPON_GET_FORM_HEALTH, &args![weapon, u32::from(effect)])
            .i32();
        fraction = x87_store32(x87_mul(f64::from(health), x87_m32(fraction)));
    } else {
        let broken = broken_item(e);
        let form = e.mem.u32(broken.wrapping_add(8));
        let health = typed_call!(
            crate::forms::FAMILY,
            0x0048_73d0,
            crate::forms::methods::tes_health_form_get_form_health(e, crate::word_as(form))
        );
        fraction = x87_store32(x87_mul(f64::from(health), x87_m32(fraction)));
    }
    let broken = broken_item(e);
    let form = e.mem.u32(broken.wrapping_add(8));
    let player = e.global::<u32>(PLAYER);
    let changes = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_f220,
        crate::forms::component_queries::inventory_changes_get_inventory_changes(
            e,
            crate::word_as(player)
        )
    );
    let entry = e
        .call(GET_OBJECT_IN_LIST, &args![changes, form, 1u32, 0u32])
        .u32();
    let broken = broken_item(e);
    let old = first_extra_list(e, broken);
    e.with_stack(8, |e, locals| {
        let new_slot = locals.addr();
        let old_slot = locals.addr() + 4;
        e.mem.set_u32(old_slot, old);
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x20u32)
        )
        .addr();
        let list = if block != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0041_0360,
                crate::cell_refs::extra_list::data_list_new(e, crate::word_as(block))
            )
        } else {
            0
        };
        e.mem.set_u32(new_slot, list);
        let count = super::stack_count(e, old);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_2380,
            crate::extra_data::copy::duplicate_for_container(
                e,
                crate::word_as(list),
                crate::word_as(old)
            )
        );
        super::set_stack_count(e, list, 1);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_9970,
            crate::extra_data::access::set_health(
                e,
                crate::word_as(list),
                crate::word_as(x87_quiet_bits(fraction))
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004d_5c60,
            crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(0x22u32))
        );
        let broken = broken_item(e);
        let lists = e.mem.u32(broken);
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(lists))
        );
        if count > 1 {
            super::set_stack_count(e, old, count - 1);
        }
        let mut stacked = false;
        let mut node = e.mem.u32(entry);
        while node != 0 && e.mem.u32(node) != 0 {
            let other = e.mem.u32(node);
            if !e
                .call(EXTRA_COMPARE_FOR_CONTAINER, &args![other, list, 1u32, 0u32])
                .bool()
            {
                let other = e.mem.u32(node);
                if !e
                    .call(EXTRA_COMPARE_FOR_CONTAINER, &args![list, other, 1u32, 0u32])
                    .bool()
                {
                    let other = e.mem.u32(node);
                    let other_count = super::stack_count(e, other);
                    let other = e.mem.u32(node);
                    super::set_stack_count(e, other, other_count + 1);
                    let slot = node;
                    let broken = broken_item(e);
                    let lists = e.mem.u32(broken);
                    crate::forms::unplaced_a_005::prepend(e, lists, slot);
                    stacked = true;
                }
            }
            node = e.mem.u32(node.wrapping_add(4));
        }
        if !stacked {
            if count > 1 {
                let lists = e.mem.u32(entry);
                crate::forms::unplaced_a_005::prepend(e, lists, new_slot);
                let broken = broken_item(e);
                let lists = e.mem.u32(broken);
                crate::forms::unplaced_a_005::prepend(e, lists, new_slot);
            } else {
                let old = e.mem.u32(old_slot);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_9970,
                    crate::extra_data::access::set_health(
                        e,
                        crate::word_as(old),
                        crate::word_as(x87_quiet_bits(fraction))
                    )
                );
                let broken = broken_item(e);
                let lists = e.mem.u32(broken);
                crate::forms::unplaced_a_005::prepend(e, lists, old_slot);
            }
        } else if count == 1 {
            let lists = e.mem.u32(entry);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(lists),
                    crate::word_as(old_slot)
                )
            );
        }
        if stacked || count == 1 {
            let list = e.mem.u32(new_slot);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_9f80,
                crate::extra_data::access::set_script_locals(e, crate::word_as(list), 0u32)
            );
            let list = e.mem.u32(new_slot);
            if list != 0 {
                e.vcall(list, 0, &args![1u32]);
            }
        }
    });
}

// Typed from 007b6120
/// `RepairMenu::DoEnter` (Xbox PDB; `RET 8`: id, tile). Only id 0xe: moves the Pip-Boy knob when
/// the highlighted index changed. With a current item and a broken item: the tile at +0x54 says
/// whether the item is in good shape. For the broken item itself: an error when the list has
/// more items, and `_line_alpha` 128. For another item whose repair cost is above 0: an error
/// and `_line_alpha` 128. Otherwise `_line_alpha` 255, the repaired condition on the tile at
/// +0x4c, the weapon's damage or the armour's ratings at it, and the condition and value gains
/// on the tiles at +0x40 and +0x44.
pub fn repair_menu_do_enter(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    if id != 0xe {
        return;
    }
    let base = this.addr();
    let current = typed_call!(
        super::FAMILY,
        0x007a_1910,
        map_menu::fn_007a1910(e, Ptr::new(base + REPAIR_LIST))
    );
    let index = if current != 0 {
        let highlighted = e.vcall(base + REPAIR_LIST, 4, &args![]).u32();
        let value = f64::from(get_float(e, highlighted, 0xfac));
        engine_core::abi::RetVal::into_ret(typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, value)
        ))
        .i32()
    } else {
        0
    };
    if e.global::<i32>(KNOB_INDEX) != index {
        let step = if e.global::<i32>(KNOB_INDEX) < index {
            let value = setting_value(e, KNOB_STEP_SETTING);
            x87_quiet_bits(e.mem.u32(value))
        } else {
            let value = setting_value(e, KNOB_STEP_SETTING);
            x87_store32(-x87_load32(e.mem.u32(value)))
        };
        let value = setting_value(e, KNOB_SPEED_SETTING);
        let speed = x87_quiet_bits(e.mem.u32(value));
        let interface = in_place::manager(e);
        let pipboy = e.mem.u32(interface.wrapping_add(0x174));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007f_8610,
            crate::interface::pipboy::move_knob(
                e,
                crate::word_as(pipboy),
                0u32,
                crate::word_as(step),
                crate::word_as(speed),
                1u8
            )
        );
        e.set_global(KNOB_INDEX, index);
    }
    if current == 0 || broken_item(e) == 0 {
        return;
    }
    let mut threshold = x87_quiet_bits(e.global::<u32>(SEVENTY_FIVE_FLOAT));
    let form = e.mem.u32(current.wrapping_add(8));
    if e.mem.u8(form.wrapping_add(4)) == 0x18 {
        threshold = x87_quiet_bits(e.global::<u32>(FIFTY_FLOAT));
    }
    let health = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_cdb0,
        crate::forms::component_queries::item_change_get_item_health(
            e,
            crate::word_as(current),
            crate::word_as(1u32)
        )
    ));
    let setting = if x87_load32(threshold) <= health {
        ITEM_GOOD_SHAPE_TEXT
    } else {
        ITEM_BAD_SHAPE_TEXT
    };
    set_setting_text(e, 0x54, 0xfc4, setting);
    if current == broken_item(e) {
        if typed_call!(
            super::FAMILY,
            0x0071_ae60,
            item_list_box::list_box_num_unfiltered(e, Ptr::new(base + REPAIR_LIST))
        ) > 1
        {
            let text = in_place::setting_text(e, CANNOT_REPAIR_ITSELF_TEXT);
            typed_call!(
                super::FAMILY,
                0x007b_6970,
                repair_menu_show_error_message(e, this, text)
            );
        }
        set_line_alpha(e, this, HALF_ALPHA_FLOAT);
        return;
    }
    let condition = x87_store32(f64::from(get_float(e, tile, 0x1004)));
    let cost_value = f64::from(get_float(e, tile, 0x1005));
    let cost = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, cost_value)
    ))
    .i32();
    if cost > 100 {
        e.with_stack(0x40, |e, buffer| {
            let value = setting_value(e, REPAIR_CONDITION_LIMIT);
            let ten: f64 = e.global(TEN_DOUBLE);
            let limit = x87_mul(x87_m32(e.mem.u32(value)), ten).to_bits();
            let format = in_place::setting_text(e, REPAIR_COST_TOO_HIGH_FORMAT);
            e.call(
                FORMAT,
                &args![
                    buffer,
                    0x40u32,
                    format,
                    super::low_dword(limit),
                    super::low_dword(limit >> 32),
                    PERCENT_TEXT
                ],
            );
            typed_call!(
                super::FAMILY,
                0x007b_6970,
                repair_menu_show_error_message(e, this, buffer.addr())
            );
        });
        set_line_alpha(e, this, HALF_ALPHA_FLOAT);
        return;
    }
    if cost > 0 {
        e.with_stack(0x40, |e, buffer| {
            let format = in_place::setting_text(e, REPAIR_COST_FORMAT);
            e.call(FORMAT, &args![buffer, 0x40u32, format, cost, PERCENT_TEXT]);
            typed_call!(
                super::FAMILY,
                0x007b_6970,
                repair_menu_show_error_message(e, this, buffer.addr())
            );
        });
        set_line_alpha(e, this, HALF_ALPHA_FLOAT);
        return;
    }
    set_line_alpha(e, this, FULL_ALPHA_FLOAT);
    let tile4c = e.mem.u32(base + 0x4c);
    set_float(e, tile4c, 0x1004, x87_quiet_bits(condition));
    let tile4c = e.mem.u32(base + 0x4c);
    set_int(e, tile4c, 0xfa3, 1);
    let tile48 = e.mem.u32(base + 0x48);
    set_int(e, tile48, 0xfa3, 0);
    let broken = broken_item(e);
    let broken_form = e.mem.u32(broken.wrapping_add(8));
    if e.mem.u8(broken_form.wrapping_add(4)) == 0x28 {
        let text = in_place::setting_text(e, WEAPON_DAMAGE_TITLE);
        let title = e.global::<u32>(TITLE_TRAIT);
        let tile50 = e.mem.u32(base + 0x50);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile50),
                crate::word_as(title),
                crate::word_as(text),
                1u8
            )
        );
        let broken = broken_item(e);
        let form = e.mem.u32(broken.wrapping_add(8));
        let damage = weapon_damage(e, form, condition, broken);
        let value_trait = e.global::<u32>(VALUE_TRAIT);
        let tile50 = e.mem.u32(base + 0x50);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile50),
                crate::word_as(value_trait),
                crate::word_as(damage)
            )
        );
    } else {
        let form = e.mem.u32(current.wrapping_add(8));
        if e.mem.u8(form.wrapping_add(4)) == 0x18 {
            let broken = broken_item(e);
            let form = e.mem.u32(broken.wrapping_add(8));
            let broken = broken_item(e);
            let health = f64::from(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_cdb0,
                crate::forms::component_queries::item_change_get_item_health(
                    e,
                    crate::word_as(broken),
                    crate::word_as(1u32)
                )
            ));
            let hundred: f64 = e.global(HUNDRED_DOUBLE);
            let now = x87_store32(x87_div(health, hundred));
            let (now_base, now_damaged) = armor_ratings(e, form, now);
            let (then_base, then_damaged) = armor_ratings(e, form, condition);
            e.with_stack(0x80, |e, buffer| {
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(buffer),
                        0x80u32,
                        crate::word_as(DASHES_TEXT)
                    )
                );
                show_armor_change(
                    e,
                    buffer.addr(),
                    [now_base, now_damaged, then_base, then_damaged],
                );
            });
        }
    }
    let tile = e.mem.u32(base + 0x4c);
    let after = f64::from(get_float(e, tile, 0x1004));
    let tile = e.mem.u32(base + 0x38);
    let before = f64::from(get_float(e, tile, 0x1004));
    let hundred: f64 = e.global(HUNDRED_DOUBLE);
    let condition_gain = x87_store32(x87_mul(x87_sub(after, before), hundred));
    let value_trait = e.global::<u32>(VALUE_TRAIT);
    let tile = e.mem.u32(base + 0x50);
    let after = f64::from(get_float(e, tile, value_trait as i32));
    let value_trait = e.global::<u32>(VALUE_TRAIT);
    let tile = e.mem.u32(base + 0x3c);
    let before = f64::from(get_float(e, tile, value_trait as i32));
    let value_gain = x87_store32(x87_sub(after, before));
    show_gains(e, this, condition_gain, value_gain, [0x40, 0x44]);
}

/// The condition and value gains (each not below `0.0`), rounded and formatted with the percent
/// format (the first with `"%"` appended), shown in the two tiles of `this`.
fn show_gains(e: &mut Engine, this: Ptr, condition_gain: u32, value_gain: u32, tiles: [u32; 2]) {
    let max = |e: &mut Engine, value: u32| {
        f64::from(typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(
                e,
                crate::word_as(0.0f32.to_bits()),
                crate::word_as(x87_quiet_bits(value))
            )
        ))
    };
    let condition_gain = x87_store32(max(e, condition_gain));
    let value_gain = x87_store32(max(e, value_gain));
    let half: f64 = e.global(HALF_DOUBLE);
    e.with_stack(0x40, |e, buffer| {
        let rounded = x87_add(x87_load32(condition_gain), half);
        let whole = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, rounded)
        ))
        .u32();
        e.call(FORMAT, &args![buffer, 0x40u32, PERCENT_FORMAT, whole]);
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(buffer),
                0x40u32,
                crate::word_as(PERCENT_TEXT)
            )
        );
        let tile = e.mem.u32(this.addr() + tiles[0]);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile),
                crate::word_as(0xfc4u32),
                crate::word_as(buffer),
                1u8
            )
        );
        let rounded = x87_add(x87_load32(value_gain), half);
        let whole = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, rounded)
        ))
        .u32();
        e.call(FORMAT, &args![buffer, 0x40u32, PERCENT_FORMAT, whole]);
        let tile = e.mem.u32(this.addr() + tiles[1]);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile),
                crate::word_as(0xfc4u32),
                crate::word_as(buffer),
                1u8
            )
        );
    });
}

/// Sets `_line_alpha` of the tile at +0x54 of `this` to the `float` at `alpha`.
fn set_line_alpha(e: &mut Engine, this: Ptr, alpha: u32) {
    let value = x87_quiet_bits(e.global::<u32>(alpha));
    let line_alpha = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(LINE_ALPHA_TEXT))
        )
        .to_ne_bytes(),
    );
    let tile = e.mem.u32(this.addr() + 0x54);
    set_float(e, tile, line_alpha as i32, value);
}

/// An armour form's two ratings at `fraction`, as `float`s.
fn armor_ratings(e: &mut Engine, form: u32, fraction: u32) -> (u32, u32) {
    let base = typed_call!(crate::forms::FAMILY, 0x004b_e060, crate::forms::operations::inventorychanges_query(e, crate::word_as(form)); registers form).f64();
    let base = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, base)
    ))
    .u32();
    let first = e
        .call(CALC_ARMOR_RATING, &args![base, x87_quiet_bits(fraction)])
        .f64();
    let first = x87_store32(first);
    let damaged = x87_load32(e.mem.u32(form.wrapping_add(0x17c)));
    let damaged = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, damaged)
    ))
    .u32();
    let second = e
        .call(CALC_ARMOR_RATING, &args![damaged, x87_quiet_bits(fraction)])
        .f64();
    (first, x87_store32(second))
}

/// A weapon's displayed damage at `fraction`.
fn weapon_damage(e: &mut Engine, form: u32, fraction: u32, item: u32) -> u32 {
    let damage = e
        .call(
            CALC_WEAPON_DAMAGE_FOR_DISPLAY,
            &args![form, x87_quiet_bits(fraction), item, 0u32],
        )
        .f64();
    let rounded = e
        .call(ROUND_FLOAT, &args![x87_store32(damage), 1.0f32.to_bits()])
        .f64();
    engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, rounded)
    ))
    .u32()
}

/// The armour lines `DoEnter` sets: the current rating shows `"--"` unless above `0.0`.
fn show_armor_change(e: &mut Engine, buffer: u32, ratings: [u32; 4]) {
    let [now_base, now_damaged, then_base, then_damaged] = ratings;
    let zero: f64 = e.global(ZERO_DOUBLE);
    let chosen = if above_zero(x87_load32(then_damaged), zero) {
        Some((DAMAGE_RATING_TITLE, now_damaged, then_damaged))
    } else if above_zero(x87_load32(then_base), zero) {
        Some((ARMOR_RATING_TITLE, now_base, then_base))
    } else {
        None
    };
    match chosen {
        Some((setting, now, then)) => {
            set_title(e, 0x3c, setting);
            if above_zero(x87_load32(now), zero) {
                set_value_int(e, 0x3c, now);
            } else {
                set_value_text(e, 0x3c, buffer);
            }
            set_title(e, 0x50, setting);
            set_value_int(e, 0x50, then);
        }
        None => {
            set_title(e, 0x3c, ARMOR_RATING_TITLE);
            set_value_text(e, 0x3c, buffer);
            set_title(e, 0x50, ARMOR_RATING_TITLE);
            set_value_text(e, 0x50, buffer);
        }
    }
}

/// `FCOMP double 0.0; TEST AH,0x41; JNZ`: on only when strictly above (ordered).
fn above_zero(value: f64, zero: f64) -> bool {
    value.partial_cmp(&zero) == Some(std::cmp::Ordering::Greater)
}

fn set_title(e: &mut Engine, tile_offset: u32, setting: u32) {
    let text = in_place::setting_text(e, setting);
    let title = e.global::<u32>(TITLE_TRAIT);
    let tile = menu_tile(e, tile_offset);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile),
            crate::word_as(title),
            crate::word_as(text),
            1u8
        )
    );
}

fn set_value_int(e: &mut Engine, tile_offset: u32, bits: u32) {
    let whole = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, x87_load32(bits))
    ))
    .u32();
    let value_trait = e.global::<u32>(VALUE_TRAIT);
    let tile = menu_tile(e, tile_offset);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(value_trait),
            crate::word_as(whole)
        )
    );
}

fn set_value_text(e: &mut Engine, tile_offset: u32, text: u32) {
    let value_trait = e.global::<u32>(VALUE_TRAIT);
    let tile = menu_tile(e, tile_offset);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile),
            crate::word_as(value_trait),
            crate::word_as(text),
            1u8
        )
    );
}

/// The setting's string set as trait `trait_id` of the menu's tile at `tile_offset` (flag 1).
fn set_setting_text(e: &mut Engine, tile_offset: u32, trait_id: u32, setting: u32) {
    let text = in_place::setting_text(e, setting);
    let tile = menu_tile(e, tile_offset);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(text),
            1u8
        )
    );
}

// Typed from 007b7020
/// `RepairMenu::InitRepairMenu` (Xbox PDB, `cdecl`: an item, may be 0). With an open menu:
/// takes the item as `pBrokenItem` (when given), shows its condition, the weapon's damage or
/// the armour's ratings (else `"--"`) in the tile at +0x3c, and with an item its icon and
/// `Update`; runs `InitFunc` over the list, sorts it, shows the player's repair skill (+0x28),
/// focuses the list's second tile (with an item and `004b71d0`), enters the highlighted tile
/// and, with an item, `007044c0(1, 0, 0)` and the tutorial message 6.
pub fn repair_menu_init_repair_menu(e: &mut Engine, item: u32) {
    if me(e) == 0 {
        return;
    }
    if item != 0 {
        e.set_global(BROKEN_ITEM, item);
    }
    let broken = broken_item(e);
    let health = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_cdb0,
        crate::forms::component_queries::item_change_get_item_health(
            e,
            crate::word_as(broken),
            crate::word_as(1u32)
        )
    ));
    let hundred: f64 = e.global(HUNDRED_DOUBLE);
    let fraction = x87_store32(x87_div(health, hundred));
    let tile = menu_tile(e, 0x38);
    set_float(e, tile, 0x1004, x87_quiet_bits(fraction));
    let tile = menu_tile(e, 0x38);
    set_int(e, tile, 0xfa3, 1);
    let broken = broken_item(e);
    let form = e.mem.u32(broken.wrapping_add(8));
    let kind = u32::from(e.mem.u8(form.wrapping_add(4)));
    if kind == 0x28 {
        let title = e.global::<u32>(TITLE_TRAIT);
        set_setting_text(e, 0x3c, title, WEAPON_DAMAGE_TITLE);
        let damage = weapon_damage(e, form, fraction, item);
        let value_trait = e.global::<u32>(VALUE_TRAIT);
        let tile = menu_tile(e, 0x3c);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(value_trait),
                crate::word_as(damage)
            )
        );
    } else if kind == 0x18 {
        let (base, damaged) = armor_ratings(e, form, fraction);
        e.with_stack(0x80, |e, buffer| {
            show_armor_ratings(e, damaged, base, buffer.addr());
        });
    } else {
        e.with_stack(0x80, |e, buffer| {
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(buffer),
                    0x80u32,
                    crate::word_as(DASHES_TEXT)
                )
            );
            let title = e.global::<u32>(TITLE_TRAIT);
            set_setting_text(e, 0x3c, title, ARMOR_RATING_TITLE);
            let value_trait = e.global::<u32>(VALUE_TRAIT);
            let tile = menu_tile(e, 0x3c);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1350,
                crate::dispatch::tile::set_string(
                    e,
                    crate::word_as(tile),
                    crate::word_as(value_trait),
                    crate::word_as(buffer),
                    1u8
                )
            );
        });
    }
    if item != 0 {
        let broken = broken_item(e);
        let icon = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_e200,
            crate::forms::component_queries::item_change_get_icon_one(
                e,
                crate::word_as(broken),
                crate::word_as(0u32)
            )
        );
        let tile = menu_tile(e, 0x34);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile),
                crate::word_as(0xfccu32),
                crate::word_as(icon),
                1u8
            )
        );
        typed_call!(super::FAMILY, 0x007b_6aa0, repair_menu_update(e));
    }
    let list = me(e) + REPAIR_LIST;
    typed_call!(
        crate::interface::FAMILY,
        0x0073_14c0,
        crate::interface::barter_menu::fn_007314c0(
            e,
            crate::word_as(list),
            crate::word_as(INIT_FUNC),
            crate::word_as(0u32),
            crate::word_as(0x7fff_ffffu32)
        )
    );
    let list = me(e) + REPAIR_LIST;
    e.vcall(list, 0x20, &args![COMPARE_ITEMS]);
    let player = e.global::<u32>(PLAYER);
    let skill = e
        .call(GET_CLAMPED_ACTOR_VALUE, &args![player + 0xa4, 0x27u32])
        .u32();
    let value_trait = e.global::<u32>(VALUE_TRAIT);
    let tile = menu_tile(e, 0x28);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(value_trait),
            crate::word_as(skill)
        )
    );
    if item != 0
        && typed_call!(
            crate::game_update::FAMILY,
            0x004b_71d0,
            crate::game_update::readers::platform_swap(e)
        )
    {
        let list = me(e) + REPAIR_LIST;
        let target = e.vcall(list, 0x14, &args![1u32, 0u32]).u32();
        let interface = in_place::manager(e);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_5860,
            crate::interface::interface_manager::interface_manager_set_current_focus_target(
                e,
                crate::word_as(interface),
                crate::word_as(target),
                crate::word_as(0xfc3u32),
                crate::word_as(1u32)
            )
        );
    }
    let list = me(e) + REPAIR_LIST;
    let highlighted = e.vcall(list, 4, &args![]).u32();
    let menu = me(e);
    e.vcall(menu, 0x10, &args![0xeu32, highlighted]);
    if item != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_44c0,
            crate::interface::interface_cpp::fn_007044c0(e, 1u8, 0u8, 0u8)
        );
        let class = typed_call!(super::FAMILY, 0x007b_5720, fn_007b5720(e));
        let manager = in_place::manager(e) + 0x4d4;
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_8630,
            crate::interface::menu_navigation::tutorial_manager_show_message(
                e,
                crate::word_as(manager),
                crate::word_as(6u32),
                crate::word_as(class),
                crate::word_as(0x1f4u32)
            )
        );
    }
}

/// The armour line in the tile at +0x3c: the `004be180` rating titled by setting `011d396c`
/// when above `0.0`, else `base` titled by `011d20c4` when above `0.0`, else `"--"`.
fn show_armor_ratings(e: &mut Engine, damaged: u32, base: u32, buffer: u32) {
    let zero: f64 = e.global(ZERO_DOUBLE);
    if above_zero(x87_load32(damaged), zero) {
        set_title(e, 0x3c, DAMAGE_RATING_TITLE);
        set_value_int(e, 0x3c, damaged);
    } else if above_zero(x87_load32(base), zero) {
        set_title(e, 0x3c, ARMOR_RATING_TITLE);
        set_value_int(e, 0x3c, base);
    } else {
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(buffer),
                0x80u32,
                crate::word_as(DASHES_TEXT)
            )
        );
        set_title(e, 0x3c, ARMOR_RATING_TITLE);
        set_value_text(e, 0x3c, buffer);
    }
}

const INIT_FUNC: u32 = 0x007b_57f0;
const COMPARE_ITEMS: u32 = 0x007b_5950;
const SET_CURRENT_FOCUS_TARGET: u32 = 0x0071_5860;

// Typed from 007b6aa0
/// `RepairMenu::Update` (Xbox PDB, no arguments): with a broken item, takes the player's items
/// that can repair it (`GetRepairItemGroup` into a local list) and, for each item and each of
/// its count, fills the list (see [`update_entry`]). With the `"ENGLISH"` language setting, also
/// sets the menu's titles.
pub fn repair_menu_update(e: &mut Engine) {
    if broken_item(e) == 0 {
        return;
    }
    e.with_stack(8, |e, list| {
        // `0096a2d0` (in place): the two-word list constructor.
        e.mem.set_u32(list.addr(), 0);
        e.mem.set_u32(list.addr().wrapping_add(4), 0);
        let player = e.global::<u32>(PLAYER);
        let changes = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(player)
            )
        );
        let broken = broken_item(e);
        let form = e.mem.u32(broken.wrapping_add(8));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004d_4bd0,
            crate::forms::inventorychanges::inventory_changes_get_repair_item_group(
                e,
                crate::word_as(changes),
                crate::word_as(form),
                crate::word_as(list)
            )
        );
        let mut node = list.addr();
        while node != 0 && node_item(e, node) != 0 {
            update_entry(e, node);
            node = e.mem.u32(node.wrapping_add(4));
        }
        let language = in_place::setting_text(e, LANGUAGE_SETTING);
        if engine_core::abi::RetVal::into_ret(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_8b20,
            crate::dispatch::forward::forward_strcmp(
                e,
                crate::word_as(language),
                crate::word_as(ENGLISH_TEXT)
            )
        ))
        .u32()
            != 0
        {
            let text = in_place::setting_text(e, HEADLINE_SETTING);
            let root = e.mem.u32(me(e).wrapping_add(4));
            let headline = e
                .call(TILE_GET_CHILD_BY_NAME, &args![root, HEADLINE_TITLE_TEXT])
                .u32();
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1350,
                crate::dispatch::tile::set_string(
                    e,
                    crate::word_as(headline),
                    crate::word_as(0xfc4u32),
                    crate::word_as(text),
                    1u8
                )
            );
            for (offset, setting) in [
                (0x28u32, CONDITION_TITLE_SETTING),
                (0x38, VALUE_TITLE_SETTING),
                (0x4c, VALUE_TITLE_SETTING),
            ] {
                let title = e.global::<u32>(TITLE_TRAIT);
                set_setting_text(e, offset, title, setting);
            }
            set_setting_text(e, 0x54, 0xfc4, ITEM_BAD_SHAPE_TEXT);
            set_setting_text(e, 0x58, 0xfc4, VALUE_CAPTION_SETTING);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0046_ffb0,
            crate::scene::containers::list_destruct(e, crate::word_as(list))
        );
    });
}

/// The item word of a list node (`006815c0` in place: the node's own word).
fn node_item(e: &mut Engine, node: u32) -> u32 {
    e.mem.u32(node)
}

/// An `ItemChange`'s first extra data list: 0 without a list, else the first node's item.
fn first_extra_list_of_node(e: &mut Engine, node: u32) -> u32 {
    let item = node_item(e, node);
    if e.mem.u32(item) == 0 {
        return 0;
    }
    let item = node_item(e, node);
    let list = e.mem.u32(item);
    e.mem.u32(list)
}

/// [`repair_menu_update`] for one entry of the repair item group.
fn update_entry(e: &mut Engine, node: u32) {
    let mut index = 0i32;
    loop {
        let entry = node_item(e, node);
        let count = e.mem.i32(entry.wrapping_add(4));
        if index >= count {
            return;
        }
        let entry = node_item(e, node);
        let health = x87_store32(f64::from(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_cdb0,
            crate::forms::component_queries::item_change_get_item_health(
                e,
                crate::word_as(entry),
                crate::word_as(1u32)
            )
        )));
        let rounded = x87_store32({ let arg0 = x87_quiet_bits(health); engine_core::typed_call!(crate::forms::FAMILY, 0x0047_6b20, crate::forms::impact_records::round_health_up(e, crate::word_as(arg0)); registers arg0) }.f64());
        let extra = first_extra_list_of_node(e, node);
        let has_mods = extra != 0
            && typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8ba0,
                crate::extra_data::access::has_weapon_mods(e, crate::word_as(extra))
            );
        // `FCOMP double 100.0; TEST AH,5; JNP`: on when below `100.0`; at or above (or NaN)
        // the broken item's own form is skipped.
        let hundred: f64 = e.global(HUNDRED_DOUBLE);
        let skip = !matches!(
            x87_load32(rounded).partial_cmp(&hundred),
            Some(std::cmp::Ordering::Less)
        ) && {
            let entry = node_item(e, node);
            let form = e.mem.u32(entry.wrapping_add(8));
            let broken = broken_item(e);
            form == e.mem.u32(broken.wrapping_add(8))
        };
        if !skip {
            if index == 0 {
                let item = node_item(e, node);
                let name = typed_call!(
                    crate::forms::FAMILY,
                    0x004b_e2d0,
                    crate::forms::operations::item_change_get_full_name(e, crate::word_as(item))
                );
                let list = me(e) + REPAIR_LIST;
                let tile = typed_call!(
                    crate::interface::FAMILY,
                    0x0071_a320,
                    crate::interface::item_list_box::list_box_add_item(
                        e,
                        crate::word_as(list),
                        crate::word_as(item),
                        crate::word_as(name),
                        0u32,
                        engine_core::Ptr::new(0)
                    )
                )
                .addr();
                if tile != 0 {
                    let form = e.mem.u32(item.wrapping_add(8));
                    let broken = broken_item(e);
                    if form == e.mem.u32(broken.wrapping_add(8)) {
                        let own = first_extra_list(e, item);
                        let broken = broken_item(e);
                        let broken_extra = first_extra_list(e, broken);
                        if own == broken_extra {
                            e.set_global(BROKEN_ITEM, item);
                            let trait_id = e.global::<u32>(IS_REPAIR_ITEM_TRAIT);
                            typed_call!(
                                crate::dispatch::FAMILY,
                                0x0070_0320,
                                crate::dispatch::tile::set_int(
                                    e,
                                    crate::word_as(tile),
                                    crate::word_as(trait_id),
                                    crate::word_as(1u32)
                                )
                            );
                            let holder = menu_tile(e, 0x30);
                            let height = typed_call!(
                                crate::dispatch::FAMILY,
                                0x00a0_0e90,
                                crate::dispatch::tile::get_value_q(
                                    e,
                                    crate::word_as(holder),
                                    crate::word_as(0xfb0u32)
                                )
                            )
                            .addr();
                            let holder = menu_tile(e, 0x30);
                            let position = typed_call!(
                                crate::dispatch::FAMILY,
                                0x00a0_0e90,
                                crate::dispatch::tile::get_value_q(
                                    e,
                                    crate::word_as(holder),
                                    crate::word_as(0xfa2u32)
                                )
                            )
                            .addr();
                            typed_call!(
                                crate::dispatch::FAMILY,
                                0x00a0_9200,
                                crate::dispatch::tile::clear_actions(e, crate::word_as(height))
                            );
                            engine_core::typed_call!(
                                crate::dispatch::FAMILY,
                                0x00a0_9130,
                                crate::dispatch::tile_graph::add_reference_action(
                                    e,
                                    crate::word_as(height),
                                    crate::word_as(0x7d0u32),
                                    crate::word_as(tile),
                                    crate::word_as(0xfb0u32)
                                )
                            );
                            engine_core::typed_call!(
                                crate::dispatch::FAMILY,
                                0x00a0_9080,
                                crate::dispatch::tile_graph::value_add_action(
                                    e,
                                    crate::word_as(height),
                                    crate::word_as(0x7d2u32),
                                    crate::word_as(1.0f32.to_bits())
                                )
                            );
                            e.call(VALUE_CALCULATE, &args![height, 0u32]);
                            typed_call!(
                                crate::dispatch::FAMILY,
                                0x00a0_9200,
                                crate::dispatch::tile::clear_actions(e, crate::word_as(position))
                            );
                            engine_core::typed_call!(
                                crate::dispatch::FAMILY,
                                0x00a0_9130,
                                crate::dispatch::tile_graph::add_reference_action(
                                    e,
                                    crate::word_as(position),
                                    crate::word_as(0x7d0u32),
                                    crate::word_as(tile),
                                    crate::word_as(0xfa2u32)
                                )
                            );
                            e.call(VALUE_CALCULATE, &args![position, 0u32]);
                        } else if has_mods
                            || engine_core::typed_call!(
                                crate::forms::FAMILY,
                                0x004b_ddd0,
                                crate::forms::record_streams::item_change_get_worn(
                                    e,
                                    crate::word_as(item),
                                    crate::word_as(0u32)
                                )
                            )
                        {
                            let list = me(e) + REPAIR_LIST;
                            typed_call!(
                                crate::interface::FAMILY,
                                0x0071_a5c0,
                                crate::interface::item_list_box::list_box_remove_item(
                                    e,
                                    crate::word_as(list),
                                    crate::word_as(tile)
                                )
                            );
                        }
                    }
                }
            } else {
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, 0xcu32)
                )
                .addr();
                let item = if block != 0 {
                    let entry = node_item(e, node);
                    let form = e.mem.u32(entry.wrapping_add(8));
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004b_c550,
                        crate::forms::component_queries::item_change_item_change(
                            e,
                            crate::word_as(block),
                            crate::word_as(form),
                            crate::word_as(1u32)
                        )
                    )
                    .addr()
                } else {
                    0
                };
                let entry = node_item(e, node);
                let mut extra_node = e.mem.u32(entry);
                while extra_node != 0 && node_item(e, extra_node) != 0 {
                    let slot = extra_node;
                    let lists = e.mem.u32(item);
                    crate::forms::unplaced_a_005::prepend(e, lists, slot);
                    extra_node = e.mem.u32(extra_node.wrapping_add(4));
                }
                let name = typed_call!(
                    crate::forms::FAMILY,
                    0x004b_e2d0,
                    crate::forms::operations::item_change_get_full_name(e, crate::word_as(item))
                );
                let list = me(e) + REPAIR_LIST;
                typed_call!(
                    crate::interface::FAMILY,
                    0x0071_a320,
                    crate::interface::item_list_box::list_box_add_item(
                        e,
                        crate::word_as(list),
                        crate::word_as(item),
                        crate::word_as(name),
                        0u32,
                        engine_core::Ptr::new(0)
                    )
                );
            }
        }
        index += 1;
    }
}

/// This unit's native functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007b_5400, repair_menu_repair_menu(Ptr) -> Ptr),
        entry!(0x007b_54b0, repair_menu_get_class(Ptr) -> u32),
        entry!(0x007b_54c0, repair_menu_attach_tile_by_id(Ptr, i32, u32)),
        entry!(
            0x007b_54f0,
            repair_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x007b_5520, repair_menu_create() -> u32),
        entry!(0x007b_5720, fn_007b5720() -> u32),
        entry!(0x007b_5730, fn_007b5730(Ptr) -> bool),
        entry!(0x007b_5770, fn_007b5770(Ptr)),
        entry!(0x007b_57f0, repair_menu_init_func(u32, u32)),
        entry!(0x007b_5950, fn_007b5950(u32, u32) -> i32),
        entry!(0x007b_6970, repair_menu_show_error_message(Ptr, u32)),
        entry!(0x007b_6a00, repair_menu_do_leave(Ptr, i32, u32)),
        entry!(
            0x007b_6a50,
            repair_menu_do_gamepad_up_event(Ptr, u32, u32) -> bool
        ),
        entry!(0x007b_6fb0, repair_menu_reset_menu()),
        entry!(0x007b_5b40, repair_menu_do_click(Ptr, i32, u32)),
        entry!(0x007b_5d80, repair_menu_repair_item(Ptr, u32)),
        entry!(0x007b_6120, repair_menu_do_enter(Ptr, i32, u32)),
        entry!(0x007b_7020, repair_menu_init_repair_menu(u32)),
        entry!(0x007b_6aa0, repair_menu_update()),
    ]
}
