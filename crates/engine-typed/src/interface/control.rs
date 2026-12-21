//! Thread-local state, counters, and conditional operations.

use super::components::component_add_user_trait;
use super::components::component_delete_virtual;
use super::components::component_for_each;
use super::components::component_get_flag;
use super::components::component_hud_trait;
use super::components::component_menu_exists_with_flag;
use super::components::component_menu_flag;
use super::components::component_set_flag_2 as component_set_flag;
use super::components::component_set_int;
use super::components::component_set_int_3 as component_set_int_2;
use super::components::component_set_trait_from_int;
use super::components::component_show_texture;
use super::components::component_show_texture_2;
use super::components::component_word_at_four;
use super::framed::component_first_word;
use super::framed::component_hud_set_text;
use super::framed::component_user_trait;
use crate::native::Real;
use engine_core::x87::x87_step;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

fn component_tile_menu_id(e: &mut Engine, tile: u32) -> i32 {
    const ARGUMENT: u32 = 0xfaa;
    let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(ARGUMENT)); registers tile, ARGUMENT).f64();
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    ))
    .i32()
}

fn component_float_to_int(e: &mut Engine, value: f32) -> i32 {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, f64::from(value))
    ))
    .i32()
}

fn component_player_class(e: &mut Engine) -> u32 {
    const PLAYER: u32 = 0x011d_ea3c;
    let player = e.mem.u32(PLAYER);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0088_4350,
        crate::ai::actor_core_packages::class(e, crate::word_as(player))
    )
}

pub(super) fn component_float_trait(e: &mut Engine, tile: u32, trait_id: u32) -> f64 {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(trait_id)); registers tile, trait_id).f64()
}

pub(super) fn component_set_string(e: &mut Engine, tile: u32, trait_id: i32, text: u32) {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(trait_id), crate::word_as(text), crate::word_as(true)); words tile, trait_id, text, true);
}

pub(super) fn component_set_float_bits(e: &mut Engine, tile: u32, trait_id: u32, bits: u32) {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(trait_id), crate::word_as(bits), crate::word_as(true)); words tile, trait_id, bits, true);
}

pub(super) fn component_get_value(e: &mut Engine, tile: u32, trait_id: u32) -> u32 {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0f30,
        crate::dispatch::tile::get_value(e, crate::word_as(tile), crate::word_as(trait_id))
    )
    .addr()
}

fn component_hud_float(e: &mut Engine, hud_tile: u32, trait_id: u32) -> f32 {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(hud_tile), crate::word_as(trait_id))
    )
}

fn component_add_hud_fade(e: &mut Engine, hud_tile: u32) {
    const RECORD: u32 = 0x011d_9774;
    const GLOBAL: u32 = 0x0101_e568;
    const GLOBAL_2: u32 = 0x0101_62c0;
    const ARGUMENT: u32 = 0xfa9;
    const RECORD_2: u32 = 0x011f_6394;
    const ARGUMENT_2: u32 = 0x1004;
    let fade_setting = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(RECORD))
    );
    let alpha = (x87_step(f64::from(e.mem.f32(fade_setting))) * e.mem.f64(GLOBAL)).single();
    let duration = e.mem.f32(GLOBAL_2);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7c60,
        crate::dispatch::tile_graph::add_fade_control(
            e,
            crate::word_as(hud_tile),
            crate::word_as(ARGUMENT),
            crate::word_as(0.0f32),
            crate::word_as(alpha),
            crate::word_as(duration),
            crate::word_as(0u32)
        )
    );
    let now = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(RECORD_2))
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5c60,
        crate::interface::interface_manager::fn_00715c60(
            e,
            crate::word_as(hud_tile),
            crate::word_as(ARGUMENT_2),
            crate::word_as(now)
        )
    );
}

pub(super) fn component_hud_set_float(e: &mut Engine, hud_tile: u32, trait_id: u32, value: f32) {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(hud_tile), crate::word_as(trait_id), crate::word_as(value), 1u8); words hud_tile, trait_id, value, 1u32);
}

fn component_reminder_fade(
    e: &mut Engine,
    tile: u32,
    trait_id: u32,
    start: f32,
    end: f32,
    seconds: f32,
) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7c60,
        crate::dispatch::tile_graph::add_fade_control(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(start),
            crate::word_as(end),
            crate::word_as(seconds),
            crate::word_as(0u32)
        )
    );
}

fn component_player_value(e: &mut Engine, _slot: u32, id: u32) -> i32 {
    const PLAYER: u32 = 0x011d_ea3c;
    const STEP: u32 = 0xa4;
    const SLOT: u32 = 8;
    let player = e.mem.u32(PLAYER);
    e.vcall(player.wrapping_add(STEP), SLOT, &args![id]).i32()
}

fn component_player_value_2(e: &mut Engine, _slot: u32, id: u32) -> i32 {
    const PLAYER: u32 = 0x011d_ea3c;
    const STEP: u32 = 0xa4;
    const SLOT: u32 = 0x1c;
    let player = e.mem.u32(PLAYER);
    e.vcall(player.wrapping_add(STEP), SLOT, &args![id]).i32()
}

pub(super) fn component_set_float(e: &mut Engine, tile: u32, trait_id: u32, bits: u32) {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(trait_id), crate::word_as(bits), 1u8); words tile, trait_id, bits, 1u32);
}

pub(super) fn component_ftol(e: &mut Engine, value: f64) -> i32 {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    ))
    .i32()
}

pub(super) fn component_set_string_2(e: &mut Engine, tile: u32, trait_id: u32, text: u32) {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(trait_id), crate::word_as(text), 1u8); words tile, trait_id, text, 1u32);
}

pub(super) fn component_player_value_3(e: &mut Engine, index: u32) -> i32 {
    const PLAYER: u32 = 0x011d_ea3c;
    const STEP: u32 = 0xa4;
    const SLOT: u32 = 0x1c;
    let player = e.mem.u32(PLAYER);
    e.vcall(player.wrapping_add(STEP), SLOT, &args![index])
        .i32()
}

pub(super) fn component_set_button_culled(e: &mut Engine, button: u32, culled: bool) {
    const FIELD_8: u32 = 8;
    let object = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, button + FIELD_8)
    );
    engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(object), crate::word_as(u32::from(culled))); words object, u32::from(culled));
}

pub(super) fn component_hide_unchosen(e: &mut Engine, button: u32, index: i32) {
    const MENU_INSTANCE: u32 = 0x011d_a2c8;
    const FIELD_48: u32 = 0x48;
    const LIMIT: i32 = 8;
    const FIELD_4C: u32 = 0x4c;
    const STEP: i32 = 4;
    if ((engine_core::typed_call!(crate::game_update::FAMILY, 0x004b_71d0, crate::game_update::readers::platform_swap(e); registers ).u8() != 0)
        && ((e.mem.i32(e.mem.u32(MENU_INSTANCE) + FIELD_48)) == LIMIT))
        && (index != ((e.mem.i32(e.mem.u32(MENU_INSTANCE) + FIELD_4C)).wrapping_add(STEP)))
    {
        component_set_button_culled(e, button, true);
    }
}

fn component_set_pressed_option_value(e: &mut Engine, base: u32, value: i32) -> bool {
    const FIELD_C4: u32 = 0xc4;
    let option = e.mem.u32(base + FIELD_C4);
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::interface::FAMILY, 0x007b_3760, crate::interface::character_menus::menu_option_set_value(e, crate::word_as(Ptr::<()>::new(option)), crate::word_as(value)); inline)).bool()
}

pub(super) fn component_set_hidden(e: &mut Engine, node: u32, hidden: u32) {
    engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(node), crate::word_as(hidden)); words node, hidden);
}

fn component_hide_unselected(e: &mut Engine, item: u32, index: u32) {
    const SPECIAL_BOOK_MENU: u32 = 0x011d_aa38;
    const STATE: u32 = 0x48;
    const LIMIT: i32 = 8;
    const INDEX_STATE: u32 = 0x4c;
    const STEP: u32 = 4;
    const FIELD_8: u32 = 8;
    if (engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) && ((e.mem.i32(e.mem.u32(SPECIAL_BOOK_MENU) + STATE)) == LIMIT))
        && (index != ((e.mem.u32(e.mem.u32(SPECIAL_BOOK_MENU) + INDEX_STATE)).wrapping_add(STEP)))
    {
        let node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, item + FIELD_8)
        );
        component_set_hidden(e, node, 1);
    }
}

fn component_slider_ratio(e: &mut Engine, option: Ptr) -> f32 {
    const FIELD_14: u32 = 0x14;
    const FIELD_20: u32 = 0x20;
    let value = f64::from(i32::from_ne_bytes(
        (e.mem.u32(option.addr() + FIELD_14)).to_ne_bytes(),
    ));
    crate::native::to_float(
        value / (f64::from((e.mem.u32(option.addr() + FIELD_20)).wrapping_sub(1))),
    )
}

pub(super) fn component_setting_float(e: &mut Engine, setting: u32) -> f32 {
    let slot = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    e.mem.f32(slot)
}

fn component_slider_step_index(e: &mut Engine, scaled: f32) -> u32 {
    let stepped = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_d510,
        crate::forms::inventory_stacks::round_to_multiple(e, scaled, 1.0f32)
    ));
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, stepped)
    ))
    .u32()
}

fn component_store_slider_step_f64(e: &mut Engine, option: Ptr, offset: u32, ratio: f64) {
    const FIELD_20: u32 = 0x20;
    let last = f64::from((e.mem.u32(option.addr() + FIELD_20)).wrapping_sub(1));
    let step = component_slider_step_index(e, crate::native::to_float(last * ratio));
    e.mem.set_u32(option.addr() + offset, step);
}

fn component_store_slider_steps(e: &mut Engine, option: Ptr, first: f32, second: f32) {
    const ARGUMENT: u32 = 0x14;
    const ARGUMENT_2: u32 = 0x18;
    component_store_slider_step_f64(e, option, ARGUMENT, f64::from(first));
    component_store_slider_step_f64(e, option, ARGUMENT_2, f64::from(second));
}

fn component_range_value(min: f32, max: f32, ratio: f32) -> f32 {
    crate::native::to_float(((f64::from(max) - f64::from(min)) * f64::from(ratio)) + f64::from(min))
}

fn component_range_ratio(value: f64, min: f32, max: f32) -> f32 {
    crate::native::to_float((value - f64::from(min)) / (f64::from(max) - f64::from(min)))
}

fn component_audio_level_slider(
    e: &mut Engine,
    option: Ptr,
    min_setting: u32,
    max_setting: u32,
    index: u32,
    target: u32,
    default_setting: u32,
) {
    const ARGUMENT: u32 = 0x20;
    const ARGUMENT_2: u32 = 0x14;
    const ARGUMENT_3: u32 = 0x18;
    let min = component_setting_float(e, min_setting);
    let max = component_setting_float(e, max_setting);
    if component_menu_exists_with_flag(e, ARGUMENT) {
        let ratio = component_slider_ratio(e, option);
        let value = component_range_value(min, max, ratio);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_04f0,
            crate::cell_refs::reference_updates::tes_set_record_2(e, index, value)
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_d780,
            crate::cell_refs::lifecycle::teswater_query_setting_store_float(
                e,
                crate::word_as(target),
                crate::word_as(value)
            )
        );
    } else {
        let current = e
            .inline_helper()
            .call(0x007d_1d00, &args![i32::from_ne_bytes(index.to_ne_bytes())])
            .f32();
        let first = component_range_ratio(f64::from(current), min, max);
        component_store_slider_step_f64(e, option, ARGUMENT_2, f64::from(first));
        let default = component_setting_float(e, default_setting);
        let second = component_range_ratio(f64::from(default), min, max);
        component_store_slider_step_f64(e, option, ARGUMENT_3, f64::from(second));
    }
}

fn component_setting_range_slider(
    e: &mut Engine,
    option: Ptr,
    min_setting: u32,
    max_setting: u32,
    setting: u32,
    default_setting: u32,
) {
    const ARGUMENT: u32 = 0x20;
    const ARGUMENT_2: u32 = 0x14;
    const ARGUMENT_3: u32 = 0x18;
    let min = component_setting_float(e, min_setting);
    let max = component_setting_float(e, max_setting);
    if component_menu_exists_with_flag(e, ARGUMENT) {
        let ratio = component_slider_ratio(e, option);
        let value = component_range_value(min, max, ratio);
        let slot = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(setting))
        );
        e.mem.set_f32(slot, value);
    } else {
        let current = component_setting_float(e, setting);
        let first = component_range_ratio(f64::from(current), min, max);
        component_store_slider_step_f64(e, option, ARGUMENT_2, f64::from(first));
        let default = component_setting_float(e, default_setting);
        let second = component_range_ratio(f64::from(default), min, max);
        component_store_slider_step_f64(e, option, ARGUMENT_3, f64::from(second));
    }
}

pub(super) fn component_tile_value(e: &mut Engine, tile: Ptr, trait_id: u32) -> f64 {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(trait_id)); registers tile, trait_id).f64()
}

fn component_list_highlighted(e: &mut Engine, list: Ptr) -> u32 {
    const SLOT: u32 = 4;
    e.vcall(list.addr(), SLOT, &args![]).u32()
}

fn component_setting_float_2(e: &mut Engine, setting: u32) -> f64 {
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(value),
    )))
}

fn component_show_points(e: &mut Engine, base: u32) {
    const CURR_POINTS: u32 = 0x4c;
    const USER_TRAIT: u32 = 0x011d_af64;
    let value = e.mem.u32(base + CURR_POINTS);
    let trait_id = e.mem.u32(USER_TRAIT);
    let tile = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, base)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(value)
        )
    );
}

pub(crate) fn component_gamepad_in_use(e: &mut Engine) -> bool {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
}

fn component_milliseconds_as_float(e: &mut Engine) -> u32 {
    const TIME_GLOBALS: u32 = 0x011f_6394;
    let now = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(TIME_GLOBALS))
    );
    crate::native::to_float(f64::from(now)).to_bits()
}

pub(super) fn component_now_milliseconds(e: &mut Engine) -> u32 {
    const TIMER: u32 = 0x011f_6394;
    let ms = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(TIMER))
    );
    crate::native::to_float(f64::from(ms)).to_bits()
}

fn component_setting_float_3(e: &mut Engine, setting: u32) -> f64 {
    let address = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    engine_core::x87::x87_m32(e.mem.u32(address))
}

pub(super) fn component_terminal_geometry(e: &mut Engine) -> u32 {
    const HOLDER: u32 = 0x011d_b63c;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, HOLDER)
    )
}

// Typed from 007013e0
pub fn fadermanager_get_offset(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_C: u32 = 0xc;
    const FRAME_TIME_DIVISOR: u32 = 0x011a_c3a0;
    let numerator = e.mem.f32(this.addr() + FIELD_C);
    let divisor = e.mem.f32(FRAME_TIME_DIVISOR);
    crate::native::to_float(f64::from(numerator) / f64::from(divisor))
}

// Typed from 00709430
pub fn tes_object_weap_get_ammo_regen_rate(e: &mut Engine, weapon: Ptr, include_mod: bool) -> f64 {
    const FIELD_1A4: u32 = 0x1a4;
    const ARGUMENT: u32 = 6;
    let base = e.mem.f32(weapon.addr() + FIELD_1A4);
    if include_mod {
        let modifier = e
            .call(0x004b_cf60, &engine_core::args![weapon, ARGUMENT, 0u32])
            .f64();
        f64::from(crate::native::to_float(modifier + f64::from(base)))
    } else {
        f64::from(base)
    }
}

// Typed from 0070ee30
pub fn interfacemanager_read_global(e: &mut Engine) -> bool {
    const FLAGS_OWNER: u32 = 0x011d_aac0;
    const ARGUMENT: u32 = 0x8000;
    const ARGUMENT_2: u32 = 8;
    let flags_owner = e.mem.u32(FLAGS_OWNER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4080,
        crate::cell_refs::methods::get_offset_2(
            e,
            crate::word_as(flags_owner),
            crate::word_as(ARGUMENT)
        )
    ) && ({
        let flags_owner = e.mem.u32(FLAGS_OWNER);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_4080,
            crate::cell_refs::methods::get_offset_2(
                e,
                crate::word_as(flags_owner),
                crate::word_as(ARGUMENT_2)
            )
        )
    })
}

// Typed from 00713c00
pub fn interfacemanager_destruct(e: &mut Engine) {
    const TILE_LOCK: u32 = 0x011d_8c18;
    const DEFERRED_QUEUE: u32 = 0x011d_8b2c;
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(e, crate::word_as(TILE_LOCK), 0u32)
    );
    while !engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0076_b610,
        crate::scene::helpers::word_8_is_zero(e, crate::word_as(DEFERRED_QUEUE))
    ) {
        let object = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007b_5390,
            crate::dispatch::unplaced_a_011::list_pop_head(e, Ptr::new(DEFERRED_QUEUE))
        );
        if object != 0 {
            component_delete_virtual(e, object);
        }
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(TILE_LOCK))
    );
}

// Typed from 007157b0
pub fn interface_manager_clear_over_tile_target(e: &mut Engine, this: Ptr, leave: u8) {
    const P_OVER_TILE_TARGET: u32 = 0xcc;
    const P_OVER_TILE_MENU: u32 = 0xd0;
    const ARGUMENT: u32 = 0xfc3;
    const ARGUMENT_2: u32 = 0xfc7;
    let tile = e.mem.u32(this.byte_add(P_OVER_TILE_TARGET).addr());
    let menu = e.mem.u32(this.byte_add(P_OVER_TILE_MENU).addr());
    if ((leave != 0) && (menu != 0)) && (tile != 0) {
        component_set_int(e, tile, ARGUMENT, 0);
        component_set_int(e, tile, ARGUMENT_2, 0);
        let id = component_tile_menu_id(e, tile);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_7ef0,
            crate::interface::interface_manager_p2::interface_manager_do_leave(
                e,
                crate::word_as(this),
                crate::word_as(menu),
                crate::word_as(u32::from_ne_bytes(id.to_ne_bytes())),
                crate::word_as(tile)
            )
        );
    }
    e.mem.set_u32(this.byte_add(P_OVER_TILE_TARGET).addr(), 0);
    e.mem.set_u32(this.byte_add(P_OVER_TILE_MENU).addr(), 0);
}

// Typed from 00716910
pub fn interface_manager_tile_is_accepting_events(e: &mut Engine, this: Ptr, tile: u32) -> bool {
    const ARGUMENT: u32 = 0xfa7;
    const LIMIT: i32 = 0x66;
    const LIMIT_2: i32 = 0x1776;
    let top = e.inline_helper().call(0x0071_4f00, &args![this]).u32();
    let top_tile = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(top))
    );
    if top_tile == 0 {
        return true;
    }
    let value = component_float_trait(e, top_tile, ARGUMENT);
    let kind = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    ))
    .i32();
    if (kind == LIMIT) || (kind == LIMIT_2) {
        let own_menu = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3c90,
            crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
        )
        .addr();
        let top_menu = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3c90,
            crate::dispatch::tile_graph::get_menu(e, crate::word_as(top_tile))
        )
        .addr();
        if own_menu != top_menu {
            return false;
        }
    }
    true
}

// Typed from 00716aa0
pub fn interfacemanager_update_get_manager(e: &mut Engine, this: Ptr, width: i32) {
    const MAX_WIDTH: u32 = 0x14;
    const STEP: i32 = 5;
    e.mem
        .set_i32(this.byte_add(MAX_WIDTH).addr(), width.wrapping_sub(STEP));
    if e.mem.i32(this.byte_add(MAX_WIDTH).addr()) < 0 {
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        );
        let screen_width = f64::from(e.inline_helper().call(0x0071_5d40, &[]).f32());
        let limit = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, screen_width)
        ))
        .i32();
        e.mem.set_i32(this.byte_add(MAX_WIDTH).addr(), limit);
    }
}

// Typed from 00717230
pub fn interfacemanager_test_offset(e: &mut Engine, this: Ptr, text: u32) -> bool {
    const FIELD_18: u32 = 0x18;
    const GLOBAL: u32 = 0x0101_6970;
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    let font = e.mem.u32(this.addr() + FIELD_18);
    let unlimited = e.mem.f32(GLOBAL);
    let font_manager = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_d5b0,
        crate::scripts::fields::tesscriptfunctions_read_debug_line_array(e)
    );
    let width = e.with_stack(FRAME_BYTES, |e, size| {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_b020,
            crate::dispatch::text_layout::manager_calculate_string_dimensions(
                e,
                crate::word_as(font_manager),
                crate::word_as(size),
                crate::word_as(text),
                crate::word_as(font),
                crate::word_as(unlimited),
                crate::word_as(0u32)
            )
        );
        e.mem.f32(size.addr())
    });
    let width = component_float_to_int(e, width);
    width <= (e.mem.i32(this.addr() + FIELD_14))
}

// Typed from 00717740
pub fn interface_manager_set_cursor_alpha(e: &mut Engine, alpha: i32) {
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let object = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0045_cd60,
        engine_core::typed::leaf::word_at_28(e, manager)
    );
    let node = if object != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(object))
        )
    } else {
        0u32
    };
    if node == 0 {
        return;
    }
    let child = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_bc00,
        crate::multibound::getters::node_child(e, crate::word_as(node), 0u32)
    );
    if child == 0 {
        return;
    }
    let key = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_f350,
        crate::cell_refs::fields::bipedanim_return_constant_2(e)
    );
    let property = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, crate::word_as(child), crate::word_as(key))
    );
    if property != 0 {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_c9f0,
            crate::magic::lifecycle::bstempeffectsimpledecal_update_mark_changed(
                e,
                crate::word_as(property),
                crate::word_as(crate::native::to_float(f64::from(alpha)))
            )
        );
    }
}

// Typed from 00717820
pub fn interfacemanager_query_record(e: &mut Engine) -> f64 {
    const RECORD: u32 = 0x011d_8bc0;
    const RECORD_2: u32 = 0x011d_8bf0;
    let setting = if (engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_7b40,
        crate::interface::interface_cpp_p2::fn_00707b40(e)
    ) != 0)
    {
        RECORD
    } else {
        RECORD_2
    };
    let value = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(setting))
    );
    f64::from(e.mem.i32(value))
}

// Typed from 00726df0
pub fn recipe_menu_recipe_menu(e: &mut Engine, this: Ptr) -> Ptr {
    const RECIPE_MENU_VTABLE: u32 = 0x0107_048c;
    const RECIPE_LIST: u32 = 0x6c;
    const INGREDIENT_LIST: u32 = 0xa0;
    const CONDITIONAL_LIST: u32 = 0xd0;
    const TITLE_TEXT: u32 = 0x0106_ed20;
    const TITLE_TRAIT: u32 = 0x011d_8e98;
    const TABLE_TEXT: u32 = 0x0106_ed18;
    const TABLE_TRAIT: u32 = 0x011d_8e9c;
    const IS_RECIPE_SELECTED_TEXT: u32 = 0x0107_0474;
    const IS_RECIPE_SELECTED_TRAIT: u32 = 0x011d_8ea0;
    const SELECTED_RECIPE: u32 = 0x011d_8e94;
    const CURRENT_LIST: u32 = 0x9c;
    const CAN_MAKE: u32 = 0x011d_8ea8;
    const FILTER_SOUND: u32 = 0x68;
    const VALUE: u32 = 3;
    const TUTORIAL: u32 = 0x100;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c4a0,
        crate::dispatch::menu_lifetime::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), RECIPE_MENU_VTABLE);
    e.inline_helper().call(
        0x0072_99a0,
        &args![Ptr::<()>::new(this.addr() + RECIPE_LIST)],
    );
    e.inline_helper().call(
        0x0072_a7c0,
        &args![Ptr::<()>::new(this.addr() + INGREDIENT_LIST)],
    );
    e.inline_helper().call(
        0x0072_b210,
        &args![Ptr::<()>::new(this.addr() + CONDITIONAL_LIST)],
    );
    for (name, slot) in [
        (TITLE_TEXT, TITLE_TRAIT),
        (TABLE_TEXT, TABLE_TRAIT),
        (IS_RECIPE_SELECTED_TEXT, IS_RECIPE_SELECTED_TRAIT),
    ] {
        let id = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(name))
            )
            .to_ne_bytes(),
        );
        e.mem.set_u32(slot, id);
    }
    e.mem.set_u32(SELECTED_RECIPE, 0u32);
    e.mem
        .set_u32(this.addr() + CURRENT_LIST, this.addr() + RECIPE_LIST);
    e.mem.set_u32(CAN_MAKE, 0u32);
    let array = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_6f10,
        crate::interface::fields::recipemenu_return_constant_1(e)
    );
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(array), 1u8); words array, 1u32);
    e.mem.set_u32(this.addr() + FILTER_SOUND, VALUE);
    e.mem.set_u8(this.addr() + TUTORIAL, 0);
    this
}

// Typed from 00728420
pub fn recipe_menu_do_gamepad(e: &mut Engine, this: Ptr, code: u32, _unused_2: u32) -> bool {
    const RECIPE_MENU_CLASS: u32 = 0x435;
    const CASE: u32 = 3;
    const CASE_2: u32 = 4;
    const LIMIT: u32 = 4;
    const VALUE: u32 = 2;
    const SLOT: u32 = 0xc;
    const CASE_3: u32 = 0xd;
    const SLOT_2: u32 = 0x10;
    const ARGUMENT: u32 = 3;
    const INGREDIENTS_FOCUSED: u32 = 0x011d_8ea5;
    const CASE_4: u32 = 0xe;
    const ARGUMENT_2: u32 = 6;
    if !(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(
            e,
            crate::word_as(RECIPE_MENU_CLASS)
        )
    ) != 0)
    {
        return false;
    }
    match code {
        CASE | CASE_2 => {
            let id = if code != LIMIT { VALUE } else { 0u32 };
            e.vcall(this.addr(), SLOT, &args![id, 0u32]);
            true
        }
        CASE_3 => {
            e.vcall(this.addr(), SLOT_2, &args![ARGUMENT, 0u32]);
            e.mem.set_u8(INGREDIENTS_FOCUSED, 0u8);
            true
        }
        CASE_4 => {
            e.vcall(this.addr(), SLOT_2, &args![ARGUMENT_2, 0u32]);
            e.mem.set_u8(INGREDIENTS_FOCUSED, 1u8);
            true
        }
        _ => false,
    }
}

// Typed from 0073af90
pub fn book_menu_attach_tile_by_id(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    const CASE: i32 = 0xb;
    const P_TEXT_TILE: u32 = 0x28;
    const CASE_2: i32 = 0xc;
    const P_SCROLL_TILE: u32 = 0x2c;
    match id {
        CASE => e.mem.set_u32(this.byte_add(P_TEXT_TILE).addr(), tile),
        CASE_2 => e.mem.set_u32(this.byte_add(P_SCROLL_TILE).addr(), tile),
        _ => {}
    };
}

// Typed from 0073b430
pub fn bookmenu_get_step(e: &mut Engine, book: u32) -> u32 {
    const STEP: u32 = 0x94;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x4353_4544;
    e.vcall(book.wrapping_add(STEP), SLOT, &args![0u32, RECORD])
        .u32()
}

// Typed from 007537b0
pub fn char_gen_menu_close(e: &mut Engine) {
    const CHAR_GEN_MENU: u32 = 0x011d_920c;
    const E_ITEM_TYPE: u32 = 0x28;
    const ITEM_LIST: u32 = 0x58;
    const APPLY_VALUES_CALLBACK: u32 = 0x0075_4460;
    const FIELD_1: i32 = 1;
    const TAG_SKILLS_CALLBACK: u32 = 0x0075_4530;
    const TRAIT_0X1772: i32 = 0x1772;
    if e.mem.u32(CHAR_GEN_MENU) == 0 {
        return;
    }
    if e.mem
        .i32(((Ptr::<()>::new(e.mem.u32(CHAR_GEN_MENU))).byte_add(E_ITEM_TYPE)).addr())
        == 0
    {
        let list = e.mem.u32(CHAR_GEN_MENU).wrapping_add(ITEM_LIST);
        component_for_each(e, list, APPLY_VALUES_CALLBACK);
    } else {
        let mut index = 0i32;
        loop {
            component_player_class(e);
            let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_9660,
                crate::scripts::fields::tesscriptfunctions_return_constant(e)
            ))
            .i32();
            if index >= count {
                break;
            }
            let class = component_player_class(e);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_6e80,
                crate::forms::components::tes_class_set_tag_skill(
                    e,
                    crate::word_as(class),
                    crate::word_as(index),
                    crate::word_as(-1)
                )
            );
            index += FIELD_1;
        }
        let list = e.mem.u32(CHAR_GEN_MENU).wrapping_add(ITEM_LIST);
        component_for_each(e, list, TAG_SKILLS_CALLBACK);
    }
    let tile = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, e.mem.u32(CHAR_GEN_MENU))
    );
    component_set_trait_from_int(e, tile, TRAIT_0X1772, 1);
    let menu = e.mem.u32(CHAR_GEN_MENU);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_d910,
        crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(menu))
    );
}

// Typed from 00753870
pub fn char_gen_menu_do_enter(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    const CASE: i32 = 8;
    const CASE_2: i32 = 9;
    const TRAIT_LIST_INDEX: u32 = 0xfac;
    const F_PREV_HIGHLIGHT_INDEX: u32 = 0x50;
    const ITEM_LIST: u32 = 0x58;
    const ARGUMENT: u32 = 0x34;
    const TRAIT_IMAGE: i32 = 0xfcc;
    const ARGUMENT_2: u32 = 0x38;
    const TRAIT_STRING: i32 = 0xfc4;
    const TRAIT_VISIBLE: i32 = 0xfa3;
    const ARGUMENT_3: u32 = 4;
    const CASE_3: i32 = 0xa;
    const CASE_4: i32 = 0xb;
    const SLOT: u32 = 0;
    const SLOT_2: u32 = 0x10;
    const ARGUMENT_4: u32 = 8;
    match id {
        CASE | CASE_2 => {
            let index = component_float_trait(e, tile, TRAIT_LIST_INDEX);
            let previous =
                engine_core::x87::x87_m32(e.mem.u32(this.byte_add(F_PREV_HIGHLIGHT_INDEX).addr()));
            if previous == index {
                return;
            }
            let list = this.addr() + ITEM_LIST;
            let value = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007e_1110,
                crate::interface::stats_menu::fn_007e1110(
                    e,
                    crate::word_as(list),
                    crate::word_as(tile)
                )
            );
            let icon = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0066_e9f0,
                crate::forms::actorvalue::actor_value_get_actor_value_icon(
                    e,
                    crate::word_as(value)
                )
            );
            let target = {
                let menu = this.addr();
                e.mem.u32(menu.wrapping_add(ARGUMENT))
            };
            component_set_string(e, target, TRAIT_IMAGE, icon);
            let value = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007e_1110,
                crate::interface::stats_menu::fn_007e1110(
                    e,
                    crate::word_as(list),
                    crate::word_as(tile)
                )
            );
            let description = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0066_e9b0,
                crate::forms::actorvalue::actor_value_get_actor_value_desc(
                    e,
                    crate::word_as(value)
                )
            );
            let target = {
                let menu = this.addr();
                e.mem.u32(menu.wrapping_add(ARGUMENT_2))
            };
            component_set_string(e, target, TRAIT_STRING, description);
            let target = {
                let menu = this.addr();
                e.mem.u32(menu.wrapping_add(ARGUMENT))
            };
            component_set_trait_from_int(e, target, TRAIT_VISIBLE, 1);
            let target = {
                let menu = this.addr();
                e.mem.u32(menu.wrapping_add(ARGUMENT_2))
            };
            component_set_trait_from_int(e, target, TRAIT_VISIBLE, 1);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_6f30,
                crate::interface::interface_cpp_p2::interface_play_menu_sound(
                    e,
                    crate::word_as(ARGUMENT_3)
                )
            );
            let index = component_float_trait(e, tile, TRAIT_LIST_INDEX);
            e.mem.set_u32(
                this.byte_add(F_PREV_HIGHLIGHT_INDEX).addr(),
                crate::native::to_float(index).to_bits(),
            );
        }
        CASE_3 | CASE_4 => {
            let parent = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0045_cd60,
                engine_core::typed::leaf::word_at_28(e, tile)
            );
            e.vcall(this.addr() + ITEM_LIST, SLOT, &args![parent]);
            let parent = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0045_cd60,
                engine_core::typed::leaf::word_at_28(e, tile)
            );
            e.vcall(this.addr(), SLOT_2, &args![ARGUMENT_4, parent]);
        }
        _ => {}
    };
}

// Typed from 00754330
pub fn chargenmenu_update_ftol(e: &mut Engine, tile: u32, _unused_1: u32) {
    const CHAR_GEN_MENU: u32 = 0x011d_920c;
    const B_ONLY_ADD_VALUES: u32 = 0x54;
    const TRAIT_BASE_VALUE: u32 = 0x011d_9210;
    const TRAIT_SECOND_VALUE: u32 = 0x011d_9214;
    const ONE_DOUBLE: u32 = 0x0101_2070;
    const I_CURR_POINTS: u32 = 0x48;
    const TRAIT_ADDED_VALUE: u32 = 0x011d_9224;
    if e.mem.u32(CHAR_GEN_MENU) == 0 {
        return;
    }
    let menu = Ptr::<()>::new(e.mem.u32(CHAR_GEN_MENU));
    if e.mem.u8(menu.byte_add(B_ONLY_ADD_VALUES).addr()) == 0 {
        let base_trait = e.mem.u32(TRAIT_BASE_VALUE);
        let base = component_float_trait(e, tile, base_trait);
        let second_trait = e.mem.u32(TRAIT_SECOND_VALUE);
        let second = component_float_trait(e, tile, second_trait);
        let sum =
            (crate::native::Main24::narrow(second) + crate::native::Main24::narrow(base)).wide();
        let value = (crate::native::Main24::narrow(sum)
            - crate::native::Main24::narrow(e.mem.f64(ONE_DOUBLE)))
        .wide();
        let points = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, value)
        ))
        .i32();
        let menu = Ptr::<()>::new(e.mem.u32(CHAR_GEN_MENU));
        let spent = e.mem.i32(menu.byte_add(I_CURR_POINTS).addr());
        e.mem.set_i32(
            menu.byte_add(I_CURR_POINTS).addr(),
            points.wrapping_add(spent),
        );
    }
    let added = e.mem.u32(TRAIT_ADDED_VALUE);
    component_set_float_bits(e, tile, added, 0);
    let menu = Ptr::<()>::new(e.mem.u32(CHAR_GEN_MENU));
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_45a0,
        crate::interface::control::char_gen_menu_set_display_string(
            e,
            crate::word_as(menu),
            crate::word_as(tile)
        ); inline);
}

// Typed from 00754460
pub fn chargenmenu_invoke_player_set_value(e: &mut Engine, tile: u32, value: u32) {
    const CHAR_GEN_MENU: u32 = 0x011d_920c;
    const B_ONLY_ADD_VALUES: u32 = 0x54;
    const E_ITEM_TYPE: u32 = 0x28;
    const PLAYER: u32 = 0x011d_ea3c;
    const STEP: u32 = 0xa4;
    const SLOT: u32 = 0;
    const TRAIT_ADDED_VALUE: u32 = 0x011d_9224;
    const SLOT_2: u32 = 0x394;
    const TRAIT_BASE_VALUE: u32 = 0x011d_9210;
    let adds_only = (e.mem.u32(CHAR_GEN_MENU) != 0)
        && ({
            let menu = Ptr::<()>::new(e.mem.u32(CHAR_GEN_MENU));
            (e.mem.u8(menu.byte_add(B_ONLY_ADD_VALUES).addr()) != 0)
                && (e.mem.i32(menu.byte_add(E_ITEM_TYPE).addr()) == 0)
        });
    if adds_only {
        let player = e.mem.u32(PLAYER);
        let current = e
            .vcall(player.wrapping_add(STEP), SLOT, &args![value])
            .i32();
        let added_trait = e.mem.u32(TRAIT_ADDED_VALUE);
        let added = component_float_trait(e, tile, added_trait);
        let sum = engine_core::x87::x87_quiet_bits(
            crate::native::to_float(
                (crate::native::Main24::narrow(added)
                    + crate::native::Main24::narrow(f64::from(current)))
                .wide(),
            )
            .to_bits(),
        );
        let player = e.mem.u32(PLAYER);
        e.vcall(player, SLOT_2, &args![value, sum]);
    } else {
        let base_trait = e.mem.u32(TRAIT_BASE_VALUE);
        let base = component_float_trait(e, tile, base_trait);
        let added_trait = e.mem.u32(TRAIT_ADDED_VALUE);
        let added = component_float_trait(e, tile, added_trait);
        let sum = engine_core::x87::x87_quiet_bits(
            crate::native::to_float(
                (crate::native::Main24::narrow(added) + crate::native::Main24::narrow(base)).wide(),
            )
            .to_bits(),
        );
        let player = e.mem.u32(PLAYER);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_a850,
            crate::ai::player_character::fn_0093a850(
                e,
                crate::word_as(player),
                crate::word_as(value),
                crate::word_as(sum)
            )
        );
    }
}

// Typed from 00754530
pub fn char_gen_menu_tag_skills_func(e: &mut Engine, tile: u32, value: u32) {
    const TRAIT_LIST_INDEX: u32 = 0xfac;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const TAG_SKILL_INDEX: u32 = 0x011d_92a0;
    const TRAIT_TAGGED: u32 = 0x011d_9220;
    let index = component_float_trait(e, tile, TRAIT_LIST_INDEX);
    if index == e.mem.f64(ZERO_DOUBLE) {
        e.mem.set_u32(TAG_SKILL_INDEX, 0u32);
    }
    let tagged = e.mem.u32(TRAIT_TAGGED);
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(tagged))
    ) {
        let slot = e.mem.u32(TAG_SKILL_INDEX);
        let class = component_player_class(e);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_6e80,
            crate::forms::components::tes_class_set_tag_skill(
                e,
                crate::word_as(class),
                crate::word_as(slot),
                crate::word_as(value)
            )
        );
        let slot = e.mem.u32(TAG_SKILL_INDEX);
        e.mem.set_u32(TAG_SKILL_INDEX, slot.wrapping_add(1));
    }
}

// Typed from 007545a0
pub fn char_gen_menu_set_display_string(e: &mut Engine, this: Ptr, tile: u32) {
    const TRAIT_BASE_VALUE: u32 = 0x011d_9210;
    const TRAIT_SECOND_VALUE: u32 = 0x011d_9214;
    const TRAIT_ADDED_VALUE: u32 = 0x011d_9224;
    const E_ITEM_TYPE: u32 = 0x28;
    const ARGUMENT: i32 = 0xa;
    const ARGUMENT_2: i32 = 0x64;
    const FRAME_BYTES: u32 = 0x10;
    const ARGUMENT_3: u32 = 0x10;
    const DISPLAY_FORMAT: u32 = 0x0102_0764;
    const DISPLAY_TRAIT_NAME: u32 = 0x0107_1cb8;
    let base_trait = e.mem.u32(TRAIT_BASE_VALUE);
    let base = component_float_trait(e, tile, base_trait);
    let second_trait = e.mem.u32(TRAIT_SECOND_VALUE);
    let second = component_float_trait(e, tile, second_trait);
    let sum = (crate::native::Main24::narrow(second) + crate::native::Main24::narrow(base)).wide();
    let added_trait = e.mem.u32(TRAIT_ADDED_VALUE);
    let added = component_float_trait(e, tile, added_trait);
    let total = (crate::native::Main24::narrow(added) + crate::native::Main24::narrow(sum)).wide();
    let mut value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, total)
    ))
    .i32();
    match e.mem.i32(this.byte_add(E_ITEM_TYPE).addr()) {
        0 => {
            let low = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0064_7b70,
                crate::forms::methods::object_get_3(e, crate::word_as(value), crate::word_as(1i32))
            );
            value = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004a_8f20,
                crate::forms::methods::object_get_2(
                    e,
                    crate::word_as(low),
                    crate::word_as(ARGUMENT)
                )
            );
        }
        1 => {
            let low = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0064_7b70,
                crate::forms::methods::object_get_3(e, crate::word_as(value), crate::word_as(0i32))
            );
            value = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004a_8f20,
                crate::forms::methods::object_get_2(
                    e,
                    crate::word_as(low),
                    crate::word_as(ARGUMENT_2)
                )
            );
        }
        _ => {}
    };
    e.with_stack(FRAME_BYTES, |e, buffer| {
        e.call(
            0x0040_6d00,
            &args![buffer, ARGUMENT_3, DISPLAY_FORMAT, value],
        );
        let display = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(DISPLAY_TRAIT_NAME),
                crate::word_as(-1)
            )
        );
        component_set_string(e, tile, display, buffer.addr());
    });
}

// Typed from 007577f0
pub fn computers_menu_computers_menu(e: &mut Engine, this: Ptr) -> Ptr {
    const COMPUTERS_MENU_VTABLE: u32 = 0x0107_2004;
    const STEP: u32 = 0x68;
    const STEP_2: u32 = 0x98;
    const STEP_3: u32 = 0xb4;
    const STEP_4: u32 = 0xc4;
    const ARGUMENT: u32 = 0xc;
    const ARGUMENT_2: u32 = 3;
    const SOUND_HANDLE_CONSTRUCTOR: u32 = 0x0041_a250;
    const SOUND_HANDLE_DESTRUCTOR: u32 = 0x0048_3710;
    const STEP_5: u32 = 0x28;
    const ARGUMENT_3: u32 = 0x40;
    const ARGUMENT_4: u32 = 0xe8;
    const ARGUMENT_5: u32 = 0xec;
    const ARGUMENT_6: u32 = 0x0075_9030;
    const ARGUMENT_7: u32 = 0xf0;
    const ARGUMENT_8: u32 = 0x0075_90c0;
    const ARGUMENT_9: u32 = 0xf4;
    const ARGUMENT_10: u32 = 0x0075_9470;
    const ARGUMENT_11: u32 = 0xf8;
    const SOUND_FAN_HUM: u32 = 0x0107_1fec;
    const FLAGS: u32 = 0x31;
    const FIELD_C4: u32 = 0xc4;
    const SOUND_CHAR_SCROLL: u32 = 0x0107_1fd8;
    const FLAGS_2: u32 = 0x21;
    const FIELD_D0: u32 = 0xd0;
    const SOUND_CHAR_ENTER: u32 = 0x0107_1fc4;
    const FIELD_DC: u32 = 0xdc;
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_A0: u32 = 0xa0;
    const FIELD_A4: u32 = 0xa4;
    const FIELD_A8: u32 = 0xa8;
    const FIELD_AC: u32 = 0xac;
    const FIELD_B0: u32 = 0xb0;
    const FIELD_BC: u32 = 0xbc;
    const STEP_6: u32 = 0xc0;
    let this = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c4a0,
        crate::dispatch::menu_lifetime::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.wrapping_add(0), COMPUTERS_MENU_VTABLE);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_9f90,
        crate::interface::operations::computersmenu_construct(
            e,
            crate::word_as(Ptr::<()>::new(this.wrapping_add(STEP)))
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this.wrapping_add(STEP_2)))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(
            e,
            crate::word_as(this.wrapping_add(STEP_3))
        )
    );
    e.call(
        0x00ec_782f,
        &args![
            this.wrapping_add(STEP_4),
            ARGUMENT,
            ARGUMENT_2,
            SOUND_HANDLE_CONSTRUCTOR,
            SOUND_HANDLE_DESTRUCTOR
        ],
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.wrapping_add(STEP_5)),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_3)
        )
    );
    let manager = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_96d0,
        crate::interface::operations::computers_menu_animating_text_manager_get_instance(e)
    );
    e.mem.set_u32(this.wrapping_add(ARGUMENT_4), manager);
    e.mem.set_u32(this.wrapping_add(ARGUMENT_5), ARGUMENT_6);
    e.mem.set_u32(this.wrapping_add(ARGUMENT_7), ARGUMENT_8);
    e.mem.set_u32(this.wrapping_add(ARGUMENT_9), ARGUMENT_10);
    e.mem.set_u32(this.wrapping_add(ARGUMENT_11), 0);
    let audio = engine_core::typed_call!(
        crate::audio::FAMILY,
        0x00ad_9060,
        crate::audio::bsaudiomanager::bs_audio_manager_q_instance(e)
    )
    .addr();
    for (name, flags, offset) in [
        (SOUND_FAN_HUM, FLAGS, FIELD_C4),
        (SOUND_CHAR_SCROLL, FLAGS_2, FIELD_D0),
        (SOUND_CHAR_ENTER, FLAGS_2, FIELD_DC),
    ] {
        e.with_stack(FRAME_BYTES, |e, handle| {
            let sound = engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ae_5680, crate::bs_audio::bsaudiomanager::bs_audio_manager_get_sound_handle_by_name(e,crate::word_as(audio),crate::word_as(handle),crate::word_as(name),crate::word_as(flags)); registers audio, handle, name, flags)
                .u32();
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8900,
                crate::extra_data::access::sound_handle_copy(
                    e,
                    crate::word_as(this.wrapping_add(offset)),
                    crate::word_as(sound)
                )
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
            );
        });
    }
    for offset in [FIELD_A0, FIELD_A4, FIELD_A8, FIELD_AC, FIELD_B0, FIELD_BC] {
        e.mem.set_u32(this.wrapping_add(offset), 0);
    }
    e.mem.set_u8(this.wrapping_add(STEP_6), 0);
    Ptr::<()>::new(this)
}

// Typed from 00759560
pub fn computers_menu_redisplay(e: &mut Engine, tile: u32, item: u32) {
    const FRAME_BYTES: u32 = 8;
    const PROMPT_TEXT: u32 = 0x0107_2118;
    const ENABLED_TEXT: u32 = 0x0107_0244;
    const STEP: u32 = 0x64;
    const VALUE: u32 = 2;
    const SETTING_BACK: u32 = 0x011d_2cb8;
    const TRAIT_0XFD6: u32 = 0xfd6;
    const TRAIT_VISIBLE: u32 = 0xfa3;
    const TRAIT_0X1004: u32 = 0x1004;
    if tile == 0 {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, line| {
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_c0e0, crate::magic::lifecycle::construct(e, crate::word_as(line), crate::word_as(PROMPT_TEXT)));
        let mut state = 1u32;
        let mut show = true;
        let enabled = component_add_user_trait(e, ENABLED_TEXT);
        component_set_int(e, tile, enabled, 0);
        if (item != 0)
            && engine_core::typed_call!(crate::scripts::FAMILY, 0x0068_0c30, crate::scripts::condition::condition_is_true(e, crate::word_as(item.wrapping_add(STEP)), 0u32, 0u32))
        {
            if engine_core::typed_call!(crate::interface::FAMILY, 0x0075_8a60, crate::interface::fields::computersmenu_test_bit_2_at_74(e, crate::word_as(Ptr::<()>::new(item)))) {
                state = VALUE;
                engine_core::typed_call!(crate::interface::FAMILY, 0x0075_83b0, crate::interface::methods::computersmenu_clear_step(e, crate::word_as(Ptr::<()>::new(item)), crate::word_as(0u8)); words Ptr::<()>::new(item), 0u8);
            }
            let text = component_first_word(e, item);
            engine_core::typed_call!(crate::magic::FAMILY, 0x0040_4820, crate::magic::operations::bs_string_append(e, crate::word_as(line), crate::word_as(text)));
        } else {
            if item == 0 {
                let back = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(SETTING_BACK)));
                engine_core::typed_call!(crate::magic::FAMILY, 0x0040_4820, crate::magic::operations::bs_string_append(e, crate::word_as(line), crate::word_as(back)));
            } else {
                show = false;
            }
        }
        component_set_int(e, tile, TRAIT_0XFD6, state);
        if show {
            let visible = component_get_value(e, tile, TRAIT_VISIBLE);
            let value = component_get_value(e, tile, TRAIT_0X1004);
            let text = component_first_word(e, line.addr());
            let manager = engine_core::typed_call!(crate::interface::FAMILY, 0x0075_96d0, crate::interface::operations::computers_menu_animating_text_manager_get_instance(e));
            engine_core::typed_call!(crate::interface::FAMILY, 0x0075_9da0, crate::interface::framed::computers_menu_animating_text_manager_add_item(e, crate::word_as(Ptr::<()>::new(manager)), crate::word_as(text), crate::word_as(value), crate::word_as(visible), crate::word_as(-1)); inline);
        }
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37d0, crate::magic::lifecycle::destruct(e, crate::word_as(line)));
    });
}

// Typed from 0075cf70
pub fn container_menu_do_leave(e: &mut Engine, this: Ptr, _unused_0: u32, _unused_1: u32) {
    const FIELD_5C: u32 = 0x5c;
    const FIELD_58: u32 = 0x58;
    const FIELD_4C: u32 = 0x4c;
    const TRAIT_VISIBLE: i32 = 0xfa3;
    for offset in [FIELD_5C, FIELD_58, FIELD_4C] {
        let tile = {
            let object = this.addr();
            e.mem.u32(object.wrapping_add(offset))
        };
        component_set_trait_from_int(e, tile, TRAIT_VISIBLE, 0);
    }
}

// Typed from 0075e0b0
pub fn container_menu_pickpocket_check(e: &mut Engine, this: Ptr, target: u32, value: i32) -> bool {
    const SLOT: u32 = 0x230;
    const STEP: u32 = 0xa4;
    const SLOT_2: u32 = 8;
    const ARGUMENT: u32 = 0x2a;
    const PLAYER: u32 = 0x011d_ea3c;
    const SLOT_3: u32 = 0x47c;
    const ARGUMENT_2: u32 = 0x64;
    const PLB_CURR_LISTBOX: u32 = 0xf8;
    const CONTAINER: u32 = 0xc8;
    const B_PICK_POCKET_TALLIED: u32 = 0x88;
    const ARGUMENT_3: u32 = 0xd;
    const MESSAGE_TIME: u32 = 0x0101_62c0;
    const SETTING_CAUGHT_MESSAGE: u32 = 0x011d_3f94;
    const ARGUMENT_4: u32 = 2;
    const B_PICKPOCKET_FAIL: u32 = 0x89;
    const STEP_2: u32 = 0x100;
    const SLOT_4: u32 = 0xc;
    const ARGUMENT_5: u32 = 0x17;
    const LIMIT: u32 = 2;
    const LIMIT_2: u32 = 4;
    const SETTING_KARMA: u32 = 0x011c_de20;
    if ((target == 0) || (value <= 0)) || e.vcall(target, SLOT, &args![]).bool() {
        return true;
    }
    let mut passed = true;
    let amount = crate::native::to_float(f64::from(value)).to_bits();
    let target_value = e
        .vcall(target.wrapping_add(STEP), SLOT_2, &args![ARGUMENT])
        .u32();
    let player = e.mem.u32(PLAYER);
    let player_value = e
        .call(0x0066_ef20, &args![player.wrapping_add(STEP), ARGUMENT])
        .u32();
    let chance = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_3400,
        crate::forms::unplaced_a_009::calculate_pickpocket_chance(
            e,
            player_value as i32,
            target_value as i32,
            f32::from_bits(amount)
        )
    ) as u32;
    let player = e.mem.u32(PLAYER);
    e.vcall(player, SLOT_3, &args![ARGUMENT, 1u32]);
    let random = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_6c00,
        crate::forms::methods::bgsdestructibleobjectform_initialize_globals(e)
    )
    .addr();
    let roll = engine_core::typed_call!(crate::bs_core::FAMILY, 0x00aa_5230, crate::bs_core::bsrandom::bs_random_unsigned_int(e,crate::word_as(random),crate::word_as(ARGUMENT_2)); registers random, ARGUMENT_2).u32();
    if roll < chance {
        if (e.mem.u32(this.byte_add(PLB_CURR_LISTBOX).addr())
            == this.addr().wrapping_add(CONTAINER))
            && (e.mem.u8(this.byte_add(B_PICK_POCKET_TALLIED).addr()) == 0)
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004d_5c60,
                crate::forms::operations::misc_stat_manager_increment(
                    e,
                    crate::word_as(ARGUMENT_3)
                )
            );
            e.mem.set_u8(this.byte_add(B_PICK_POCKET_TALLIED).addr(), 1);
        }
    } else {
        let player = e.mem.u32(PLAYER);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008c_00e0,
            crate::ai::actor_p7::alarm_crime_1(
                e,
                crate::word_as(player),
                crate::word_as(target),
                0u32,
                0u32
            )
        );
        let time = engine_core::x87::x87_quiet_bits(e.mem.u32(MESSAGE_TIME));
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(SETTING_CAUGHT_MESSAGE))
        );
        e.call(
            0x0070_52f0,
            &args![text, ARGUMENT_4, 0u32, 0u32, time, 0u32],
        );
        passed = false;
        e.mem.set_u8(this.byte_add(B_PICKPOCKET_FAIL).addr(), 1);
    }
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(target))
    );
    let base = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(target))
    )
    .wrapping_add(STEP_2);
    let karma = e.vcall(base, SLOT_4, &args![ARGUMENT_5]).f64();
    let alignment = e
        .call(
            0x0047_e040,
            &args![crate::native::to_float(karma).to_bits()],
        )
        .u32();
    if (alignment != LIMIT) && (alignment != LIMIT_2) {
        let setting = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SETTING_KARMA))
        );
        let reward = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
            e.mem.u32(setting),
        )));
        let reward = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, reward)
        ))
        .u32();
        let player = e.mem.u32(PLAYER);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0094_fd30,
            crate::ai::player_character_p2::player_character_reward_karma(
                e,
                crate::word_as(player),
                crate::word_as(reward)
            )
        );
    }
    passed
}

// Typed from 007628c0
pub fn dialog_menu_do_gamepad(e: &mut Engine, this: Ptr, button: i32, _unused_2: u32) -> bool {
    const DIALOG_MENU_CLASS: u32 = 0x3f1;
    const LIMIT: i32 = 9;
    const SHOWING_TEXT_TRAIT: u32 = 0x011d_9500;
    const SLOT: u32 = 0xc;
    const FIELD_40: u32 = 0x40;
    const SLOT_2: u32 = 4;
    if !(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(
            e,
            crate::word_as(DIALOG_MENU_CLASS)
        )
    ) != 0)
    {
        return false;
    }
    if button != LIMIT {
        return false;
    }
    let showing = e.mem.u32(SHOWING_TEXT_TRAIT);
    let tile = {
        let menu = this.addr();
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, menu)
        )
    };
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(showing))
    ) {
        e.vcall(this.addr(), SLOT, &args![0u32, 0u32]);
    } else {
        let list_box = this.addr() + FIELD_40;
        let tile = e.vcall(list_box, SLOT_2, &args![]).u32();
        e.vcall(this.addr(), SLOT, &args![u32::MAX, tile]);
    }
    true
}

// Typed from 007700f0
pub fn hudmainmenu_update_offset(e: &mut Engine, player: Ptr, target: Ptr) -> f64 {
    const FIELD_A4: u32 = 0xa4;
    const SLOT: u32 = 0xc;
    const ARGUMENT: u32 = 0x4c;
    const SLOT_2: u32 = 0x148;
    const GLOBAL: u32 = 0x011c_a278;
    const FRAME_BYTES: u32 = 8;
    const ARGUMENT_2: u32 = 0x3a;
    const FIELD_4: u32 = 4;
    const ARGUMENT_3: u32 = 0x38;
    if player.is_null() || target.is_null() {
        return 0.0f64;
    }
    let base = e
        .vcall(target.addr() + FIELD_A4, SLOT, &args![ARGUMENT])
        .f32();
    let base = engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, crate::word_as(base), 0.0f32)
    );
    let process = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, player)
    );
    let acquired = e.vcall(process, SLOT_2, &args![]).u32();
    let form = if acquired == 0 {
        e.mem.u32(GLOBAL)
    } else {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, acquired)
        )
    };
    e.with_stack(FRAME_BYTES, |e, storage| {
        e.mem.set_f32(storage.addr(), 0.0f32);
        e.call(
            0x005e_58f0,
            &args![ARGUMENT_2, player, form, target, storage],
        );
        e.mem.set_f32(storage.addr() + FIELD_4, 0.0f32);
        e.call(
            0x005e_58f0,
            &args![ARGUMENT_3, target, player, form, storage.addr() + FIELD_4],
        );
        let adjusted = crate::native::to_float(
            (f64::from(base) - f64::from(e.mem.f32(storage.addr())))
                + (f64::from(e.mem.f32(storage.addr() + FIELD_4))),
        );
        let clamped = engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(e, 0.0f32, crate::word_as(adjusted))
        );
        f64::from(clamped)
    })
}

// Typed from 007728f0
pub fn hud_main_menu_set_region_text(e: &mut Engine, region: Ptr) {
    const GLOBAL: u32 = 0x011d_96c0;
    const FIELD_108: u32 = 0x108;
    const GLOBAL_2: u32 = 0x011d_9aec;
    const ARGUMENT: u32 = 0xf;
    const FIELD_28: u32 = 0x28;
    const STEP: u32 = 4;
    const ARGUMENT_2: u32 = 0x10;
    const ARGUMENT_3: u32 = 0xfa9;
    const ARGUMENT_4: u32 = 0xfc4;
    const FIELD_4: u32 = 4;
    const RECORD: u32 = 0x0107_3474;
    if e.mem.u32(GLOBAL) == 0 {
        return;
    }
    let enabled = (e.mem.u8(region.addr() + FIELD_108)) != 0;
    let region_id = e.mem.u32(region.addr());
    if enabled && (region_id == e.mem.u32(GLOBAL_2)) {
        return;
    }
    if enabled {
        e.mem.set_u32(GLOBAL_2, region_id);
    }
    let region_tile = e.mem.u32((e.mem.u32(GLOBAL) + FIELD_28) + ARGUMENT * STEP);
    let display_tile = e
        .mem
        .u32((e.mem.u32(GLOBAL) + FIELD_28) + ARGUMENT_2 * STEP);
    let has_previous_text = if component_hud_float(e, region_tile, ARGUMENT_3) != 0.0f32 {
        let old_text = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11f0,
            crate::dispatch::tile::get_string(
                e,
                crate::word_as(region_tile),
                crate::word_as(ARGUMENT_4)
            )
        )
        .addr();
        (engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_8b20,
            crate::dispatch::forward::forward_strcmp(
                e,
                crate::word_as(region.addr() + FIELD_4),
                crate::word_as(old_text)
            )
        )) != 0
    } else {
        false
    };
    if (((e.mem.u8(region.addr() + FIELD_4)) != 0)
        && (component_hud_float(e, display_tile, ARGUMENT_3) == 0.0f32))
        && engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7fc0,
            crate::dispatch::tile_graph::get_fade_finished(
                e,
                crate::word_as(display_tile),
                crate::word_as(ARGUMENT_3)
            )
        )
    {
        let hold = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(RECORD))
            )
            .to_ne_bytes(),
        );
        component_hud_trait(e, region_tile, hold, 0);
        component_hud_set_text(e, region_tile, region.addr() + FIELD_4);
        if has_previous_text {
            component_add_hud_fade(e, region_tile);
        }
    }
}

// Typed from 00772aa0
pub fn hudmainmenu_update_global(e: &mut Engine, state: Ptr) {
    const GLOBAL: u32 = 0x011d_96c0;
    const FIELD_4: u32 = 4;
    const GLOBAL_2: u32 = 0x011d_9af0;
    const ARGUMENT: u32 = 0x10;
    const FIELD_28: u32 = 0x28;
    const STEP: u32 = 4;
    const ARGUMENT_2: u32 = 0xfa9;
    const ARGUMENT_3: u32 = 0xf;
    const FIELD_5: u32 = 5;
    if e.mem.u32(GLOBAL) == 0 {
        return;
    }
    let active = (e.mem.u8(state.addr() + FIELD_4)) != 0;
    let id = e.mem.u32(state.addr());
    if active && (id != e.mem.u32(GLOBAL_2)) {
        e.mem.set_u32(GLOBAL_2, id);
        if id == 0 {
            return;
        }
        let marker = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9060,
            crate::cell_refs::reference_streams::tes_object_refr_get_map_marker_data(
                e,
                crate::word_as(id)
            )
        );
        if marker == 0 {
            return;
        }
        let display_tile = e.mem.u32((e.mem.u32(GLOBAL) + FIELD_28) + ARGUMENT * STEP);
        if engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7fc0,
            crate::dispatch::tile_graph::get_fade_finished(
                e,
                crate::word_as(display_tile),
                crate::word_as(ARGUMENT_2)
            )
        ) && (component_hud_float(e, display_tile, ARGUMENT_2) == 0.0f32)
        {
            let marker = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_9060,
                crate::cell_refs::reference_streams::tes_object_refr_get_map_marker_data(
                    e,
                    crate::word_as(id)
                )
            );
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_8eb0,
                crate::cell_refs::operations::mapmarkerdata_query(e, crate::word_as(marker))
            );
            component_hud_set_text(e, display_tile, name);
            component_add_hud_fade(e, display_tile);
        }
        let region_tile = e
            .mem
            .u32((e.mem.u32(GLOBAL) + FIELD_28) + ARGUMENT_3 * STEP);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7dc0,
            crate::dispatch::tile_graph::remove_fade_control(
                e,
                crate::word_as(region_tile),
                crate::word_as(ARGUMENT_2)
            )
        );
        component_hud_set_float(e, region_tile, ARGUMENT_2, 0.0f32);
    } else {
        if (!active) && (id == e.mem.u32(GLOBAL_2)) {
            e.mem.set_u32(GLOBAL_2, 0);
        } else {
            if (e.mem.u8(state.addr() + FIELD_5)) != 0 {
                e.mem.set_u32(GLOBAL_2, id);
            }
        }
    }
}

// Typed from 00772c30
pub fn hud_main_menu_set_worldspace_text(e: &mut Engine, text: Ptr) {
    const GLOBAL: u32 = 0x011d_9af8;
    const RECORD: u32 = 0x0107_3474;
    const GLOBAL_2: u32 = 0x011d_9af4;
    const ARGUMENT: u32 = 0x10;
    const GLOBAL_3: u32 = 0x011d_96c0;
    const FIELD_28: u32 = 0x28;
    const STEP: u32 = 4;
    const ARGUMENT_2: u32 = 0xfa9;
    const ARGUMENT_3: u32 = 0xf;
    if (e.mem.u32(GLOBAL) & 1) == 0 {
        let flags = e.mem.u32(GLOBAL);
        e.mem.set_u32(GLOBAL, flags | 1);
        let hold = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(RECORD))
            )
            .to_ne_bytes(),
        );
        e.mem.set_u32(GLOBAL_2, hold);
    }
    if text.is_null() {
        return;
    }
    let display_tile = e
        .mem
        .u32((e.mem.u32(GLOBAL_3) + FIELD_28) + ARGUMENT * STEP);
    if (component_hud_float(e, display_tile, ARGUMENT_2) == 0.0f32)
        && engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7fc0,
            crate::dispatch::tile_graph::get_fade_finished(
                e,
                crate::word_as(display_tile),
                crate::word_as(ARGUMENT_2)
            )
        )
    {
        let region_tile = e
            .mem
            .u32((e.mem.u32(GLOBAL_3) + FIELD_28) + ARGUMENT_3 * STEP);
        component_hud_set_text(e, region_tile, text.addr());
        let hold = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(RECORD))
            )
            .to_ne_bytes(),
        );
        component_hud_trait(e, region_tile, hold, 1);
    }
}

// Typed from 00773050
pub fn hudmainmenu_initialize_globals(e: &mut Engine) {
    const FIELD_21C: u32 = 0x21c;
    const FIELD_248: u32 = 0x248;
    const FIELD_24C: u32 = 0x24c;
    const FIELD_250: u32 = 0x250;
    const FIELD_205: u32 = 0x205;
    const FIELD_F0: u32 = 0xf0;
    const ARGUMENT: u32 = 0xfa3;
    const FIELD_204: u32 = 0x204;
    const FIRST: u32 = 0x2c;
    const COUNT: u32 = 0x31;
    const GLOBAL: u32 = 0x011d_96c0;
    const FIELD_28: u32 = 0x28;
    const STEP: u32 = 4;
    const GLOBAL_2: u32 = 0x011a_010c;
    const FIELD_254: u32 = 0x254;
    let class = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_6f20,
        crate::interface::interface_cpp_p2::fn_00706f20(e)
    );
    let menu_tile = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(class))
    );
    if menu_tile == 0 {
        return;
    }
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(menu_tile))
    )
    .addr();
    if menu == 0 {
        return;
    }
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(menu_tile))
    )
    .addr();
    e.mem.set_u32(menu + FIELD_21C, 0);
    e.mem.set_u32(menu + FIELD_248, 0);
    e.mem.set_u32(menu + FIELD_24C, u32::MAX);
    e.mem.set_u32(menu + FIELD_250, u32::MAX);
    e.mem.set_u8(menu + FIELD_205, 0);
    let hotkey = e.mem.u32(menu + FIELD_F0);
    component_hud_trait(e, hotkey, ARGUMENT, 0);
    e.mem.set_u8(menu + FIELD_204, 0);
    for id in FIRST..=COUNT {
        let tile = e.mem.u32((e.mem.u32(GLOBAL) + FIELD_28) + id * STEP);
        component_hud_trait(e, tile, ARGUMENT, 0);
    }
    e.mem.set_u32(GLOBAL_2, 1);
    let singleton = e.mem.u32(GLOBAL);
    e.mem.set_u8(singleton + FIELD_254, 1);
}

// Typed from 007737c0
pub fn hud_main_menu_update_radiation_meter_conditions(
    e: &mut Engine,
    _this: Ptr,
    radiation: f32,
    accumulated: f32,
) {
    const ARGUMENT: u32 = 0x13;
    const GLOBAL: u32 = 0x011d_96c0;
    const FIELD_28: u32 = 0x28;
    const STEP: u32 = 4;
    const RECORD: u32 = 0x011f_6394;
    const GLOBAL_2: u32 = 0x0107_3490;
    const ARGUMENT_2: u32 = 0x100a;
    const ARGUMENT_3: u32 = 0x1009;
    const ARGUMENT_4: u32 = 0x100b;
    let sum = crate::native::to_float(f64::from(radiation) + f64::from(accumulated));
    let meter = e.mem.u32((e.mem.u32(GLOBAL) + FIELD_28) + ARGUMENT * STEP);
    if radiation > 0.0f32 {
        let now = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(RECORD))
        );
        let delay = e.mem.f64(GLOBAL_2);
        component_hud_set_float(
            e,
            meter,
            ARGUMENT_2,
            crate::native::to_float(f64::from(now) + delay),
        );
        component_hud_set_float(e, meter, ARGUMENT_3, sum);
        component_hud_trait(e, meter, ARGUMENT_4, 1);
    } else {
        if accumulated > 0.0f32 {
            let expiry = component_hud_float(e, meter, ARGUMENT_2);
            let now = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(RECORD))
            );
            if f64::from(now) >= f64::from(expiry) {
                component_hud_set_float(e, meter, ARGUMENT_3, sum);
            }
        }
    }
}

// Typed from 00774800
pub fn hud_main_menu_set_brightness(e: &mut Engine, target: Ptr, role: u32) {
    const CASE: u32 = 3;
    const ARGUMENT: u32 = 0xff5;
    const ARGUMENT_2: u32 = 0xaf;
    const CASE_2: u32 = 2;
    const ARGUMENT_3: u32 = 0xff;
    const CASE_3: u32 = 4;
    const ARGUMENT_4: u32 = 0x2c;
    const ARGUMENT_5: u32 = 0x64;
    const CASE_4: u32 = 5;
    match role {
        1 | CASE => component_hud_trait(e, target.addr(), ARGUMENT, ARGUMENT_2),
        CASE_2 => component_hud_trait(e, target.addr(), ARGUMENT, ARGUMENT_3),
        CASE_3 => {
            component_hud_trait(e, target.addr(), ARGUMENT, ARGUMENT_4);
            component_hud_trait(e, target.addr(), ARGUMENT, ARGUMENT_5);
        }
        CASE_4 => component_hud_trait(e, target.addr(), ARGUMENT, ARGUMENT_5),
        _ => component_hud_trait(e, target.addr(), ARGUMENT, ARGUMENT_3),
    };
}

// Typed from 0077c440
pub fn hudmainmenu_update_global_2(e: &mut Engine, value: u32) {
    const GLOBAL: u32 = 0x011d_ea3c;
    const MASK: u32 = 0xffff;
    const RECORD: u32 = 0x011d_0c60;
    const GLOBAL_2: u32 = 0x011d_96c0;
    const FIELD_204: u32 = 0x204;
    const ARGUMENT: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_A4: u32 = 0xa4;
    const SLOT: u32 = 0xc;
    const ARGUMENT_2: u32 = 0x18;
    const FIELD_4: u32 = 4;
    const FRAME_BYTES: u32 = 4;
    const FIELD_264: u32 = 0x264;
    let player = e.mem.u32(GLOBAL);
    let current = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0087_f9f0,
        crate::ai::actor_core_values::base_calculated_level(e, crate::word_as(player))
    ) & MASK;
    let setting = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(RECORD))
    );
    let hud = e.mem.u32(GLOBAL_2);
    if ((i32::from_ne_bytes(current.to_ne_bytes())) >= e.mem.i32(setting))
        || (e.mem.u8(hud + FIELD_204) != 0)
    {
        return;
    }
    let record = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    e.mem.set_u32(record + FIELD_8, value);
    e.mem.set_u32(record, current);
    let player = e.mem.u32(GLOBAL);
    let duration = e.vcall(player + FIELD_A4, SLOT, &args![ARGUMENT_2]).f64();
    let duration = component_ftol(e, duration);
    e.mem
        .set_u32(record + FIELD_4, u32::from_ne_bytes(duration.to_ne_bytes()));
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), record);
        let hud = e.mem.u32(GLOBAL_2);
        crate::forms::unplaced_a_005::prepend(e, hud + FIELD_264, slot);
    });
}

// Typed from 0077e4f0
pub fn hudmainmenu_invoke_global(e: &mut Engine, this: Ptr) {
    const GLOBAL: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x1f4;
    const FIELD_8: u32 = 8;
    const GLOBAL_2: u32 = 0x0101_6408;
    const GLOBAL_3: u32 = 0x0107_3828;
    const GLOBAL_4: u32 = 0x0101_7a40;
    const SLOT_2: u32 = 0x300;
    const FIELD_148: u32 = 0x148;
    const ARGUMENT: u32 = 0xfa9;
    const GLOBAL_5: u32 = 0x011d_979c;
    const GLOBAL_6: u32 = 0x0101_6248;
    const GLOBAL_7: u32 = 0x0101_2060;
    const FIELD_200: u32 = 0x200;
    const FRAME_BYTES: u32 = 0xc;
    let player = e.mem.u32(GLOBAL);
    let process = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
    );
    let player = e.mem.u32(GLOBAL);
    let state = e.vcall(player, SLOT, &args![]).u32();
    let player = e.mem.u32(GLOBAL);
    let state_breath = e.mem.f32(state + FIELD_8);
    let breath = e
        .call(0x0088_5560, &args![player, state_breath, process])
        .f32();
    let _breathing = f64::from(breath) >= e.mem.f64(GLOBAL_2);
    let full = f64::from(breath) >= e.mem.f64(GLOBAL_3);
    let player = e.mem.u32(GLOBAL);
    let endurance = engine_core::typed_call!(crate::ai::FAMILY, 0x008b_e7a0, crate::ai::actor_p6b::endurance(e, crate::word_as(player)); registers player).f64();
    let endurance = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, endurance)
    ))
    .u32();
    let breath_time = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_8a10,
        crate::forms::entry_conditions::game_play_formulas_swim_breath_time(
            e,
            crate::word_as(endurance)
        )
    );
    let player = e.mem.u32(GLOBAL);
    let saved = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, player)
    );
    let phase_scale = if saved == 0 {
        crate::native::to_float(e.mem.f64(GLOBAL_4))
    } else {
        let player = e.mem.u32(GLOBAL);
        let saved = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, player)
        );
        let elapsed = e.vcall(saved, SLOT_2, &args![]).f64();
        crate::native::to_float(elapsed / f64::from(breath_time))
    };
    let tile = e.mem.u32(this.addr() + FIELD_148);
    let alpha = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(ARGUMENT))
    );
    if full {
        if alpha == 0.0f32 {
            let start = 0.0f32;
            let end = e.mem.f32(GLOBAL_5);
            let seconds = e.mem.f32(GLOBAL_6);
            let tile = e.mem.u32(this.addr() + FIELD_148);
            component_reminder_fade(e, tile, ARGUMENT, start, end, seconds);
        }
    } else {
        if f64::from(alpha) > e.mem.f64(GLOBAL_7) {
            let tile = e.mem.u32(this.addr() + FIELD_148);
            if engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_7fc0,
                crate::dispatch::tile_graph::get_fade_finished(
                    e,
                    crate::word_as(tile),
                    crate::word_as(ARGUMENT)
                )
            ) {
                let start = e.mem.f32(GLOBAL_5);
                let seconds = e.mem.f32(GLOBAL_6);
                let tile = e.mem.u32(this.addr() + FIELD_148);
                component_reminder_fade(e, tile, ARGUMENT, start, 0.0f32, seconds);
            }
        }
    }
    if ((e.mem.u32(this.addr() + FIELD_200)) != 0) && (f64::from(alpha) > e.mem.f64(GLOBAL_7)) {
        e.with_stack(FRAME_BYTES, |e, vector| {
            engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(vector), 0.0f32, 1u8, 0u8); words vector, 0.0f32, 1u32, 0u32);
            let controller = e.mem.u32(this.addr() + FIELD_200);
            let from = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_8100, crate::forms::fields::read_f32_at_30(e, crate::word_as(controller)); registers controller).f64();
            let controller = e.mem.u32(this.addr() + FIELD_200);
            let destination = engine_core::typed_call!(crate::interface::FAMILY, 0x0075_9450, crate::interface::fields::computersmenu_read_f32_at_2c(e, crate::word_as(controller)); registers controller).f64();
            let controller = e.mem.u32(this.addr() + FIELD_200);
            let current = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_8100, crate::forms::fields::read_f32_at_30(e, crate::word_as(controller)); registers controller).f64();
            let phase =
                crate::native::to_float(((destination - current) * f64::from(phase_scale)) + from);
            let controller = e.mem.u32(this.addr() + FIELD_200);
            engine_core::typed_call!(crate::animation::FAMILY, 0x00a3_28b0, crate::animation::sequence_update::set_phase(e, crate::word_as(controller), crate::word_as(phase), 0u8); words controller, phase, 0u32);
            let tile = e.mem.u32(this.addr() + FIELD_148);
            let sequence_list = engine_core::typed_call!(crate::scene::FAMILY, 0x0056_c7f0, crate::scene::helpers::held_at_2c(e, crate::word_as(tile)));
            let sequence = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(sequence_list), 0u32)).addr();
            engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(sequence), crate::word_as(vector)));
        });
    }
}

// Typed from 0077f890
pub fn hudmainmenu_invoke_tile_offset(e: &mut Engine, this: Ptr, offset: i32) {
    const TILE_OFFSET: u32 = 0x50;
    const TILE_OFFSET_2: u32 = 0x54;
    const TILE_OFFSET_3: u32 = 0x4c;
    const TILE_OFFSET_4: u32 = 0x180;
    const GLOBAL: u32 = 0x011d_96c0;
    const ARGUMENT: u32 = 0xfa1;
    for tile_offset in [TILE_OFFSET, TILE_OFFSET_2, TILE_OFFSET_3, TILE_OFFSET_4] {
        let source = e.mem.u32(e.mem.u32(GLOBAL) + tile_offset);
        let old = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(source), crate::word_as(ARGUMENT))
        );
        let value = crate::native::to_float(f64::from(old) + f64::from(offset));
        let target = e.mem.u32(this.addr() + tile_offset);
        component_hud_set_float(e, target, ARGUMENT, value);
    }
}

// Typed from 0077fa00
pub fn inventory_menu_inventory_menu(e: &mut Engine, this: Ptr) -> Ptr {
    const INVENTORY_MENU_VTABLE: u32 = 0x0107_39b4;
    const INVENTORY_LIST: u32 = 0xb8;
    const HOT_KEY_WHEEL: u32 = 0xe8;
    const ITEM_UPDATE_LIST: u32 = 0x11c;
    const NAME: u32 = 0x0106_ed18;
    const TRAIT_FROM_NAME: u32 = 0x011d_9eb4;
    const NAME_2: u32 = 0x0107_39a0;
    const TRAIT_FROM_NAME_2: u32 = 0x011d_9eb0;
    const NAME_3: u32 = 0x0107_3994;
    const TRAIT_FROM_NAME_3: u32 = 0x011d_9eac;
    const NAME_4: u32 = 0x0107_3984;
    const TRAIT_FROM_NAME_4: u32 = 0x011d_9eb8;
    const NAME_5: u32 = 0x0107_3974;
    const TRAIT_FROM_NAME_5: u32 = 0x011d_9ebc;
    const COUNT: u32 = 6;
    const PAGE_STATES: u32 = 0x88;
    const VALUE: u32 = 8;
    const FIELD_4: u32 = 4;
    const I_CURR_TAB: u32 = 0x84;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c4a0,
        crate::dispatch::menu_lifetime::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), INVENTORY_MENU_VTABLE);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0073_0810,
        crate::interface::barter_menu::list_box_item_change_list_box(
            e,
            crate::word_as(this.byte_add(INVENTORY_LIST))
        )
    );
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this.byte_add(HOT_KEY_WHEEL))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(
            e,
            crate::word_as(this.byte_add(ITEM_UPDATE_LIST))
        )
    );
    for (name, slot) in [
        (NAME, TRAIT_FROM_NAME),
        (NAME_2, TRAIT_FROM_NAME_2),
        (NAME_3, TRAIT_FROM_NAME_3),
        (NAME_4, TRAIT_FROM_NAME_4),
        (NAME_5, TRAIT_FROM_NAME_5),
    ] {
        let id = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(name))
            )
            .to_ne_bytes(),
        );
        e.mem.set_u32(slot, id);
    }
    for i in 0..COUNT {
        let state = (this.addr() + PAGE_STATES) + VALUE * i;
        e.mem.set_u32(state, u32::MAX);
        e.mem.set_u32(state + FIELD_4, 0);
    }
    e.mem.set_i32(this.byte_add(I_CURR_TAB).addr(), 0);
    this
}

// Typed from 00780c00
pub fn inventorymenu_invoke_get_float_trait(e: &mut Engine, tile: u32) {
    const ARGUMENT: u32 = 0xfac;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const TRAIT_VISIBLE: u32 = 0xfa3;
    let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(ARGUMENT)); registers tile, ARGUMENT).f64();
    let visible = !((value < e.mem.f64(ZERO_DOUBLE)) || value.is_nan());
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(TRAIT_VISIBLE),
            crate::word_as(u32::from(visible))
        )
    );
}

// Typed from 00780f70
pub fn inventorymenu_read_global_first(e: &mut Engine) -> bool {
    const FIRST: u32 = 0x19;
    const COUNT: u32 = 0x1f;
    const ARGUMENT: u32 = 8;
    const ARGUMENT_2: u32 = 0x1c;
    for id in FIRST..COUNT {
        let current = component_player_value(e, ARGUMENT, id);
        let base = component_player_value_2(e, ARGUMENT_2, id);
        if current < base {
            return true;
        }
    }
    false
}

// Typed from 007823d0
pub fn inventory_menu_do_gamepad_up_event(
    e: &mut Engine,
    this: Ptr,
    button: i32,
    _unused_2: u32,
) -> bool {
    const INVENTORY_MENU_CLASS: u32 = 0x3ea;
    const CASE: i32 = 0xa;
    const SLOT: u32 = 0xc;
    const ARGUMENT: u32 = 0xa;
    const CASE_2: i32 = 0x10;
    const HOT_KEY_WHEEL: u32 = 0xe8;
    const INVENTORY_LIST: u32 = 0xb8;
    const SLOT_2: u32 = 4;
    const ARGUMENT_2: u32 = 0x54;
    const TRAIT_VISIBLE: i32 = 0xfa3;
    let base = this.addr();
    if !(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(
            e,
            crate::word_as(INVENTORY_MENU_CLASS)
        )
    ) != 0)
    {
        return false;
    }
    match button {
        CASE => {
            e.vcall(base, SLOT, &args![ARGUMENT, 0u32]);
            true
        }
        CASE_2 => {
            engine_core::typed_call!(crate::interface::FAMILY, 0x0070_1760, crate::interface::hotkeys_wheel::hotkeys_wheel_set_visible(e, crate::word_as(base + HOT_KEY_WHEEL), false); words base + HOT_KEY_WHEEL, 0u32);
            if e.vcall(base + INVENTORY_LIST, SLOT_2, &args![]).u32() != 0 {
                let image = e.mem.u32(base.wrapping_add(ARGUMENT_2));
                component_set_trait_from_int(e, image, TRAIT_VISIBLE, 1);
            }
            true
        }
        _ => false,
    }
}

// Typed from 00786170
pub fn levelupmenu_for_each(e: &mut Engine, tile: u32, value: u32) {
    const FRAME_BYTES: u32 = 4;
    const LEVEL_UP_PLAYER: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x48c;
    const UT_ADDED_VALUE: u32 = 0x011d_9ff0;
    const SLOT_2: u32 = 0x394;
    const LEVEL_UP_MENU_ME: u32 = 0x011d_9fdc;
    let current = e.with_stack(FRAME_BYTES, |e, flag| {
        e.mem.set_u8(flag.addr(), 0);
        let player = e.mem.u32(LEVEL_UP_PLAYER);
        e.vcall(player, SLOT, &args![value, flag]).f64()
    });
    let added_trait = e.mem.u32(UT_ADDED_VALUE);
    let added = component_float_trait(e, tile, added_trait);
    let lowered = crate::native::to_float(
        (crate::native::Main24::narrow(current) - crate::native::Main24::narrow(added)).wide(),
    )
    .to_bits();
    let player = e.mem.u32(LEVEL_UP_PLAYER);
    e.vcall(player, SLOT_2, &args![value, lowered]);
    let added_trait = e.mem.u32(UT_ADDED_VALUE);
    component_set_float(e, tile, added_trait, 0.0f32.to_bits());
    let me = e.mem.u32(LEVEL_UP_MENU_ME);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_66e0,
        crate::interface::control::level_up_menu_set_display_string(
            e,
            crate::word_as(Ptr::<()>::new(me)),
            crate::word_as(tile)
        ); inline);
}

// Typed from 007866e0
pub fn level_up_menu_set_display_string(e: &mut Engine, _this: Ptr, tile: u32) {
    const UT_BASE_VALUE: u32 = 0x011d_9fe4;
    const UT_EXTRA_VALUE: u32 = 0x011d_9fec;
    const UT_ADDED_VALUE: u32 = 0x011d_9ff0;
    const ARGUMENT: u32 = 0x64;
    const FRAME_BYTES: u32 = 0x10;
    const ARGUMENT_2: u32 = 0x10;
    const INTEGER_FORMAT: u32 = 0x0102_0764;
    const DISPLAY_STRING_TEXT: u32 = 0x0107_3e14;
    let base_trait = e.mem.u32(UT_BASE_VALUE);
    let base_value = component_float_trait(e, tile, base_trait);
    let extra_trait = e.mem.u32(UT_EXTRA_VALUE);
    let extra = component_float_trait(e, tile, extra_trait);
    let partial =
        (crate::native::Main24::narrow(extra) + crate::native::Main24::narrow(base_value)).wide();
    let added_trait = e.mem.u32(UT_ADDED_VALUE);
    let added = component_float_trait(e, tile, added_trait);
    let total = u32::from_ne_bytes(
        (component_ftol(
            e,
            (crate::native::Main24::narrow(added) + crate::native::Main24::narrow(partial)).wide(),
        ))
        .to_ne_bytes(),
    );
    let low = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_7b70,
        crate::forms::methods::object_get_3(e, crate::word_as(total), crate::word_as(0u32))
    ))
    .u32();
    let shown = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_8f20,
        crate::forms::methods::object_get_2(e, crate::word_as(low), crate::word_as(ARGUMENT))
    ))
    .u32();
    e.with_stack(FRAME_BYTES, |e, buffer| {
        e.call(
            0x0040_6d00,
            &args![buffer, ARGUMENT_2, INTEGER_FORMAT, shown],
        );
        let display = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0940,
                crate::dispatch::tile_graph::add_user_trait(
                    e,
                    crate::word_as(DISPLAY_STRING_TEXT),
                    crate::word_as(u32::MAX)
                )
            )
            .to_ne_bytes(),
        );
        component_set_string_2(e, tile, display, buffer.addr());
    });
}

// Typed from 00792760
pub fn lovetestermenu_run(e: &mut Engine, this: Ptr) -> f64 {
    const FIELD_40: u32 = 0x40;
    f64::from(e.mem.f32(this.addr() + FIELD_40))
}

// Typed from 00794d80
pub fn special_book_menu_get_total_points_used(e: &mut Engine, _this: Ptr) -> u32 {
    const FIRST: u32 = 5;
    const COUNT: u32 = 0xb;
    const PLAYER: u32 = 0x011d_ea3c;
    const STEP: u32 = 0xa4;
    const SLOT: u32 = 0x1c;
    let mut total = 0u32;
    for index in FIRST..=COUNT {
        let player = e.mem.u32(PLAYER);
        let value = e
            .vcall(player.wrapping_add(STEP), SLOT, &args![index])
            .u32();
        total = total.wrapping_add(value);
    }
    total
}

// Typed from 00795390
pub fn lovetestermenu_set_offset(e: &mut Engine, item: u32) {
    const FIELD_14: u32 = 0x14;
    const MENU_INSTANCE: u32 = 0x011d_a2c8;
    const STRIDE: u32 = 4;
    const FIELD_1C4: u32 = 0x1c4;
    const FIELD_4: u32 = 4;
    let index = e.mem.u32(item + FIELD_14);
    let value = u32::from_ne_bytes(component_player_value_3(e, index).to_ne_bytes());
    let slot = (e.mem.u32(MENU_INSTANCE) + value.wrapping_mul(STRIDE)) + FIELD_1C4;
    let texture = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, slot)
    );
    let text = e.mem.u32(item + FIELD_4);
    component_show_texture(e, text, texture);
}

// Typed from 00795580
pub fn lovetestermenu_invoke_offset(e: &mut Engine, button: u32) {
    const FIELD_24: u32 = 0x24;
    let index = e.mem.i32(button + FIELD_24);
    if index == (-1) {
        return;
    }
    let value = component_player_value_3(e, u32::from_ne_bytes(index.to_ne_bytes()));
    component_set_button_culled(e, button, value <= 1);
    component_hide_unchosen(e, button, index);
}

// Typed from 007ae160
pub fn menu_option_is_selected(e: &mut Engine, this: Ptr) -> bool {
    const SELECTED_TRAIT_NAME: u32 = 0x0107_1b64;
    const SELECTED_VALUE: u32 = 0x0101_1590;
    let tile = e.mem.u32(this.addr());
    if tile == 0 {
        return false;
    }
    let trait_id = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(SELECTED_TRAIT_NAME),
                crate::word_as(u32::MAX)
            )
        )
        .to_ne_bytes(),
    );
    let value = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(trait_id))
    );
    f64::from(value) == e.mem.f64(SELECTED_VALUE)
}

// Typed from 007af770
pub fn race_sex_menu_on_face_slider_change(e: &mut Engine, this: Ptr, option: u32) {
    const FRAME_BYTES: u32 = 0x9c;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 0x20;
    const ARGUMENT_2: u32 = 4;
    const FACE_COORD_CONSTRUCT: u32 = 0x0044_9610;
    const FACE_COORD_DESTRUCT: u32 = 0x0044_9680;
    const FIELD_D8: u32 = 0xd8;
    const TENTH_DIVISOR: u32 = 0x0102_0758;
    const LIMIT: u32 = 0x22;
    const FIELD_124: u32 = 0x124;
    const FIELD_10C: u32 = 0x10c;
    const ARGUMENT_3: u32 = 8;
    const LIMIT_2: u32 = 0x23;
    const ARGUMENT_4: u32 = 9;
    let base = this.addr();
    e.with_stack(FRAME_BYTES, |e, frame| {
        let coords = frame.addr() + FIELD_10;
        e.call(
            0x00ec_782f,
            &args![
                coords,
                ARGUMENT,
                ARGUMENT_2,
                FACE_COORD_CONSTRUCT,
                FACE_COORD_DESTRUCT
            ],
        );
        let player_base = e.mem.u32(base + FIELD_D8);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0060_3ad0, crate::forms::methods::tesnpc_get_face_coord(e, crate::word_as(player_base), crate::word_as(coords)));
        let value = engine_core::typed_call!(crate::interface::FAMILY, 0x007b_3740, crate::interface::control::menu_option_get_value(e, crate::word_as(Ptr::<()>::new(option))); inline);
        let scaled = crate::native::to_float(f64::from(value) / e.mem.f64(TENTH_DIVISOR));
        let word = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, option)
        );
        let id = component_word_at_four(e, option);
        engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_2320, crate::facegen::coords::set_statistic(e, crate::word_as(coords), crate::word_as(id != LIMIT), 0u32, crate::word_as(word), crate::word_as(scaled)));
        let player_base = e.mem.u32(base + FIELD_D8);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0060_3ad0, crate::forms::methods::tesnpc_get_face_coord(e, crate::word_as(player_base), crate::word_as(base + FIELD_124)));
        let player_base = e.mem.u32(base + FIELD_D8);
        let first = engine_core::typed_call!(crate::forms::FAMILY, 0x0060_1800, crate::forms::methods::race_face_offset_coord_get_p_alternate_face_offset_coord(e, crate::word_as(player_base))).addr();
        let player_base = e.mem.u32(base + FIELD_D8);
        let sex = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x005f_0cc0, crate::forms::actor_base::get_sex(e, crate::word_as(player_base)))).u32();
        let player_base = e.mem.u32(base + FIELD_D8);
        let race_word = component_word_at_four(e, player_base + FIELD_10C);
        let race = engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_9fb0, crate::scripts::methods::tesscriptfunctions_get_offset_4(e, crate::word_as(race_word), crate::word_as(sex)));
        engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_2e00, crate::facegen::coords::difference(e, crate::word_as(race), crate::word_as(coords), crate::word_as(first), 0u8); words race, coords, first, 0u32);
        engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(this), crate::word_as(ARGUMENT_3), true); words this, ARGUMENT_3, true);
        if component_word_at_four(e, option) == LIMIT_2 {
            engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(this), crate::word_as(ARGUMENT_4), true); words this, ARGUMENT_4, true);
        }
        engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_5fce, crate::crt::runtime::eh_vector_destructor_iterator(e, crate::word_as(coords), crate::word_as(ARGUMENT), crate::word_as(ARGUMENT_2), crate::word_as(FACE_COORD_DESTRUCT)));
    });
}

// Typed from 007b3740
pub fn menu_option_get_value(e: &mut Engine, this: Ptr) -> i32 {
    const ARGUMENT: u32 = 0x1005;
    let tile = e.mem.u32(this.addr());
    let value = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(ARGUMENT))
    );
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, f64::from(value))
    ))
    .i32()
}

// Typed from 007b3840
pub fn racesexmenu_update_get_float_trait(e: &mut Engine, this: Ptr, min_out: u32, max_out: u32) {
    const ARGUMENT: u32 = 0x1006;
    const ARGUMENT_2: u32 = 0x1007;
    let tile = e.mem.u32(this.addr());
    if tile == 0 {
        return;
    }
    let min = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(ARGUMENT))
    );
    let min = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, f64::from(min))
    ))
    .i32();
    e.mem.set_i32(min_out, min);
    let tile = e.mem.u32(this.addr());
    let max = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(ARGUMENT_2))
    );
    let max = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, f64::from(max))
    ))
    .i32();
    e.mem.set_i32(max_out, max);
}

// Typed from 007b39b0
pub fn racesexmenu_query_add_user_trait(e: &mut Engine, this: Ptr) -> i32 {
    const POSITION_TRAIT_NAME: u32 = 0x0107_5b50;
    let trait_id = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(POSITION_TRAIT_NAME),
                crate::word_as(u32::MAX)
            )
        )
        .to_ne_bytes(),
    );
    let tile = e.mem.u32(this.addr());
    let value = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(trait_id))
    );
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, f64::from(value))
    ))
    .i32()
}

// Typed from 007b3ca0
#[allow(clippy::too_many_arguments)]
pub fn menu_option_list_add_slider_option(
    e: &mut Engine,
    this: Ptr,
    caption: u32,
    id: u32,
    min: i32,
    max: i32,
    value: i32,
    fraction: f32,
) -> Ptr {
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const ONE_DOUBLE: u32 = 0x0101_2070;
    const SLIDER_TEMPLATE: u32 = 0x0107_5b68;
    const ARGUMENT: u32 = 0x1008;
    let mut fraction = fraction;
    let zero = e.mem.f64(ZERO_DOUBLE);
    if (f64::from(fraction)) < zero {
        fraction = 0.0f32;
    }
    let one = e.mem.f64(ONE_DOUBLE);
    if (f64::from(fraction)) > one {
        fraction = 1.0f32;
    }
    let option = engine_core::typed_call!(
        super::FAMILY,
        0x007b_4650,
        super::option_list::add_option(e, this, caption, SLIDER_TEMPLATE, id, 0)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007b_3890,
        crate::interface::operations::menu_option_set_range(
            e,
            crate::word_as(option),
            crate::word_as(min),
            crate::word_as(max)
        )
    );
    engine_core::typed_call!(crate::interface::FAMILY, 0x007b_3760, crate::interface::character_menus::menu_option_set_value(e, crate::word_as(option), crate::word_as(value)); inline);
    let count = max.wrapping_sub(min).wrapping_add(1);
    let scaled = crate::native::to_float(f64::from(count) * f64::from(fraction));
    let rounded = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_d510,
        crate::forms::inventory_stacks::round_to_multiple(e, scaled, 1.0f32)
    );
    let tile = e.mem.u32(option.addr());
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(ARGUMENT), crate::word_as(rounded), 1u8); words tile, ARGUMENT, rounded, 1u32);
    option
}

// Typed from 007b41c0
pub fn racesexmenu_update_list_advance(e: &mut Engine, this: Ptr, tile: u32) -> u32 {
    const FRAME_BYTES: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, cursor| {
        let head = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this)
        );
        e.mem.set_u32(cursor.addr(), head);
        while e.mem.u32(cursor.addr()) != 0 {
            let slot = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(e, crate::word_as(this), crate::word_as(cursor))
            );
            let option = e.mem.u32(slot);
            if e.mem.u32(option) == tile {
                return option;
            }
        }
        0
    })
}

// Typed from 007b4210
pub fn racesexmenu_update_list_advance_2(e: &mut Engine, this: Ptr, id: u32) -> u32 {
    const FRAME_BYTES: u32 = 4;
    const FIELD_4: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, cursor| {
        let head = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this)
        );
        e.mem.set_u32(cursor.addr(), head);
        while e.mem.u32(cursor.addr()) != 0 {
            let slot = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(e, crate::word_as(this), crate::word_as(cursor))
            );
            let option = e.mem.u32(slot);
            if e.mem.u32(option + FIELD_4) == id {
                return option;
            }
        }
        0
    })
}

// Typed from 007b4930
pub fn racesexmenu_update_get_float_trait_2(e: &mut Engine, this: Ptr) {
    const FIELD_C0: u32 = 0xc0;
    const FIELD_C4: u32 = 0xc4;
    const ARGUMENT: u32 = 0xfaa;
    const LIMIT: u32 = 0x1d;
    const LIMIT_2: i32 = 0x64;
    const LIMIT_3: i32 = 0x68;
    const SETTING_3528: u32 = 0x011d_3528;
    const ARGUMENT_2: u32 = 0x1009;
    const CASE: i32 = 0x64;
    const CASE_2: i32 = 0x68;
    const CASE_3: i32 = 0x66;
    const CASE_4: i32 = 0x67;
    const ARGUMENT_3: u32 = 0x1008;
    const LIMIT_4: i32 = 0x66;
    const CASE_5: i32 = 0x69;
    const ARGUMENT_4: u32 = 2;
    const ARGUMENT_5: u32 = 0xfcb;
    let base = this.addr();
    if (e.mem.u32(base + FIELD_C0) == 0) || (e.mem.u32(base + FIELD_C4) == 0) {
        return;
    }
    let tile = e.mem.u32(base + FIELD_C0);
    let raw = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(ARGUMENT))
    );
    let button = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, f64::from(raw))
    ))
    .i32();
    let mut changed = false;
    let mut decided = false;
    let option = e.mem.u32(base + FIELD_C4);
    if (component_word_at_four(e, option) == LIMIT) && ((button == LIMIT_2) || (button == LIMIT_3))
    {
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(SETTING_3528))
        );
        let tile = e.mem.u32(base + FIELD_C0);
        let parent = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0045_cd60,
            engine_core::typed::leaf::word_at_28(e, tile)
        );
        let shown = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11f0,
            crate::dispatch::tile::get_string(
                e,
                crate::word_as(parent),
                crate::word_as(ARGUMENT_2)
            )
        )
        .addr();
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0046_9880,
            crate::dispatch::forward::tesdatahandler_forward_mbscmp(
                e,
                crate::word_as(shown),
                crate::word_as(text)
            )
        ))
        .u32()
            == 0
        {
            changed = true;
            decided = true;
        }
    }
    if !decided {
        match button {
            CASE | CASE_2 => {
                let option = e.mem.u32(base + FIELD_C4);
                let value = engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007b_3740,
                    crate::interface::control::menu_option_get_value(
                        e,
                        crate::word_as(Ptr::<()>::new(option))
                    ); inline);
                let option = e.mem.u32(base + FIELD_C4);
                let step = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::interface::FAMILY, 0x007b_3900, crate::interface::character_menus::option_step_count(e, crate::word_as(Ptr::<()>::new(option))); inline)).i32();
                let value = if button == LIMIT_2 {
                    value.wrapping_sub(step)
                } else {
                    value.wrapping_add(step)
                };
                changed = component_set_pressed_option_value(e, base, value);
            }
            CASE_3 | CASE_4 => {
                let option = e.mem.u32(base + FIELD_C4);
                let value = engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007b_3740,
                    crate::interface::control::menu_option_get_value(
                        e,
                        crate::word_as(Ptr::<()>::new(option))
                    ); inline);
                let tile = e.mem.u32(base + FIELD_C0);
                let parent = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0045_cd60,
                    engine_core::typed::leaf::word_at_28(e, tile)
                );
                let raw = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11b0,
                    crate::dispatch::tile::get_float(
                        e,
                        crate::word_as(parent),
                        crate::word_as(ARGUMENT_3)
                    )
                );
                let step = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_62c0,
                    crate::crt::math::ftol2_sse(e, f64::from(raw))
                ))
                .i32();
                let value = if button == LIMIT_4 {
                    value.wrapping_sub(step)
                } else {
                    value.wrapping_add(step)
                };
                changed = component_set_pressed_option_value(e, base, value);
            }
            CASE_5 => {
                changed = engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007a_dc30,
                    crate::interface::methods::race_sex_menu_get_flag(
                        e,
                        crate::word_as(this),
                        crate::word_as(ARGUMENT_4)
                    )
                )
            }
            _ => {}
        };
    }
    if changed {
        e.call(0x007b_4b50, &args![this]);
        let tile = e.mem.u32(base + FIELD_C0);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_b110,
            crate::dispatch::tile_graph::play_tile_sound(
                e,
                crate::word_as(tile),
                crate::word_as(ARGUMENT_5)
            )
        );
    }
    engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(this), crate::word_as(ARGUMENT_4), false); words this, ARGUMENT_4, false);
    e.mem.set_u32(base + FIELD_C0, 0);
    e.mem.set_u32(base + FIELD_C4, 0);
}

// Typed from 007b8d30
pub fn roulette_menu_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ROULETTE_MENU_VTABLE: u32 = 0x0107_5f7c;
    const FIELD_5C: u32 = 0x5c;
    const ARGUMENT: u32 = 0x64;
    const ARGUMENT_2: u32 = 0x9f;
    const ELEMENT_CONSTRUCT: u32 = 0x007b_8fa0;
    const ELEMENT_DESTRUCT: u32 = 0x007b_9000;
    const FIELD_3F7C: u32 = 0x3f7c;
    const LABEL_TRAIT_NAME: u32 = 0x0106_ed18;
    const LABEL_TRAIT: u32 = 0x011d_a870;
    const X_TRAIT_NAME: u32 = 0x0107_5f74;
    const X_TRAIT: u32 = 0x011d_a86c;
    const ARGUMENT_3: u32 = 8;
    const FIELD_3E78: u32 = 0x3e78;
    const FIELD_28: u32 = 0x28;
    const VALUE: u32 = 4;
    const FIELD_3F70: u32 = 0x3f70;
    const FIELD_400D: u32 = 0x400d;
    const FIELD_58: u32 = 0x58;
    const FIELD_3FD4: u32 = 0x3fd4;
    const FIELD_3FD8: u32 = 0x3fd8;
    const FIELD_3FDC: u32 = 0x3fdc;
    const FIELD_3FE0: u32 = 0x3fe0;
    const FIELD_3FE4: u32 = 0x3fe4;
    const FIELD_3FE8: u32 = 0x3fe8;
    const FIELD_3FFC: u32 = 0x3ffc;
    const FIELD_3FEC: u32 = 0x3fec;
    const FIELD_3FF0: u32 = 0x3ff0;
    const FIELD_3FF4: u32 = 0x3ff4;
    const FIELD_3FF8: u32 = 0x3ff8;
    const FIELD_3F90: u32 = 0x3f90;
    const FIELD_3F94: u32 = 0x3f94;
    const PLAYER: u32 = 0x011d_ea3c;
    const FIELD_4010: u32 = 0x4010;
    let base = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c4a0,
        crate::dispatch::menu_lifetime::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(base, ROULETTE_MENU_VTABLE);
    e.call(
        0x00ec_782f,
        &args![
            base + FIELD_5C,
            ARGUMENT,
            ARGUMENT_2,
            ELEMENT_CONSTRUCT,
            ELEMENT_DESTRUCT
        ],
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + FIELD_3F7C),
            engine_core::Ptr::new(0)
        )
    );
    let label = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(LABEL_TRAIT_NAME),
                crate::word_as(u32::MAX)
            )
        )
        .to_ne_bytes(),
    );
    e.mem.set_u32(LABEL_TRAIT, label);
    let x = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(X_TRAIT_NAME),
                crate::word_as(u32::MAX)
            )
        )
        .to_ne_bytes(),
    );
    e.mem.set_u32(X_TRAIT, x);
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_3))
    )
    .addr();
    let list = if block != 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
        )
        .addr()
    } else {
        0u32
    };
    e.mem.set_u32(base + FIELD_3E78, list);
    e.mem.set_u32(base + FIELD_28, VALUE);
    e.mem.set_u32(base + FIELD_3F70, 0);
    e.mem.set_u8(base + FIELD_400D, 0);
    e.mem.set_u32(base + FIELD_58, 0);
    let zero = crate::native::to_float(0.0f64).to_bits();
    for offset in [FIELD_3FD4, FIELD_3FD8, FIELD_3FDC] {
        e.mem.set_u32(base + offset, zero);
    }
    for offset in [
        FIELD_3FE0, FIELD_3FE4, FIELD_3FE8, FIELD_3FFC, FIELD_3FEC, FIELD_3FF0, FIELD_3FF4,
        FIELD_3FF8,
    ] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u32(base + FIELD_3F90, zero);
    e.mem.set_u32(base + FIELD_3F94, zero);
    let player = e.mem.u32(PLAYER);
    let word = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007b_8f10,
        crate::interface::fields::read_u32_at_630(e, crate::word_as(Ptr::<()>::new(player)))
    );
    e.mem.set_u32(base + FIELD_4010, word);
    this
}

// Typed from 007c04d0
pub fn sleep_wait_menu_do_gamepad(e: &mut Engine, this: Ptr, button: i32, _unused_2: u32) -> bool {
    const FIELD_38: u32 = 0x38;
    const ARGUMENT: u32 = 0xfaf;
    const LIMIT: i32 = 0xf;
    const LIMIT_2: i32 = 0x10;
    const STEP_DOWN: u32 = 0x0104_a494;
    const STEP_UP: u32 = 0x0101_62c0;
    const CURRENT_VALUE_TRAIT: u32 = 0x011d_a918;
    const TILE_1: u32 = 0x2c;
    const SET_IN_CODE_TEXT: u32 = 0x0107_0250;
    let base = this.addr();
    let tile = e.mem.u32(base + FIELD_38);
    if !engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(ARGUMENT))
    ) {
        return false;
    }
    if (button != LIMIT) && (button != LIMIT_2) {
        return false;
    }
    let step = if button == LIMIT {
        engine_core::x87::x87_quiet_bits(e.mem.u32(STEP_DOWN))
    } else {
        engine_core::x87::x87_quiet_bits(e.mem.u32(STEP_UP))
    };
    let trait_id = e.mem.u32(CURRENT_VALUE_TRAIT);
    let tile = e.mem.u32(base + TILE_1);
    let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(trait_id)); registers tile, trait_id).f64();
    let moved = crate::native::to_float(
        (crate::native::Main24::narrow(value)
            + crate::native::Main24::narrow(engine_core::x87::x87_m32(step)))
        .wide(),
    )
    .to_bits();
    let trait_id = e.mem.u32(CURRENT_VALUE_TRAIT);
    let tile = e.mem.u32(base + TILE_1);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(trait_id), crate::word_as(engine_core::x87::x87_quiet_bits(moved)), 0u8); words tile, trait_id, engine_core::x87::x87_quiet_bits(moved), 0u32);
    let trait_id = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(SET_IN_CODE_TEXT))
        )
        .to_ne_bytes(),
    );
    let tile = e.mem.u32(base + TILE_1);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1290,
        crate::dispatch::tile::poke(e, crate::word_as(tile), crate::word_as(trait_id), 1.0f32)
    );
    true
}

// Typed from 007c6440
pub fn special_book_menu_do_gamepad(
    e: &mut Engine,
    this: Ptr,
    button: u32,
    _unused_2: u32,
) -> bool {
    const SPECIAL_BOOK_MENU_CLASS: u32 = 0x424;
    const CASE: u32 = 3;
    const CASE_2: u32 = 9;
    const AVAILABLE_POINTS: u32 = 0x58;
    const LIMIT: i32 = 0xa;
    const SLOT: u32 = 0xc;
    const ARGUMENT: u32 = 2;
    const CASE_3: u32 = 4;
    const CASE_4: u32 = 0xa;
    const ARGUMENT_2: u32 = 3;
    let base = this.addr();
    if !(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(
            e,
            crate::word_as(SPECIAL_BOOK_MENU_CLASS)
        )
    ) != 0)
    {
        return false;
    }
    let selected = e.inline_helper().call(0x007c_a030, &args![this]).i32();
    match button {
        CASE | CASE_2 => {
            if ((selected != (-1))
                && ((i32::from_ne_bytes(
                    engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0079_4d80,
                        crate::interface::control::special_book_menu_get_total_points_used(
                            e,
                            crate::word_as(this)
                        ); inline)
                    .to_ne_bytes(),
                )) < e.mem.i32(base + AVAILABLE_POINTS)))
                && (component_player_value_3(e, u32::from_ne_bytes(selected.to_ne_bytes())) < LIMIT)
            {
                e.vcall(base, SLOT, &args![ARGUMENT, 0u32]);
            }
            true
        }
        CASE_3 | CASE_4 => {
            if (selected != (-1))
                && (component_player_value_3(e, u32::from_ne_bytes(selected.to_ne_bytes())) > 1)
            {
                e.vcall(base, SLOT, &args![ARGUMENT_2, 0u32]);
            }
            true
        }
        _ => false,
    }
}

// Typed from 007ca4d0
pub fn specialbookmenu_set_offset(e: &mut Engine, item: u32) {
    const FIELD_14: u32 = 0x14;
    const SPECIAL_BOOK_MENU: u32 = 0x011d_aa38;
    const STRIDE: u32 = 4;
    const DIGIT_TEXTURES: u32 = 0x180;
    const FIELD_4: u32 = 4;
    let index = e.mem.u32(item + FIELD_14);
    let value = u32::from_ne_bytes(component_player_value_3(e, index).to_ne_bytes());
    let slot = e
        .mem
        .u32(SPECIAL_BOOK_MENU)
        .wrapping_add(value.wrapping_mul(STRIDE))
        .wrapping_add(DIGIT_TEXTURES);
    let digit = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, slot)
    );
    let property = e.mem.u32(item + FIELD_4);
    component_show_texture_2(e, property, digit);
}

// Typed from 007ca700
pub fn specialbookmenu_invoke_offset(e: &mut Engine, item: u32) {
    const FIELD_24: u32 = 0x24;
    const FIELD_8: u32 = 8;
    let index = e.mem.u32(item + FIELD_24);
    let hidden = u32::from(component_player_value_3(e, index) <= 1);
    let node = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, item + FIELD_8)
    );
    component_set_hidden(e, node, hidden);
    component_hide_unselected(e, item, index);
}

// Typed from 007ca7a0
pub fn specialbookmenu_invoke_offset_2(e: &mut Engine, item: u32) {
    const FIELD_24: u32 = 0x24;
    const LIMIT: i32 = 0xa;
    const SPECIAL_BOOK_MENU: u32 = 0x011d_aa38;
    const AVAILABLE_POINTS: u32 = 0x58;
    const FIELD_8: u32 = 8;
    let index = e.mem.u32(item + FIELD_24);
    let shown = (component_player_value_3(e, index) < LIMIT)
        && ((e.mem.u32(SPECIAL_BOOK_MENU) == 0)
            || ({
                let used = engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0079_4d80,
                    crate::interface::control::special_book_menu_get_total_points_used(
                        e,
                        crate::word_as(Ptr::<()>::new(e.mem.u32(SPECIAL_BOOK_MENU)))
                    ); inline);
                (i32::from_ne_bytes(used.to_ne_bytes()))
                    < (e.mem.i32(e.mem.u32(SPECIAL_BOOK_MENU) + AVAILABLE_POINTS))
            }));
    let node = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, item + FIELD_8)
    );
    component_set_hidden(e, node, u32::from(!shown));
    component_hide_unselected(e, item, index);
}

// Typed from 007ce8f0
pub fn start_menu_waiting_for_control_remap_button_press(e: &mut Engine, this: Ptr) -> bool {
    const START_MENU_CLASS: u32 = 0x3f5;
    const ARGUMENT: u32 = 0x1000;
    const FIELD_114: u32 = 0x114;
    const SLOT: u32 = 4;
    if !(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(
            e,
            crate::word_as(START_MENU_CLASS)
        )
    ) != 0)
    {
        return false;
    }
    if !component_menu_flag(e, this, ARGUMENT) {
        return false;
    }
    let list = this.byte_add(FIELD_114);
    let highlighted = e.vcall(list.addr(), SLOT, &args![]).u32();
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_7aa0,
        crate::interface::menu_lists::option_selected(e, list, Ptr::new(highlighted))
    )
}

// Typed from 007cf7e0
pub fn start_menu_do_enter(e: &mut Engine, this: Ptr, _unused_1: u32, tile: Ptr) {
    const FIELD_114: u32 = 0x114;
    const SLOT: u32 = 0;
    const FIELD_174: u32 = 0x174;
    const FIELD_40: u32 = 0x40;
    const P_BRIGHTNESS_OPTION: u32 = 0x1b4;
    const FIELD_6C: u32 = 0x6c;
    const TRAIT_VISIBLE: u32 = 0xfa3;
    let options = this.byte_add(FIELD_114);
    if !tile.is_null() {
        let parent = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0045_cd60,
            engine_core::typed::leaf::word_at_28(e, tile)
        );
        if parent != 0 {
            let parent = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0045_cd60,
                engine_core::typed::leaf::word_at_28(e, tile)
            );
            if engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0072_42f0,
                crate::interface::menu_manager_p2::fn_007242f0(
                    e,
                    crate::word_as(options),
                    crate::word_as(parent)
                )
            ) {
                let parent = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0045_cd60,
                    engine_core::typed::leaf::word_at_28(e, tile)
                );
                e.vcall(options.addr(), SLOT, &args![parent]);
            }
        }
    }
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_42f0,
        crate::interface::menu_manager_p2::fn_007242f0(
            e,
            crate::word_as(this.byte_add(FIELD_174)),
            crate::word_as(tile)
        )
    ) {
        let gamepad = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_71d0,
            crate::game_update::readers::platform_swap(e)
        );
        let update = if gamepad {
            true
        } else {
            let manager = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            );
            let rows = engine_core::typed_call!(crate::interface::FAMILY,0x0073_b020,crate::interface::book::cursor_y(e,crate::word_as(manager)); registers manager).i32();
            let list_tile = e.mem.u32(this.addr() + FIELD_40);
            let position = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1440, crate::dispatch::tile::absolute_y(e, crate::word_as(list_tile)); registers list_tile).f64();
            position <= f64::from(rows)
        };
        if update {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007d_4df0,
                crate::interface::startmenu_p2::start_menu_update_highlighted_save_game_info(
                    e,
                    crate::word_as(this)
                )
            );
        }
    }
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_7580,
        crate::interface::menu_lists::option_is_enabled(e, options)
    ) {
        let highlighted = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007a_1910,
            crate::interface::map_menu::fn_007a1910(e, crate::word_as(options))
        );
        if highlighted
            == ((Ptr::<()>::new(e.mem.u32(this.byte_add(P_BRIGHTNESS_OPTION).addr()))).addr())
        {
            let tile = e.mem.u32(this.addr() + FIELD_6C);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(tile),
                    crate::word_as(TRAIT_VISIBLE),
                    crate::word_as(1u32)
                )
            );
        }
    }
}

// Typed from 007d1750
pub fn startmenu_update_float_set(e: &mut Engine, option: Ptr) {
    const ARGUMENT: u32 = 0x20;
    const VOLUME_OBJECT: u32 = 0x011d_9774;
    const START_MENU: u32 = 0x011d_aac0;
    const ARGUMENT_2: u32 = 0x40;
    if component_menu_exists_with_flag(e, ARGUMENT) {
        let ratio = component_slider_ratio(e, option);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_d780,
            crate::cell_refs::lifecycle::teswater_query_setting_store_float(
                e,
                crate::word_as(VOLUME_OBJECT),
                crate::word_as(ratio)
            )
        );
        let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
        engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(menu), crate::word_as(ARGUMENT_2), 1u8); words menu, ARGUMENT_2, 1u32);
    } else {
        let value = component_setting_float(e, VOLUME_OBJECT);
        component_store_slider_steps(e, option, value, 1.0f32);
    }
}

// Typed from 007d1bb0
pub fn startmenu_update_record(e: &mut Engine, option: Ptr) {
    const RECORD: u32 = 0x011d_ab1c;
    const RECORD_2: u32 = 0x011d_aaf4;
    const ARGUMENT: u32 = 3;
    const RECORD_3: u32 = 0x011c_3ec0;
    const RECORD_4: u32 = 0x011d_ac38;
    component_audio_level_slider(e, option, RECORD, RECORD_2, ARGUMENT, RECORD_3, RECORD_4);
}

// Typed from 007d1d10
pub fn startmenu_update_record_2(e: &mut Engine, option: Ptr) {
    const RECORD: u32 = 0x011d_abf0;
    const RECORD_2: u32 = 0x011d_ac24;
    const ARGUMENT: u32 = 2;
    const RECORD_3: u32 = 0x011c_3d0c;
    const RECORD_4: u32 = 0x011d_abc0;
    component_audio_level_slider(e, option, RECORD, RECORD_2, ARGUMENT, RECORD_3, RECORD_4);
}

// Typed from 007d1e60
pub fn startmenu_update_record_3(e: &mut Engine, option: Ptr) {
    const RECORD: u32 = 0x011d_ab30;
    const RECORD_2: u32 = 0x011d_ab78;
    const RECORD_3: u32 = 0x011c_3d78;
    const RECORD_4: u32 = 0x011d_ab6c;
    component_audio_level_slider(e, option, RECORD, RECORD_2, 1, RECORD_3, RECORD_4);
}

// Typed from 007d1fb0
pub fn startmenu_update_record_4(e: &mut Engine, option: Ptr) {
    const RECORD: u32 = 0x011c_a4ac;
    const RECORD_2: u32 = 0x011c_a4d8;
    const RECORD_3: u32 = 0x011c_a450;
    const RECORD_4: u32 = 0x011c_a4cc;
    component_setting_range_slider(e, option, RECORD, RECORD_2, RECORD_3, RECORD_4);
}

// Typed from 007d2510
pub fn startmenu_update_record_5(e: &mut Engine, option: Ptr) {
    const RECORD: u32 = 0x011d_86c4;
    const RECORD_2: u32 = 0x011d_86ec;
    const RECORD_3: u32 = 0x011d_8724;
    const RECORD_4: u32 = 0x011d_870c;
    component_setting_range_slider(e, option, RECORD, RECORD_2, RECORD_3, RECORD_4);
}

// Typed from 007d2650
pub fn startmenu_update_record_6(e: &mut Engine, option: Ptr) {
    const RECORD: u32 = 0x011d_8734;
    const RECORD_2: u32 = 0x011d_8718;
    const RECORD_3: u32 = 0x011d_8788;
    const RECORD_4: u32 = 0x011d_8770;
    component_setting_range_slider(e, option, RECORD, RECORD_2, RECORD_3, RECORD_4);
}

// Typed from 007d2eb0
pub fn startmenu_update_float_slot(e: &mut Engine, option: Ptr) {
    const ARGUMENT: u32 = 0x20;
    const DOUBLE_SLIDER_SCALE: u32 = 0x0107_6f70;
    const DOUBLE_SLIDER_OFFSET: u32 = 0x0107_6f68;
    const SETTING: u32 = 0x011e_0a6c;
    const FLOAT_SLIDER_FULL: u32 = 0x0107_6f60;
    if component_menu_exists_with_flag(e, ARGUMENT) {
        let ratio = component_slider_ratio(e, option);
        let scale = e.mem.f64(DOUBLE_SLIDER_SCALE);
        let offset = e.mem.f64(DOUBLE_SLIDER_OFFSET);
        let value = (f64::from(ratio) * scale) + offset;
        let slot = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SETTING))
        );
        e.mem.set_f32(slot, crate::native::to_float(value));
    } else {
        let slot = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SETTING))
        );
        let current = f64::from(e.mem.f32(slot));
        let scale = e.mem.f64(DOUBLE_SLIDER_SCALE);
        let offset = e.mem.f64(DOUBLE_SLIDER_OFFSET);
        let first = crate::native::to_float((current - offset) / scale);
        let full = e.mem.f32(FLOAT_SLIDER_FULL);
        component_store_slider_steps(e, option, first, full);
    }
}

// Typed from 007d35c0
pub fn startmenu_read_global(e: &mut Engine) {
    const START_MENU: u32 = 0x011d_aac0;
    const FIELD_E4: u32 = 0xe4;
    const SLOT: u32 = 0x1c;
    const SETTING_SAVE_SELECTED: u32 = 0x011d_4930;
    const FIELD_48: u32 = 0x48;
    const TRAIT_STRING: u32 = 0xfc4;
    const ARGUMENT: u32 = 0x4000;
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    if menu.is_null() {
        return;
    }
    e.vcall(menu.addr() + FIELD_E4, SLOT, &args![]);
    let text = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(SETTING_SAVE_SELECTED))
    );
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    let tile = e.mem.u32(menu.addr() + FIELD_48);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(TRAIT_STRING), crate::word_as(text), 1u8); words tile, TRAIT_STRING, text, 1u32);
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(menu), crate::word_as(ARGUMENT), 1u8); words menu, ARGUMENT, 1u32);
}

// Typed from 007d60b0
pub fn startmenu_query_case(e: &mut Engine, this: Ptr, device: i32) -> u32 {
    const CASE: i32 = 2;
    match device {
        0 => engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_6120,
            crate::interface::methods::startmenu_get_offset(e, crate::word_as(this))
        ),
        1 => engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_6140,
            crate::interface::methods::startmenu_get_offset_2(e, crate::word_as(this))
        ),
        CASE => engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_6100,
            crate::interface::fields::startmenu_read_u32_at_18f4(e, crate::word_as(this))
        ),
        _ => 0,
    }
}

// Typed from 007d61e0
pub fn start_menu_fade(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    fade_in: bool,
    trait_id: u32,
    rate: f32,
) {
    const TRAIT_DEFAULT: u32 = 0x8000_0000;
    const TRAIT_NAME_ALPHA: u32 = 0x0107_702c;
    const COMPARE_ZERO: u32 = 0x0101_2060;
    const FADE_DEFAULT_VALUE: u32 = 0x0101_622c;
    const TILES: u32 = 0x28;
    const VALUE: u32 = 4;
    const COMPARE_ONE: u32 = 0x0101_e568;
    const FADE_CONTROL_RATE: u32 = 0x0102_3cd8;
    let mut trait_id = trait_id;
    let mut rate = rate;
    if trait_id == TRAIT_DEFAULT {
        trait_id = component_user_trait(e, TRAIT_NAME_ALPHA);
    }
    let zero = e.mem.f64(COMPARE_ZERO);
    if f64::from(rate) < zero {
        rate = e.mem.f32(FADE_DEFAULT_VALUE);
    }
    let tile = Ptr::<()>::new(e.mem.u32((this.addr() + TILES) + (VALUE * index)));
    if tile.is_null() {
        return;
    }
    if fade_in {
        let value = component_tile_value(e, tile, trait_id);
        let one = e.mem.f64(COMPARE_ONE);
        if value < one {
            let target = e.mem.f32(FADE_CONTROL_RATE);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_7c60,
                crate::dispatch::tile_graph::add_fade_control(
                    e,
                    crate::word_as(tile),
                    crate::word_as(trait_id),
                    crate::word_as(0.0f32),
                    crate::word_as(target),
                    crate::word_as(rate),
                    crate::word_as(0u32)
                )
            );
        }
    } else {
        let value = component_tile_value(e, tile, trait_id);
        if value > zero {
            let target = e.mem.f32(FADE_CONTROL_RATE);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_7c60,
                crate::dispatch::tile_graph::add_fade_control(
                    e,
                    crate::word_as(tile),
                    crate::word_as(trait_id),
                    crate::word_as(target),
                    crate::word_as(0.0f32),
                    crate::word_as(rate),
                    crate::word_as(0u32)
                )
            );
        }
    }
}

// Typed from 007d62e0
pub fn startmenu_invoke_save_load_list_set_enabled(e: &mut Engine, this: Ptr) {
    const LIST_SAVE_LOAD: u32 = 0x174;
    const TILE_SAVE_LOAD_CONTAINER: u32 = 6;
    const TILES: u32 = 0x28;
    const VALUE: u32 = 4;
    const TRAIT_1004: u32 = 0x1004;
    const FLAG_SAVELOAD_BACKOUT: u32 = 0x0004_0000;
    let list = this.byte_add(LIST_SAVE_LOAD);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d_8810, crate::interface::menu_lists::file_entry_set_enabled(e, list, 1u8); words list, true);
    let highlighted = component_list_highlighted(e, list);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_8d80,
        crate::interface::operations::startmenu_test_2(
            e,
            crate::word_as(list),
            crate::word_as(highlighted)
        )
    );
    let container = Ptr::<()>::new(
        e.mem
            .u32((this.addr() + TILES) + VALUE * TILE_SAVE_LOAD_CONTAINER),
    );
    component_set_int_2(e, container, TRAIT_1004, 1);
    if !engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        component_set_flag(e, this, FLAG_SAVELOAD_BACKOUT, false);
    }
}

// Typed from 007d6730
pub fn startmenu_invoke_list_container_valid(e: &mut Engine, this: Ptr) {
    const LIST_MAIN: u32 = 0x84;
    const FLAG_DONT_FORCE_BACK: u32 = 0x0002_0000;
    const FLAG_SAVELOAD_BACKOUT: u32 = 0x0004_0000;
    let main_list = this.byte_add(LIST_MAIN);
    if !engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_7630,
        crate::interface::methods::startmenu_is_visible(e, crate::word_as(main_list))
    ) {
        return;
    }
    if component_get_flag(e, this, FLAG_DONT_FORCE_BACK) {
        return;
    }
    while !engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_7580,
        crate::interface::menu_lists::option_is_enabled(e, main_list)
    ) {
        engine_core::typed_call!(crate::interface::FAMILY, 0x007d0e40, crate::interface::menu_selection::start_choose_back(e); registers );
        if component_get_flag(e, this, FLAG_SAVELOAD_BACKOUT) {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007d_62e0,
                crate::interface::control::startmenu_invoke_save_load_list_set_enabled(
                    e,
                    crate::word_as(this)
                ); inline);
            component_set_flag(e, this, FLAG_SAVELOAD_BACKOUT, false);
        }
    }
}

// Typed from 007e3750
pub fn surgerymenu_invoke_fixed_string_construct(e: &mut Engine, this: Ptr) {
    const SKIN_HOLDER: u32 = 0x011d_ae5c;
    const FRAME_BYTES: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const SKIN_NODE_NAME: u32 = 0x0102_03f0;
    const SLOT: u32 = 0x9c;
    const SLOT_2: u32 = 0x100;
    const FIELD_AC: u32 = 0xac;
    const HUNDRED: u32 = 0x0101_6410;
    const SLOT_3: u32 = 0x114;
    const ARGUMENT: u32 = 0xd;
    const CLOCK: u32 = 0x011f_6394;
    const THOUSAND_DOUBLE: u32 = 0x0101_7b70;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, SKIN_HOLDER)
    )) == 0
    {
        return;
    }
    let skin = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, SKIN_HOLDER)
    );
    e.with_stack(FRAME_BYTES, |e, frame| {
        let (name, data) = (frame.addr(), frame.addr() + FIELD_4);
        let fixed = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_8170, crate::cell_refs::methods::fixed_string_construct(e, crate::word_as(name), crate::word_as(SKIN_NODE_NAME))).addr();
        let child = e.vcall(skin, SLOT, &args![fixed]).u32();
        let geometry = e.vcall(child, SLOT_2, &args![]).u32();
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_81b0, crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name)));
        let pain = engine_core::x87::x87_quiet_bits(e.mem.u32(this.addr() + FIELD_AC));
        let hundred = engine_core::x87::x87_quiet_bits(e.mem.u32(HUNDRED));
        let (zero, one) = (
            crate::native::to_float(0.0f64).to_bits(),
            crate::native::to_float(1.0f64).to_bits(),
        );
        let shade = e
            .call(0x004b_3ab0, &args![zero, one, zero, hundred, pain])
            .f64();
        e.vcall(
            geometry,
            SLOT_3,
            &args![ARGUMENT, crate::native::to_float(shade).to_bits()],
        );
        let now = engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(CLOCK)));
        let seconds = crate::native::to_float(
            (crate::native::Main24::narrow(f64::from(now))
                / crate::native::Main24::narrow(e.mem.f64(THOUSAND_DOUBLE)))
            .wide(),
        )
        .to_bits();
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(data), crate::word_as(engine_core::x87::x87_quiet_bits(seconds)), 1u8, 0u8); words data, engine_core::x87::x87_quiet_bits(seconds), 1u32, 0u32);
        let skin = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, SKIN_HOLDER)
        );
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(skin), crate::word_as(data)));
    });
}

// Typed from 007e41f0
pub fn surgerymenu_invoke_screen(e: &mut Engine, first: i32, second: i32) {
    const SURGERY_MENU_ME: u32 = 0x011d_ada4;
    const FIELD_90: u32 = 0x90;
    let me = e.mem.u32(SURGERY_MENU_ME);
    if (me == 0) || (e.mem.u8(me + FIELD_90) != 0) {
        return;
    }
    let size = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c200,
        crate::cell_refs::fields::renderer_read_render_height(e)
    );
    let y = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(second))
            / crate::native::Main24::narrow(f64::from(size)))
        .wide(),
    )
    .to_bits();
    let size = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c1f0,
        crate::cell_refs::fields::renderer_read_render_width(e)
    );
    let x = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(first))
            / crate::native::Main24::narrow(f64::from(size)))
        .wide(),
    )
    .to_bits();
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_3080,
        crate::interface::interface_cpp::fn_00703080(
            e,
            crate::word_as(engine_core::x87::x87_quiet_bits(x)),
            crate::word_as(engine_core::x87::x87_quiet_bits(y))
        )
    );
}

// Typed from 007e4fe0
pub fn surgerymenu_invoke_fixed_string_construct_2(
    e: &mut Engine,
    first: f32,
    second: f32,
    third: f32,
) {
    const SKIN_HOLDER: u32 = 0x011d_ae5c;
    const FRAME_BYTES: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const SETTING: u32 = 0x011d_ae28;
    const SETTING_2: u32 = 0x011d_adf0;
    const SETTING_3: u32 = 0x011d_ae6c;
    const BIP01_NAME: u32 = 0x0101_e460;
    const SLOT: u32 = 0x9c;
    const SETTING_4: u32 = 0x011d_adfc;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, SKIN_HOLDER)
    )) == 0
    {
        return;
    }
    let skin = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, SKIN_HOLDER)
    );
    e.with_stack(FRAME_BYTES, |e, frame| {
        let (data, name, scale_name) =
            (frame.addr() + FIELD_8, frame.addr() + FIELD_4, frame.addr());
        let a = crate::native::to_float(
            (crate::native::Main24::narrow(component_setting_float_2(e, SETTING))
                - crate::native::Main24::narrow(f64::from(f32::from_bits(
                    engine_core::x87::x87_quiet_bits(first.to_bits()),
                ))))
            .wide(),
        )
        .to_bits();
        let b = crate::native::to_float(
            (crate::native::Main24::narrow(component_setting_float_2(e, SETTING_2))
                - crate::native::Main24::narrow(f64::from(f32::from_bits(
                    engine_core::x87::x87_quiet_bits(second.to_bits()),
                ))))
            .wide(),
        )
        .to_bits();
        let c = crate::native::to_float(-component_setting_float_2(e, SETTING_3)).to_bits();
        let fixed = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_8170, crate::cell_refs::methods::fixed_string_construct(e, crate::word_as(name), crate::word_as(BIP01_NAME))).addr();
        let bone = e.vcall(skin, SLOT, &args![fixed]).u32();
        engine_core::typed_call!(crate::forms::FAMILY, 0x004b_c1f0, crate::forms::run_004baf10::fn_004bc1f0(e, crate::word_as(bone), crate::word_as(c), crate::word_as(engine_core::x87::x87_quiet_bits(b)), crate::word_as(engine_core::x87::x87_quiet_bits(a))));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_81b0, crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name)));
        let skin = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, SKIN_HOLDER)
        );
        let scale = crate::native::to_float(
            (crate::native::Main24::narrow(component_setting_float_2(e, SETTING_4))
                * crate::native::Main24::narrow(f64::from(f32::from_bits(
                    engine_core::x87::x87_quiet_bits(third.to_bits()),
                ))))
            .wide(),
        )
        .to_bits();
        let fixed = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_8170, crate::cell_refs::methods::fixed_string_construct(e, crate::word_as(scale_name), crate::word_as(BIP01_NAME))).addr();
        let bone = e.vcall(skin, SLOT, &args![fixed]).u32();
        engine_core::typed_call!(crate::animation::FAMILY, 0x0044_0490, crate::animation::bone::set_scale(e, crate::word_as(bone), crate::word_as(engine_core::x87::x87_quiet_bits(scale))));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_81b0, crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(scale_name)));
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(data), crate::word_as(crate::native::to_float(0.0f64).to_bits()), 0u8, 0u8); words data, crate::native::to_float(0.0f64).to_bits(), 0u32, 0u32);
        let skin = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, SKIN_HOLDER)
        );
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(skin), crate::word_as(data)));
    });
}

// Typed from 007e5170
pub fn surgery_menu_shutdown_3d_elements(e: &mut Engine) {
    const SKIN_ROOT_HOLDER: u32 = 0x011d_ade8;
    const NODE: u32 = 3;
    const SKIN_HOLDER: u32 = 0x011d_ae5c;
    const SLOT: u32 = 0xe8;
    const PLAYER: u32 = 0x011d_ea3c;
    const CAMERA_HOLDER: u32 = 0x011d_adb4;
    for (node, holder) in [(1, SKIN_ROOT_HOLDER), (NODE, SKIN_HOLDER)] {
        let scene = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, crate::word_as(node))
        );
        let child = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, holder)
        );
        e.vcall(scene, SLOT, &args![child]);
    }
    for node in [1, NODE] {
        let scene = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, crate::word_as(node))
        );
        engine_core::typed_call!(
            crate::scene_node::FAMILY,
            0x00b5_d180,
            crate::scene_node::lists::queue_all_removals(e, crate::word_as(scene))
        );
    }
    let player = e.mem.u32(PLAYER);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0095_0c20,
        crate::ai::player_character_p2::player_character_clone_inventory_3d(
            e,
            crate::word_as(player),
            crate::word_as(0u32)
        )
    );
    let property = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_9660,
        crate::scripts::fields::tesscriptfunctions_return_constant(e)
    );
    let skin = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, SKIN_HOLDER)
    );
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b230, crate::nimain::av_object::remove_property_discard(e, crate::word_as(skin), crate::word_as(property)); registers skin, property);
    let skin = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, SKIN_HOLDER)
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(skin))
    );
    for holder in [CAMERA_HOLDER, SKIN_ROOT_HOLDER, SKIN_HOLDER] {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(holder),
                engine_core::Ptr::new(0)
            )
        );
    }
}

// Typed from 007e6780
pub fn menu_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const TRAIT_MENU_VTABLE: u32 = 0x0107_79bc;
    const FIELD_54: u32 = 0x54;
    const FIELD_84: u32 = 0x84;
    const NAME: u32 = 0x0107_1ba0;
    const ID_STATIC: u32 = 0x011d_af6c;
    const NAME_2: u32 = 0x0107_1b94;
    const ID_STATIC_2: u32 = 0x011d_af60;
    const NAME_3: u32 = 0x0107_1b88;
    const ID_STATIC_3: u32 = 0x011d_af58;
    const NAME_4: u32 = 0x0107_1b7c;
    const ID_STATIC_4: u32 = 0x011d_af64;
    const NAME_5: u32 = 0x0107_1b70;
    const ID_STATIC_5: u32 = 0x011d_af68;
    const NAME_6: u32 = 0x0107_3cc0;
    const ID_STATIC_6: u32 = 0x011d_af78;
    const NAME_7: u32 = 0x0107_1b64;
    const ID_STATIC_7: u32 = 0x011d_af5c;
    const NAME_8: u32 = 0x0107_3cb4;
    const ID_STATIC_8: u32 = 0x011d_af70;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c4a0,
        crate::dispatch::menu_lifetime::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), TRAIT_MENU_VTABLE);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_6bb0,
        crate::interface::lifecycle::list_box_base_construct(
            e,
            crate::word_as(this.addr() + FIELD_54)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this.addr() + FIELD_84))
    );
    for (name, id_static) in [
        (NAME, ID_STATIC),
        (NAME_2, ID_STATIC_2),
        (NAME_3, ID_STATIC_3),
        (NAME_4, ID_STATIC_4),
        (NAME_5, ID_STATIC_5),
        (NAME_6, ID_STATIC_6),
        (NAME_7, ID_STATIC_7),
        (NAME_8, ID_STATIC_8),
    ] {
        let id = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(name),
                crate::word_as(-1)
            )
        );
        e.mem.set_i32(id_static, id);
    }
    this
}

// Typed from 007e7280
pub fn trait_menu_do_click(e: &mut Engine, this: Ptr, id: u32, tile: u32) {
    const CASE: u32 = 5;
    const CURR_POINTS: u32 = 0x4c;
    const PERKS_LIST: u32 = 0x54;
    const CALLBACK_RESET: u32 = 0x007e_7630;
    const RECORD: u32 = 0x7fff_ffff;
    const CASE_2: u32 = 6;
    const CASE_3: u32 = 0xa;
    const USER_TRAIT: u32 = 0x011d_af70;
    const CLICK_VALUE: u32 = 0x0101_e568;
    const MAX_POINTS: u32 = 0x50;
    let base = this.addr();
    match id {
        CASE => {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_6f30,
                crate::interface::interface_cpp_p2::interface_play_menu_sound(e, 1u32)
            );
            e.mem.set_u32(base + CURR_POINTS, 0);
            component_show_points(e, base);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0073_14c0,
                crate::interface::barter_menu::fn_007314c0(
                    e,
                    crate::word_as(base + PERKS_LIST),
                    crate::word_as(CALLBACK_RESET),
                    crate::word_as(0u32),
                    crate::word_as(RECORD)
                )
            );
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007e_71b0,
                crate::interface::framed::trait_menu_update_point_counter(e, crate::word_as(this)); inline);
        }
        CASE_2 => {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007e_6e10,
                crate::interface::methods::trait_menu_close(e)
            );
        }
        CASE_3 => {
            if engine_core::typed_call!(crate::interface::FAMILY, 0x007877a0, crate::interface::menu_selection::is_perk_selected(e, crate::word_as(base + PERKS_LIST), crate::word_as(tile)); registers base + PERKS_LIST, tile).bool() {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0078_7780,
                    crate::interface::operations::levelupmenu_invoke_argument_3(
                        e,
                        crate::word_as(base + PERKS_LIST),
                        crate::word_as(tile)
                    )
                );
                e.inline_helper().call(0x007e_7850, &args![this, tile]);
            } else {
                let trait_id = e.mem.u32(USER_TRAIT);
                let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(trait_id)); registers tile, trait_id).f64();
                if (value == e.mem.f64(CLICK_VALUE))
                    && (e.mem.i32(base + CURR_POINTS) < e.mem.i32(base + MAX_POINTS))
                {
                    engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0078_7760,
                        crate::interface::operations::levelupmenu_invoke(
                            e,
                            crate::word_as(base + PERKS_LIST),
                            crate::word_as(tile)
                        )
                    );
                    e.inline_helper().call(0x007e_7850, &args![this, tile]);
                }
            }
            let count = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0078_78d0,
                crate::interface::lanes::levelupmenu_query_offset(
                    e,
                    crate::word_as(base + PERKS_LIST)
                )
            );
            e.mem.set_u32(base + CURR_POINTS, count);
            component_show_points(e, base);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007e_71b0,
                crate::interface::framed::trait_menu_update_point_counter(e, crate::word_as(this)); inline);
        }
        _ => {}
    };
}

// Typed from 007e8db0
pub fn tutorial_menu_do_click(e: &mut Engine, this: Ptr, button: i32, _unused_1: u32) {
    const CASE: i32 = 2;
    const CASE_2: i32 = 3;
    match button {
        1 => {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007e_8e20,
                crate::interface::operations::tutorialmenu_invoke_i_current_page(
                    e,
                    crate::word_as(this)
                )
            );
        }
        CASE => {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007e_8e40,
                crate::interface::operations::tutorialmenu_invoke_i_current_page_2(
                    e,
                    crate::word_as(this)
                )
            );
        }
        CASE_2 => {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007e_8d60,
                crate::interface::components::tutorial_menu_close(e)
            );
        }
        _ => {}
    };
}

// Typed from 007eeb50
pub fn is_desired_attack_control_pressed(e: &mut Engine, attack: u32, held: u8, key: u32) -> bool {
    const CONTROLS_HOLDER: u32 = 0x011d_ea0c;
    const CASE: u32 = 2;
    const ARGUMENT: u32 = 0x13;
    const FLAG: u32 = 0x011d_b0b2;
    const CASE_2: u32 = 3;
    const ARGUMENT_2: u32 = 0x21;
    const FLAG_2: u32 = 0x011d_b0b3;
    const VALUE: u32 = 0xc;
    const VALUE_2: u32 = 0xb;
    const VALUE_3: u32 = 0xe;
    const LIMIT: i32 = 2;
    if !component_gamepad_in_use(e) {
        let holder = e.mem.u32(CONTROLS_HOLDER);
        let controls = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0087_7720,
            crate::game_update::readers::controls(e, crate::word_as(holder))
        );
        let state = u32::from(held == 0);
        match attack {
            1 => (engine_core::typed_call!(crate::game_update::FAMILY, 0x00a2_3a50, crate::game_update::controls::mouse_state(e, crate::word_as(controls), crate::word_as(0u32), crate::word_as(state)); registers controls, 0u32, state).u32() != 0) && (key != 0),
            CASE => {
                (engine_core::typed_call!(crate::game_update::FAMILY, 0x00a2_4180, crate::game_update::controls::keyboard_state(e, crate::word_as(controls), crate::word_as(ARGUMENT), crate::word_as(state)); registers controls, ARGUMENT, state).u32() != 0)
                    || (e.mem.u8(FLAG) != 0)
            }
            CASE_2 => {
                (engine_core::typed_call!(crate::game_update::FAMILY, 0x00a2_4180, crate::game_update::controls::keyboard_state(e, crate::word_as(controls), crate::word_as(ARGUMENT_2), crate::word_as(state)); registers controls, ARGUMENT_2, state)
                    .u32()
                    != 0)
                    || (e.mem.u8(FLAG_2) != 0)
            }
            _ => false,
        }
    } else {
        let button = match attack {
            CASE => VALUE,
            CASE_2 => VALUE_2,
            _ => VALUE_3,
        };
        let result = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_7a40,
            crate::interface::interface_manager_p2::interface_manager_check_menu_button(
                e,
                crate::word_as(button),
                crate::word_as(1u32)
            )
        );
        if held != 0 {
            result == 0
        } else {
            result == LIMIT
        }
    }
}

// Typed from 007f7830
pub fn invoke_get_milliseconds(e: &mut Engine, this: Ptr) {
    const TIME_GLOBALS: u32 = 0x011f_6394;
    const FIELD_28: u32 = 0x28;
    let now = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(TIME_GLOBALS))
    );
    let now = crate::native::to_float(f64::from(now)).to_bits();
    if (e.mem.u8(this.addr() + FIELD_28)) != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007f_7970,
            crate::interface::run_007f7770::fn_007f7970(
                e,
                crate::word_as(this),
                crate::word_as(engine_core::x87::x87_quiet_bits(now))
            )
        );
    }
}

// Typed from 007f7880
pub fn update_offset(e: &mut Engine, this: Ptr, duration: f32, amplitude: f32, frequency: f32) {
    const FIELD_28: u32 = 0x28;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const FIELD_38: u32 = 0x38;
    const FIELD_40: u32 = 0x40;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_48: u32 = 0x48;
    const FIELD_3C: u32 = 0x3c;
    let base = this.addr();
    e.mem.set_u8(base + FIELD_28, 1);
    let duration = engine_core::x87::x87_quiet_bits(duration.to_bits());
    e.mem.set_u32(base + FIELD_30, duration);
    e.mem.set_u32(base + FIELD_34, duration);
    e.mem.set_u32(
        base + FIELD_38,
        engine_core::x87::x87_quiet_bits(amplitude.to_bits()),
    );
    e.mem.set_u32(
        base + FIELD_40,
        engine_core::x87::x87_quiet_bits(frequency.to_bits()),
    );
    let start = component_milliseconds_as_float(e);
    e.mem.set_u32(base + FIELD_2C, start);
    e.mem
        .set_u32(base + FIELD_48, crate::native::to_float(0.0f64).to_bits());
    e.mem
        .set_u32(base + FIELD_3C, crate::native::to_float(0.0f64).to_bits());
}

// Typed from 007f7ee0
pub fn fo_rendered_menu_on_idle(e: &mut Engine, this: Ptr) -> bool {
    if !engine_core::typed_call!(
        super::FAMILY,
        0x007f_af10,
        super::rendered::on_idle(e, Ptr::new(this.addr()))
    ) {
        return false;
    }
    let now = component_milliseconds_as_float(e);
    engine_core::typed_call!(
        super::FAMILY,
        0x007f_8320,
        super::pipboy::update_knobs(
            e,
            this,
            f32::from_bits(engine_core::x87::x87_quiet_bits(now))
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_a220,
        crate::interface::control::fopipboymanager_invoke_check(e, crate::word_as(this))
    );
    true
}

// Typed from 007fa220
pub fn fopipboymanager_invoke_check(e: &mut Engine, _this: Ptr) {
    const MASK: u32 = 0xff;
    const STEP: u32 = 0x4bc;
    const LIMIT: u32 = 3;
    const LIMIT_2: i8 = 4;
    const PLAYER: u32 = 0x011d_ea3c;
    const ARGUMENT: u32 = 0x17;
    const TIME_ARGUMENT: u32 = 0x0101_2054;
    const TIMER: u32 = 0x011f_6394;
    if (engine_core::typed_call!(crate::interface::FAMILY, 0x0070_3d50, crate::interface::interface_cpp::interface_is_console_visible(e); registers ).u32() & MASK) != 0 {
        return;
    }
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    if e.mem.u32(interface.wrapping_add(STEP)) != LIMIT {
        return;
    }
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    if i8::from_ne_bytes([engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_4940, crate::extra_data::classes::byte_at_c(e, crate::word_as(interface)); registers interface).u32().to_le_bytes()[0]]) == LIMIT_2
    {
        return;
    }
    let player = e.mem.u32(PLAYER);
    let animation = engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(player), 1u8); words player, 1u32);
    let sequence = engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_1040,
        crate::animation::anim_object::current_sequence_of_group(
            e,
            crate::word_as(animation),
            0u32
        )
    )
    .addr();
    if sequence != 0 {
        let inner = engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0048_f7f0,
            crate::animation::anim_object::sequence_group(e, crate::word_as(sequence))
        )
        .addr();
        if (engine_core::typed_call!(crate::animation::FAMILY, 0x005f_2420, crate::animation::anim_group::kind(e, crate::word_as(inner))) != 1)
            && ((engine_core::typed_call!(crate::animation::FAMILY, 0x0049_4710, crate::animation::anim_object::group_loaded(e, crate::word_as(animation), crate::word_as(1u32)); registers animation, 1u32).u32() & MASK) != 0)
        {
            engine_core::typed_call!(crate::animation::FAMILY, 0x0049_4740, crate::animation::anim_object::play_group(e, crate::word_as(animation), crate::word_as(1u32), crate::word_as(1u32), crate::word_as(u32::MAX), crate::word_as(u32::MAX)); words animation, 1u32, 1u32, u32::MAX, u32::MAX);
        }
    }
    engine_core::typed_call!(crate::animation::FAMILY, 0x008e_eaa0, crate::animation::bs_group::animation_skip_update(e, crate::word_as(animation), crate::word_as(ARGUMENT)); words animation, ARGUMENT);
    let last = engine_core::x87::x87_quiet_bits(e.mem.u32(TIME_ARGUMENT));
    let time = crate::native::to_float(engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(TIMER))
    ))
    .to_bits();
    let player = e.mem.u32(PLAYER);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_1180,
        crate::animation::anim_object::update(
            e,
            crate::word_as(animation),
            crate::word_as(player),
            crate::word_as(time),
            crate::word_as(last)
        )
    );
    let player = e.mem.u32(PLAYER);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_3900,
        crate::animation::anim_object::update_movement(
            e,
            crate::word_as(animation),
            crate::word_as(player)
        )
    );
}

// Typed from 007fa7a0
pub fn fo_pipboy_manager_fade_light_effect(e: &mut Engine, this: Ptr, fade_out: u32) {
    const B1ST_PERSON_LIGHT_ON: u32 = 0x160;
    const TIMER: u32 = 0x011f_6394;
    const LIGHT_EFFECT_START: u32 = 0x164;
    const LIGHT_EFFECT_ON: u32 = 0x162;
    const MASK: u32 = 0xff;
    const LIGHT_EFFECT_END: u32 = 0x168;
    if e.mem.u8(this.byte_add(B1ST_PERSON_LIGHT_ON).addr()) == 0 {
        return;
    }
    let base = this.addr();
    let time = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(TIMER))
    );
    e.mem.set_u32(
        base + LIGHT_EFFECT_START,
        crate::native::to_float(f64::from(time)).to_bits(),
    );
    e.mem.set_u8(base + LIGHT_EFFECT_ON, 1);
    let end = if (fade_out & MASK) != 0 {
        0.0f32
    } else {
        1.0f32
    };
    e.mem.set_u32(base + LIGHT_EFFECT_END, end.to_bits());
}

// Typed from 007fb100
pub fn forenderedmenu_update_b_distort_active(e: &mut Engine, this: Ptr) {
    const B_DISTORT_ACTIVE: u32 = 0x95;
    const FIELD_98: u32 = 0x98;
    const FIELD_9C: u32 = 0x9c;
    e.mem.set_u8(this.byte_add(B_DISTORT_ACTIVE).addr(), 1);
    let now = component_now_milliseconds(e);
    e.mem.set_u32(this.addr() + FIELD_98, now);
    e.mem.set_u32(
        this.addr() + FIELD_9C,
        crate::native::to_float(0.0f64).to_bits(),
    );
}

// Typed from 007fb250
pub fn forenderedmenu_update_b_vert_hold_active(
    e: &mut Engine,
    this: Ptr,
    duration: f32,
    speed: f32,
) {
    const B_VERT_HOLD_ACTIVE: u32 = 0x60;
    const FIELD_68: u32 = 0x68;
    const VERT_HOLD_SPEED_SCALE: u32 = 0x0101_6978;
    const FIELD_6C: u32 = 0x6c;
    const FIELD_64: u32 = 0x64;
    const FIELD_70: u32 = 0x70;
    let base = this.addr();
    e.mem.set_u8(this.byte_add(B_VERT_HOLD_ACTIVE).addr(), 1);
    e.mem.set_u32(
        base + FIELD_68,
        engine_core::x87::x87_quiet_bits(duration.to_bits()),
    );
    let scale = e.mem.f64(VERT_HOLD_SPEED_SCALE);
    e.mem.set_u32(
        base + FIELD_6C,
        crate::native::to_float(
            (crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(speed.to_bits()),
            ))) * crate::native::Main24::narrow(scale))
            .wide(),
        )
        .to_bits(),
    );
    let now = component_now_milliseconds(e);
    e.mem.set_u32(base + FIELD_64, now);
    e.mem
        .set_u32(base + FIELD_70, crate::native::to_float(0.0f64).to_bits());
}

// Typed from 007fb2b0
pub fn forenderedmenu_update_b_shudder_active(
    e: &mut Engine,
    this: Ptr,
    duration: f32,
    intensity: f32,
    frequency: f32,
) {
    const B_SHUDDER_ACTIVE: u32 = 0x74;
    const FIELD_7C: u32 = 0x7c;
    const FIELD_80: u32 = 0x80;
    const FIELD_84: u32 = 0x84;
    const FIELD_78: u32 = 0x78;
    const FIELD_88: u32 = 0x88;
    let base = this.addr();
    e.mem.set_u8(this.byte_add(B_SHUDDER_ACTIVE).addr(), 1);
    e.mem.set_u32(
        base + FIELD_7C,
        engine_core::x87::x87_quiet_bits(duration.to_bits()),
    );
    e.mem.set_u32(
        base + FIELD_80,
        engine_core::x87::x87_quiet_bits(intensity.to_bits()),
    );
    e.mem.set_u32(
        base + FIELD_84,
        engine_core::x87::x87_quiet_bits(frequency.to_bits()),
    );
    let now = component_now_milliseconds(e);
    e.mem.set_u32(base + FIELD_78, now);
    e.mem
        .set_u32(base + FIELD_88, crate::native::to_float(0.0f64).to_bits());
}

// Typed from 007fb530
pub fn forenderedmenu_update_float_function(e: &mut Engine, this: Ptr, time: f32) {
    const RECORD: u32 = 0x011d_b408;
    const RECORD_2: u32 = 0x011d_b3a4;
    const FIELD_8C: u32 = 0x8c;
    const RECORD_3: u32 = 0x011d_b424;
    const FIELD_90: u32 = 0x90;
    let scale = component_setting_float_3(e, RECORD);
    let product = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(time.to_bits()),
        ))) * crate::native::Main24::narrow(scale))
        .wide(),
    )
    .to_bits();
    let wave = f64::from(engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00c5_d320,
        crate::geometry::noise::sample(
            e,
            crate::word_as(engine_core::x87::x87_quiet_bits(product))
        )
    ));
    let doubled = crate::native::to_float(
        (crate::native::Main24::narrow(wave) + crate::native::Main24::narrow(wave)).wide(),
    )
    .to_bits();
    let brighten = component_setting_float_3(e, RECORD_2);
    e.mem.set_u32(
        this.addr() + FIELD_8C,
        crate::native::to_float(
            (crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(doubled),
            ))) * crate::native::Main24::narrow(brighten))
            .wide(),
        )
        .to_bits(),
    );
    let radius = component_setting_float_3(e, RECORD_3);
    e.mem.set_u32(
        this.addr() + FIELD_90,
        crate::native::to_float(
            (crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(doubled),
            ))) * crate::native::Main24::narrow(radius))
            .wide(),
        )
        .to_bits(),
    );
}

// Typed from 007fbee0
pub fn fo_rendered_menu_do_effect(
    e: &mut Engine,
    this: Ptr,
    texture: u32,
    second: u32,
    third: u32,
) {
    const FIELD_40: u32 = 0x40;
    const EFFECT_BLUR_RADIUS: u32 = 0x011a_e5e8;
    const FIELD_44: u32 = 0x44;
    const EFFECT_BLUR_INTENSITY: u32 = 0x011a_e5ec;
    const FIELD_48: u32 = 0x48;
    const EFFECT_SCANLINE_SCALE: u32 = 0x011a_e5f0;
    const EFFECT_VERTICAL_OFFSET: u32 = 0x0120_07e8;
    const EFFECT_SCANLINES_POINTER: u32 = 0x0120_0810;
    const SCANLINES_TEXTURE: u32 = 0xbc;
    const EFFECT_TEXTURE_POINTER: u32 = 0x0120_0818;
    const FIELD_18: u32 = 0x18;
    const ARGUMENT: u32 = 0xfb0;
    const EFFECT_HEIGHT: u32 = 0x011a_e5f4;
    const B_BURST_ACTIVE: u32 = 0x4d;
    const FIELD_5C: u32 = 0x5c;
    const B_VERT_HOLD_ACTIVE: u32 = 0x60;
    const FIELD_70: u32 = 0x70;
    const B_SHUDDER_ACTIVE: u32 = 0x74;
    const FIELD_88: u32 = 0x88;
    const FIELD_8C: u32 = 0x8c;
    const FIELD_90: u32 = 0x90;
    const B_DISTORT_ACTIVE: u32 = 0x95;
    const DISTORT_LENGTH_SETTING: u32 = 0x011d_b520;
    const EFFECT_DISTORT_LENGTH: u32 = 0x0120_07f0;
    const DISTORT_EFFECT_SETTING: u32 = 0x011d_b464;
    const EFFECT_DISTORT_SETTING: u32 = 0x011a_e5f8;
    const FIELD_9C: u32 = 0x9c;
    const EFFECT_DISTORT_POSITION: u32 = 0x0120_07f4;
    const EFFECT_DISTORT_FLAG: u32 = 0x0120_07f8;
    const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
    const COUNT: u32 = 4;
    const FIELD_C0: u32 = 0xc0;
    const VALUE: u32 = 4;
    const EFFECT_TINT: u32 = 0x0120_0800;
    const B_USE_PARTIAL_SCREEN_GEOMETRY: u32 = 0x2a;
    const FIELD_C: u32 = 0xc;
    const EFFECT_THIRD: u32 = 0x0120_07ec;
    const ARGUMENT_2: u32 = 0xa;
    let base = this.addr();
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    for (offset, global) in [
        (FIELD_40, EFFECT_BLUR_RADIUS),
        (FIELD_44, EFFECT_BLUR_INTENSITY),
        (FIELD_48, EFFECT_SCANLINE_SCALE),
    ] {
        let value = engine_core::x87::x87_quiet_bits(e.mem.u32(base + offset));
        e.mem.set_u32(global, value);
    }
    e.mem.set_u32(
        EFFECT_VERTICAL_OFFSET,
        crate::native::to_float(0.0f64).to_bits(),
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(
            e,
            crate::word_as(EFFECT_SCANLINES_POINTER),
            crate::word_as(base + SCANLINES_TEXTURE)
        )
    );
    let inner = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_c320,
        crate::scene::helpers::rendered_texture(e, crate::word_as(texture), 0u32)
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(EFFECT_TEXTURE_POINTER),
            crate::word_as(inner)
        )
    );
    let pipboy = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_5990,
        crate::interface::interface_cpp::interface_get_pipboy(e)
    );
    let height = if base == pipboy {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_7860,
            crate::interface::interface_manager_p2::interface_manager_get_menu_height(e)
        ))
        .f64()
    } else {
        let tile = e.mem.u32(base + FIELD_18);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(ARGUMENT)); registers tile, ARGUMENT).f64()
    };
    e.mem
        .set_u32(EFFECT_HEIGHT, crate::native::to_float(height).to_bits());
    if e.mem.u8(this.byte_add(B_BURST_ACTIVE).addr()) != 0 {
        for global in [EFFECT_BLUR_INTENSITY, EFFECT_BLUR_RADIUS] {
            let factor = (crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(e.mem.u32(base + FIELD_5C)),
            ))) + crate::native::Main24::narrow(1.0f64))
            .wide();
            let value = (crate::native::Main24::narrow(factor)
                * crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(global))))
            .wide();
            e.mem
                .set_u32(global, crate::native::to_float(value).to_bits());
        }
    }
    if e.mem.u8(this.byte_add(B_VERT_HOLD_ACTIVE).addr()) != 0 {
        let height = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_7860,
            crate::interface::interface_manager_p2::interface_manager_get_menu_height(e)
        ))
        .f64();
        let value = (crate::native::Main24::narrow(height)
            * crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(base + FIELD_70))))
        .wide();
        e.mem.set_u32(
            EFFECT_VERTICAL_OFFSET,
            crate::native::to_float(value).to_bits(),
        );
    }
    if e.mem.u8(this.byte_add(B_SHUDDER_ACTIVE).addr()) != 0 {
        let height = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_7860,
            crate::interface::interface_manager_p2::interface_manager_get_menu_height(e)
        ))
        .f64();
        let value = (crate::native::Main24::narrow(height)
            * crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(base + FIELD_88))))
        .wide();
        let value = (crate::native::Main24::narrow(value)
            + crate::native::Main24::narrow(engine_core::x87::x87_m32(
                e.mem.u32(EFFECT_VERTICAL_OFFSET),
            )))
        .wide();
        e.mem.set_u32(
            EFFECT_VERTICAL_OFFSET,
            crate::native::to_float(value).to_bits(),
        );
    }
    for (global, offset) in [
        (EFFECT_BLUR_INTENSITY, FIELD_8C),
        (EFFECT_BLUR_RADIUS, FIELD_90),
    ] {
        let value = (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(e.mem.u32(global)),
        ))) + crate::native::Main24::narrow(engine_core::x87::x87_m32(
            e.mem.u32(base + offset),
        )))
        .wide();
        e.mem
            .set_u32(global, crate::native::to_float(value).to_bits());
    }
    if e.mem.u8(this.byte_add(B_DISTORT_ACTIVE).addr()) != 0 {
        let length = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(DISTORT_LENGTH_SETTING))
        );
        let length = engine_core::x87::x87_quiet_bits(e.mem.u32(length));
        e.mem.set_u32(EFFECT_DISTORT_LENGTH, length);
        let setting = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(DISTORT_EFFECT_SETTING))
        );
        let setting = engine_core::x87::x87_quiet_bits(e.mem.u32(setting));
        e.mem.set_u32(EFFECT_DISTORT_SETTING, setting);
        let position = engine_core::x87::x87_quiet_bits(e.mem.u32(base + FIELD_9C));
        e.mem.set_u32(EFFECT_DISTORT_POSITION, position);
        e.mem.set_u8(EFFECT_DISTORT_FLAG, 1u8);
    } else {
        e.mem.set_u32(
            EFFECT_DISTORT_LENGTH,
            crate::native::to_float(0.0f64).to_bits(),
        );
        e.mem.set_u32(
            EFFECT_DISTORT_SETTING,
            crate::native::to_float(0.0f64).to_bits(),
        );
        let minus_one = engine_core::x87::x87_quiet_bits(e.mem.u32(MINUS_ONE_FLOAT));
        e.mem.set_u32(EFFECT_DISTORT_POSITION, minus_one);
    }
    for i in 0..COUNT {
        let word = e.mem.u32((base + FIELD_C0) + VALUE * i);
        e.mem.set_u32(EFFECT_TINT + VALUE * i, word);
    }
    if (e
        .mem
        .u8(this.byte_add(B_USE_PARTIAL_SCREEN_GEOMETRY).addr())
        != 0)
        && ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_C)
        )) == 0)
    {
        let first = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_7860,
            crate::interface::interface_manager_p2::interface_manager_get_menu_height(e)
        ))
        .f64();
        let first = crate::native::to_float(first).to_bits();
        let second_height = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_7860,
            crate::interface::interface_manager_p2::interface_manager_get_menu_height(e)
        ))
        .f64();
        let second_height = crate::native::to_float(second_height).to_bits();
        let manager = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004e_3270,
            crate::game_update::image_space::image_space_manager(e)
        );
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b8_c3b0,
            crate::shader::image_manager::partial_screen(
                e,
                crate::word_as(manager),
                crate::word_as(second_height),
                crate::word_as(first),
                crate::word_as(base + FIELD_C)
            )
        );
    }
    if e.mem
        .u8(this.byte_add(B_USE_PARTIAL_SCREEN_GEOMETRY).addr())
        != 0
    {
        let geometry = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_C)
        );
        let manager = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004e_3270,
            crate::game_update::image_space::image_space_manager(e)
        );
        engine_core::typed_call!(crate::interface::FAMILY, 0x007f_beb0, crate::interface::lifecycle::ni_pointer_update_pointer_set(e, crate::word_as(manager), crate::word_as(1u8), crate::word_as(geometry)); words manager, 1u8, geometry);
    }
    e.mem.set_u32(EFFECT_THIRD, third);
    let renderer = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004e_3270,
        crate::game_update::image_space::image_space_manager(e)
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b9_7550,
        crate::shader::image_manager::render_indexed(
            e,
            crate::word_as(manager),
            crate::word_as(ARGUMENT_2),
            crate::word_as(renderer),
            crate::word_as(texture),
            crate::word_as(second),
            0,
            1
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(EFFECT_TEXTURE_POINTER),
            engine_core::Ptr::new(0)
        )
    );
}

// Typed from 007fc2d0
pub fn fo_rendered_menu_prepare_geometry(e: &mut Engine, this: Ptr, geometry: u32) {
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 0x1c;
    const ARGUMENT_2: u32 = 6;
    const BASE_LIGHT_COLOR: u32 = 0x011f_4998;
    const FRAME_BYTES: u32 = 0xc;
    let kind = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_8220,
        crate::cell_refs::fields::extradataobjects_return_constant(e)
    );
    let property = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(geometry),
            crate::word_as(kind)
        )
    );
    let default = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_10)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_8230,
        crate::cell_refs::lifecycle::extradataobjects_update_ni_pointer_assign(
            e,
            crate::word_as(property),
            crate::word_as(default)
        )
    );
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(geometry),
            crate::word_as(0u32)
        )
    ) == 0
    {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
        );
        let property = if block == 0 {
            0u32
        } else {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_91c0,
                crate::cell_refs::operations::ni_alpha_property_construct(e, crate::word_as(block))
            )
            .addr()
        };
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0049_ed90, crate::dispatch::forward::bgsautowater_forward(e, crate::word_as(property), 0u8); words property, 0u32);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_9340, crate::cell_refs::operations::ni_alpha_property_set_field_1(e, crate::word_as(property), crate::word_as(ARGUMENT_2)); words property, ARGUMENT_2);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_9390, crate::cell_refs::operations::ni_alpha_property_set_field_5(e, crate::word_as(property), crate::word_as(0u32)); words property, 0u32);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9410,
            crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
                e,
                crate::word_as(geometry),
                crate::word_as(property)
            )
        );
    }
    let kind = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_f350,
        crate::cell_refs::fields::bipedanim_return_constant_2(e)
    );
    let property = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(geometry),
            crate::word_as(kind)
        )
    );
    if property != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_c450,
            crate::forms::run_004bc3d0::fn_004bc450(
                e,
                crate::word_as(property),
                crate::word_as(BASE_LIGHT_COLOR)
            )
        );
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(geometry))
    );
    e.with_stack(FRAME_BYTES, |e, update| {
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(update), crate::word_as(crate::native::to_float(0.0f64).to_bits()), 0u8, 0u8); words update, crate::native::to_float(0.0f64).to_bits(), 0u32, 0u32);
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(geometry), crate::word_as(update)));
    });
}

// Typed from 007fecc0
pub fn update_time(e: &mut Engine, this: Ptr) {
    const FIELD_158: u32 = 0x158;
    const TIMER: u32 = 0x011f_6394;
    const FIELD_15C: u32 = 0x15c;
    const FIELD_160: u32 = 0x160;
    let base = this.addr();
    e.mem.set_u8(base + FIELD_158, 1);
    let time = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(TIMER))
    );
    e.mem.set_u32(
        base + FIELD_15C,
        crate::native::to_float(f64::from(time)).to_bits(),
    );
    e.mem.set_u32(base + FIELD_160, 0);
}

// Typed from 007ff740
pub fn forenderedterminal_invoke_menu_light(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 0xc;
    const SLOT: u32 = 0xe8;
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0068_38b0,
        crate::dispatch::scene::collision_word(e, crate::word_as(this))
    ) != 0
    {
        let node = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0068_38b0,
            crate::dispatch::scene::collision_word(e, crate::word_as(this))
        );
        engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(node), 1u8); words node, 1u32);
        e.with_stack(FRAME_BYTES, |e, data| {
            engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(data), crate::word_as(crate::native::to_float(0.0f64).to_bits()), 0u8, 0u8); words data, crate::native::to_float(0.0f64).to_bits(), 0u32, 0u32);
            let node = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0068_38b0, crate::dispatch::scene::collision_word(e, crate::word_as(this)));
            engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(node), crate::word_as(data)));
        });
    }
    let scene = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 1u32)
    );
    let root = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0055_85e0,
        crate::scene::frame::held_at_8(e, crate::word_as(this))
    );
    e.vcall(scene, SLOT, &args![root]);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_b0b0,
        crate::interface::operations::forenderedmenu_clear(e, crate::word_as(this))
    );
}

// Typed from 007ff820
pub fn fo_rendered_terminal_on_idle(e: &mut Engine, this: Ptr) -> bool {
    const B_FADING_OUT: u32 = 0xec;
    const FIELD_E8: u32 = 0xe8;
    if e.mem.u8(this.byte_add(B_FADING_OUT).addr()) != 0 {
        let done = (component_terminal_geometry(e) == 0)
            || ({
                let geometry = component_terminal_geometry(e);
                (!engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x007f_f8c0,
                    crate::dispatch::forward::forenderedterminal_forward(
                        e,
                        crate::word_as(Ptr::<()>::new(geometry))
                    )
                )) || ({
                    let geometry = component_terminal_geometry(e);
                    let fade = engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_2c40, crate::pathing::pathfind_accessors::max_distance(e, crate::word_as(geometry)); registers geometry).f64();
                    (f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
                        e.mem.u32(this.addr() + FIELD_E8),
                    )))) == fade
                })
            });
        if done {
            let manager = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            );
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_81d0,
                crate::interface::framed::interface_manager_enter_rendered_menu(
                    e,
                    crate::word_as(manager),
                    0u32
                )
            );
            return true;
        }
        let geometry = component_terminal_geometry(e);
        let fade = engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_2c40, crate::pathing::pathfind_accessors::max_distance(e, crate::word_as(geometry)); registers geometry).f64();
        e.mem.set_u32(
            this.addr() + FIELD_E8,
            crate::native::to_float(fade).to_bits(),
        );
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x007f_af10,
        super::rendered::on_idle(e, Ptr::new(this.addr()))
    )
}

// Typed from 007ffaf0
pub fn fo_rendered_terminal_fade_out(e: &mut Engine, this: Ptr) {
    const B_FADING_OUT: u32 = 0xec;
    const FIELD_E8: u32 = 0xe8;
    if component_terminal_geometry(e) != 0 {
        let old = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007f_fb80,
            crate::interface::methods::forenderedterminal_query_setting_value_address(e)
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007f_fb60,
            crate::dispatch::forward::forenderedterminal_forward_3(e, 0u32)
        );
        let geometry = component_terminal_geometry(e);
        engine_core::typed_call!(
            crate::culling::FAMILY,
            0x00b4_dfd0,
            crate::culling::fade::set_range(e, crate::word_as(geometry), 0.0, 0.0)
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007f_fb60,
            crate::dispatch::forward::forenderedterminal_forward_3(e, crate::word_as(old))
        );
    }
    e.mem.set_u8(this.byte_add(B_FADING_OUT).addr(), 1);
    e.mem.set_u32(
        this.addr() + FIELD_E8,
        crate::native::to_float(1.0f64).to_bits(),
    );
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0070_13e0, fadermanager_get_offset(Ptr) -> f32),
        entry!(0x0070_9430, tes_object_weap_get_ammo_regen_rate(Ptr, bool) -> f64),
        entry!(0x0070_ee30, interfacemanager_read_global() -> bool),
        entry!(0x0071_3c00, interfacemanager_destruct()),
        entry!(
            0x0071_57b0,
            interface_manager_clear_over_tile_target(Ptr, u8)
        ),
        entry!(0x0071_6910, interface_manager_tile_is_accepting_events(Ptr, u32) -> bool),
        entry!(0x0071_6aa0, interfacemanager_update_get_manager(Ptr, i32)),
        entry!(0x0071_7230, interfacemanager_test_offset(Ptr, u32) -> bool),
        entry!(0x0071_7740, interface_manager_set_cursor_alpha(i32)),
        entry!(0x0071_7820, interfacemanager_query_record() -> f64),
        entry!(0x0072_6df0, recipe_menu_recipe_menu(Ptr) -> Ptr),
        entry!(0x0072_8420, recipe_menu_do_gamepad(Ptr, u32, u32) -> bool),
        entry!(0x0073_af90, book_menu_attach_tile_by_id(Ptr, i32, u32)),
        entry!(0x0073_b430, bookmenu_get_step(u32) -> u32),
        entry!(0x0075_37b0, char_gen_menu_close()),
        entry!(0x0075_3870, char_gen_menu_do_enter(Ptr, i32, u32)),
        entry!(0x0075_4330, chargenmenu_update_ftol(u32, u32)),
        entry!(0x0075_4460, chargenmenu_invoke_player_set_value(u32, u32)),
        entry!(0x0075_4530, char_gen_menu_tag_skills_func(u32, u32)),
        entry!(0x0075_45a0, char_gen_menu_set_display_string(Ptr, u32)),
        entry!(0x0075_77f0, computers_menu_computers_menu(Ptr) -> Ptr),
        entry!(0x0075_9560, computers_menu_redisplay(u32, u32)),
        entry!(0x0075_cf70, container_menu_do_leave(Ptr, u32, u32)),
        entry!(0x0075_e0b0, container_menu_pickpocket_check(Ptr, u32, i32) -> bool),
        entry!(0x0076_28c0, dialog_menu_do_gamepad(Ptr, i32, u32) -> bool),
        entry!(0x0077_00f0, hudmainmenu_update_offset(Ptr, Ptr) -> f64),
        entry!(0x0077_28f0, hud_main_menu_set_region_text(Ptr)),
        entry!(0x0077_2aa0, hudmainmenu_update_global(Ptr)),
        entry!(0x0077_2c30, hud_main_menu_set_worldspace_text(Ptr)),
        entry!(0x0077_3050, hudmainmenu_initialize_globals()),
        entry!(
            0x0077_37c0,
            hud_main_menu_update_radiation_meter_conditions(Ptr, f32, f32)
        ),
        entry!(0x0077_4800, hud_main_menu_set_brightness(Ptr, u32)),
        entry!(0x0077_c440, hudmainmenu_update_global_2(u32)),
        entry!(0x0077_e4f0, hudmainmenu_invoke_global(Ptr)),
        entry!(0x0077_f890, hudmainmenu_invoke_tile_offset(Ptr, i32)),
        entry!(0x0077_fa00, inventory_menu_inventory_menu(Ptr) -> Ptr),
        entry!(0x0078_0c00, inventorymenu_invoke_get_float_trait(u32)),
        entry!(0x0078_0f70, inventorymenu_read_global_first() -> bool),
        entry!(0x0078_23d0, inventory_menu_do_gamepad_up_event(Ptr, i32, u32) -> bool),
        entry!(0x0078_6170, levelupmenu_for_each(u32, u32)),
        entry!(0x0078_66e0, level_up_menu_set_display_string(Ptr, u32)),
        entry!(0x0079_2760, lovetestermenu_run(Ptr) -> f64),
        entry!(0x0079_4d80, special_book_menu_get_total_points_used(Ptr) -> u32),
        entry!(0x0079_5390, lovetestermenu_set_offset(u32)),
        entry!(0x0079_5580, lovetestermenu_invoke_offset(u32)),
        entry!(0x007a_e160, menu_option_is_selected(Ptr) -> bool),
        entry!(0x007a_f770, race_sex_menu_on_face_slider_change(Ptr, u32)),
        entry!(0x007b_3740, menu_option_get_value(Ptr) -> i32),
        entry!(
            0x007b_3840,
            racesexmenu_update_get_float_trait(Ptr, u32, u32)
        ),
        entry!(0x007b_39b0, racesexmenu_query_add_user_trait(Ptr) -> i32),
        entry!(0x007b_3ca0, menu_option_list_add_slider_option(Ptr, u32, u32, i32, i32, i32, f32) -> Ptr),
        entry!(0x007b_41c0, racesexmenu_update_list_advance(Ptr, u32) -> u32),
        entry!(0x007b_4210, racesexmenu_update_list_advance_2(Ptr, u32) -> u32),
        entry!(0x007b_4930, racesexmenu_update_get_float_trait_2(Ptr)),
        entry!(0x007b_8d30, roulette_menu_construct(Ptr) -> Ptr),
        entry!(0x007c_04d0, sleep_wait_menu_do_gamepad(Ptr, i32, u32) -> bool),
        entry!(0x007c_6440, special_book_menu_do_gamepad(Ptr, u32, u32) -> bool),
        entry!(0x007c_a4d0, specialbookmenu_set_offset(u32)),
        entry!(0x007c_a700, specialbookmenu_invoke_offset(u32)),
        entry!(0x007c_a7a0, specialbookmenu_invoke_offset_2(u32)),
        entry!(0x007c_e8f0, start_menu_waiting_for_control_remap_button_press(Ptr) -> bool),
        entry!(0x007c_f7e0, start_menu_do_enter(Ptr, u32, Ptr)),
        entry!(0x007d_1750, startmenu_update_float_set(Ptr)),
        entry!(0x007d_1bb0, startmenu_update_record(Ptr)),
        entry!(0x007d_1d10, startmenu_update_record_2(Ptr)),
        entry!(0x007d_1e60, startmenu_update_record_3(Ptr)),
        entry!(0x007d_1fb0, startmenu_update_record_4(Ptr)),
        entry!(0x007d_2510, startmenu_update_record_5(Ptr)),
        entry!(0x007d_2650, startmenu_update_record_6(Ptr)),
        entry!(0x007d_2eb0, startmenu_update_float_slot(Ptr)),
        entry!(0x007d_35c0, startmenu_read_global()),
        entry!(0x007d_60b0, startmenu_query_case(Ptr, i32) -> u32),
        entry!(0x007d_61e0, start_menu_fade(Ptr, u32, bool, u32, f32)),
        entry!(
            0x007d_62e0,
            startmenu_invoke_save_load_list_set_enabled(Ptr)
        ),
        entry!(0x007d_6730, startmenu_invoke_list_container_valid(Ptr)),
        entry!(0x007e_3750, surgerymenu_invoke_fixed_string_construct(Ptr)),
        entry!(0x007e_41f0, surgerymenu_invoke_screen(i32, i32)),
        entry!(
            0x007e_4fe0,
            surgerymenu_invoke_fixed_string_construct_2(f32, f32, f32)
        ),
        entry!(0x007e_5170, surgery_menu_shutdown_3d_elements()),
        entry!(0x007e_6780, menu_construct(Ptr) -> Ptr),
        entry!(0x007e_7280, trait_menu_do_click(Ptr, u32, u32)),
        entry!(0x007e_8db0, tutorial_menu_do_click(Ptr, i32, u32)),
        entry!(0x007e_eb50, is_desired_attack_control_pressed(u32, u8, u32) -> bool),
        entry!(0x007f_7830, invoke_get_milliseconds(Ptr)),
        entry!(0x007f_7880, update_offset(Ptr, f32, f32, f32)),
        entry!(0x007f_7ee0, fo_rendered_menu_on_idle(Ptr) -> bool),
        entry!(0x007f_a220, fopipboymanager_invoke_check(Ptr)),
        entry!(0x007f_a7a0, fo_pipboy_manager_fade_light_effect(Ptr, u32)),
        entry!(0x007f_b100, forenderedmenu_update_b_distort_active(Ptr)),
        entry!(
            0x007f_b250,
            forenderedmenu_update_b_vert_hold_active(Ptr, f32, f32)
        ),
        entry!(
            0x007f_b2b0,
            forenderedmenu_update_b_shudder_active(Ptr, f32, f32, f32)
        ),
        entry!(0x007f_b530, forenderedmenu_update_float_function(Ptr, f32)),
        entry!(0x007f_bee0, fo_rendered_menu_do_effect(Ptr, u32, u32, u32)),
        entry!(0x007f_c2d0, fo_rendered_menu_prepare_geometry(Ptr, u32)),
        entry!(0x007f_ecc0, update_time(Ptr)),
        entry!(0x007f_f740, forenderedterminal_invoke_menu_light(Ptr)),
        entry!(0x007f_f820, fo_rendered_terminal_on_idle(Ptr) -> bool),
        entry!(0x007f_faf0, fo_rendered_terminal_fade_out(Ptr)),
    ]
}
