//! Local storage, closures and streaming records.

use super::components::component_set_selected_trait;
use super::components::component_set_trait_from_int;
use super::components::component_tile_value;
use super::control::component_hide_unchosen;
use super::control::component_now_milliseconds;
use super::control::component_player_value_3 as component_player_value;
use super::control::component_set_button_culled;
use super::control::component_set_string;
use super::lanes::component_is_actor;
use crate::native::Real;
use engine_core::x87::x87_step;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

pub(super) fn component_text_byte(e: &mut Engine, this: Ptr, ahead: u32) -> u8 {
    const P_FILE_DATA: u32 = 0x3c;
    const I_FILE_OFFSET: u32 = 0x34;
    let data = e.mem.u32(this.byte_add(P_FILE_DATA).addr());
    let position = e.mem.u32(this.byte_add(I_FILE_OFFSET).addr());
    e.mem.u8(data.wrapping_add(position).wrapping_add(ahead))
}

pub(super) fn component_advance(e: &mut Engine, this: Ptr, step: u32) {
    const I_FILE_OFFSET: u32 = 0x34;
    let position = e
        .mem
        .u32(this.byte_add(I_FILE_OFFSET).addr())
        .wrapping_add(step);
    e.mem.set_u32(this.byte_add(I_FILE_OFFSET).addr(), position);
}

fn component_setting_set(e: &mut Engine, setting: u32) -> bool {
    let text = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(setting))
    );
    e.mem.u8(text) != 0
}

fn component_interpolate(
    hundred: u32,
    zero: u32,
    one: u32,
    healed: u32,
    e: &mut Engine,
    low: u32,
) -> u32 {
    let value = e
        .call(0x004b_3ab0, &args![hundred, low, zero, one, healed])
        .f64();
    crate::native::to_float(value).to_bits()
}

// Typed from 007e5e30
pub fn limb_skin_index(_e: &mut Engine, _this: Ptr, limb: i32) -> u32 {
    const WHOLE_BODY: i32 = -1;
    const WHOLE_BODY_SKIN: u32 = 6;
    const FIRST_LIMB: i32 = 0x19;
    const SKINS: [u32; 6] = [5, 0, 1, 3, 2, 4];
    if limb == WHOLE_BODY {
        return WHOLE_BODY_SKIN;
    }
    let index = limb.wrapping_sub(FIRST_LIMB) as u32;
    SKINS.get(index as usize).copied().unwrap_or_default()
}

fn component_skin_of(this: Ptr, e: &mut Engine, limb: i32) -> u32 {
    const SURGERY_MENU_ME: u32 = 0x011d_ada4;
    const STEP: u32 = 0xc8;
    const STRIDE: u32 = 4;
    let index = engine_core::typed_call!(super::FAMILY, 0x007e_5e30, limb_skin_index(e, this, limb); inline);
    let me = e.mem.u32(SURGERY_MENU_ME);
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(
            e,
            me.wrapping_add(STEP)
                .wrapping_add(index.wrapping_mul(STRIDE))
        )
    )
}

fn component_checkmark(base: u32, e: &Engine) -> u32 {
    const FIELD_6C: u32 = 0x6c;
    e.mem.u32(base + FIELD_6C)
}

fn component_play_sound(e: &mut Engine, handle: u32, name: u32) {
    const ARGUMENT: u32 = 0x121;
    let audio = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    let sound = e
        .call(0x00ad_7550, &args![audio, handle, name, ARGUMENT])
        .u32();
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8830,
        crate::bs_audio::handle::play(e, crate::word_as(sound), crate::word_as(0u32))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
    );
}

pub(super) fn component_tile_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const TILES: u32 = 0x28;
    const STRIDE: u32 = 4;
    e.mem.u32(
        this.addr()
            .wrapping_add(TILES)
            .wrapping_add(index.wrapping_mul(STRIDE)),
    )
}

fn component_local(frame: Ptr, offset: u32) -> u32 {
    const FIELD_40: u32 = 0x40;
    (frame.addr() + FIELD_40) - offset
}

fn component_local_2(frame: Ptr, offset: u32) -> u32 {
    const FIELD_68: u32 = 0x68;
    (frame.addr() + FIELD_68) - offset
}

// Typed from 0075e240
pub fn container_menu_get_stolen_value(
    e: &mut Engine,
    this: Ptr,
    item: u32,
    count: i32,
    unowned: u8,
) -> i32 {
    const P_CONTAINER_REF: u32 = 0x74;
    let value = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_d400,
        crate::forms::inventory_updates::item_change_get_item_value(e, crate::word_as(item))
    ));
    let value = e
        .call(
            0x0040_6d90,
            &args![crate::native::to_float(value).to_bits()],
        )
        .i32();
    let mut left = count;
    let mut total = 0i32;
    let reference = e.mem.u32(this.byte_add(P_CONTAINER_REF).addr());
    let owner = if component_is_actor(e, reference) {
        e.mem.u32(this.byte_add(P_CONTAINER_REF).addr())
    } else {
        let reference = e.mem.u32(this.byte_add(P_CONTAINER_REF).addr());
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7790,
            crate::cell_refs::refr_ownership::owner(e, crate::word_as(reference))
        )
    };
    let mut node = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, item)
    );
    while (left > 0) && (node != 0) {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let extra = e.mem.u32(slot);
        let extra_owner = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8660,
            crate::extra_data::access::ownership(e, crate::word_as(extra))
        );
        let counts = if (extra_owner == 0) && (unowned != 0) {
            true
        } else if extra_owner != 0 {
            let slot = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, node)
            );
            let extra = e.mem.u32(slot);
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8660,
                crate::extra_data::access::ownership(e, crate::word_as(extra))
            ) == owner
        } else {
            false
        };
        if counts {
            let slot = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, node)
            );
            let extra = e.mem.u32(slot);
            let stack = i32::from(i16::from_ne_bytes(
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8770,
                    crate::extra_data::access::count(e, crate::word_as(extra))
                )
                .to_ne_bytes(),
            ));
            total = stack.wrapping_mul(value).wrapping_add(total);
        }
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let extra = e.mem.u32(slot);
        let stack = i32::from(i16::from_ne_bytes(
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8770,
                crate::extra_data::access::count(e, crate::word_as(extra))
            )
            .to_ne_bytes(),
        ));
        left = left.wrapping_sub(stack);
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    if unowned != 0 {
        total = left.wrapping_mul(value).wrapping_add(total);
    }
    total
}

// Typed from 00760b80
pub fn creditsmenu_initialize_limit(e: &mut Engine, this: Ptr) {
    const LIMIT: u8 = 0x3e;
    const I_FILE_OFFSET: u32 = 0x34;
    const I_FILE_SIZE: u32 = 0x38;
    loop {
        let byte = component_text_byte(e, this, 0);
        component_advance(e, this, 1);
        if (byte == LIMIT)
            || (e.mem.u32(this.byte_add(I_FILE_OFFSET).addr())
                >= e.mem.u32(this.byte_add(I_FILE_SIZE).addr()))
        {
            return;
        }
    }
}

// Typed from 00795630
pub fn lovetestermenu_invoke_get_total_points_used(e: &mut Engine, button: u32) {
    const FIELD_24: u32 = 0x24;
    const LIMIT: i32 = 0xa;
    const MENU_INSTANCE: u32 = 0x011d_a2c8;
    const FIELD_58: u32 = 0x58;
    let index = e.mem.i32(button + FIELD_24);
    if index == (-1) {
        return;
    }
    let value = component_player_value(e, u32::from_ne_bytes(index.to_ne_bytes()));
    let culled = if value >= LIMIT {
        true
    } else if e.mem.u32(MENU_INSTANCE) == 0 {
        false
    } else {
        let instance = e.mem.u32(MENU_INSTANCE);
        let used = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0079_4d80,
            crate::interface::control::special_book_menu_get_total_points_used(
                e,
                crate::word_as(instance)
            )
        ))
        .i32();
        used >= (e.mem.i32(e.mem.u32(MENU_INSTANCE) + FIELD_58))
    };
    component_set_button_culled(e, button, culled);
    component_hide_unchosen(e, button, index);
}

// Typed from 007b4140
pub fn racesexmenu_invoke_highlight_value(e: &mut Engine, this: Ptr) {
    const HIGHLIGHT_VALUE: u32 = 0x0101_62c0;
    if e.mem.u32(this.addr()) == 0 {
        return;
    }
    let value = engine_core::x87::x87_quiet(f32::from_bits(e.mem.u32(HIGHLIGHT_VALUE)));
    component_set_selected_trait(e, this, value);
}

// Typed from 007c0220
pub fn sleep_wait_menu_do_click(e: &mut Engine, this: Ptr, id: i32, _tile: u32) {
    const CASE: i32 = 4;
    const SLEEPING_IN_BED: u32 = 0x45;
    const SETTING: u32 = 0x011d_89f0;
    const SETTING_2: u32 = 0x011d_8974;
    const OBJECT: u32 = 0x011d_e134;
    const SETTING_3: u32 = 0x011c_3e7c;
    const FADER_MANAGER: u32 = 0x011d_8804;
    const RESTING_ACTIVE: u32 = 0x44;
    const FIELD_38: u32 = 0x38;
    const ARGUMENT: u32 = 0xfaf;
    const TILE_1: u32 = 0x2c;
    const CURRENT_VALUE_TRAIT: u32 = 0x011d_a918;
    const PLAYER: u32 = 0x011d_ea3c;
    const ARGUMENT_2: u32 = 0x17;
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    const CASE_2: i32 = 5;
    const ARGUMENT_3: u32 = 2;
    let base = this.addr();
    match id {
        CASE => {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_7280,
                crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
                    e,
                    crate::word_as(1u32)
                )
            );
            let in_bed = e.mem.u8(base + SLEEPING_IN_BED) != 0;
            let save = (in_bed && component_setting_set(e, SETTING))
                || ((e.mem.u8(base + SLEEPING_IN_BED) == 0) && component_setting_set(e, SETTING_2));
            if save {
                let object = e.mem.u32(OBJECT);
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0085_0a40,
                    crate::save::manager_ops::fn_00850a40(e, crate::word_as(object))
                );
            }
            if e.mem.u8(base + SLEEPING_IN_BED) != 0 {
                let value = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3e20,
                    crate::game_update::readers::setting_float(e, crate::word_as(SETTING_3))
                );
                let seconds = engine_core::x87::x87_quiet_bits(e.mem.u32(value));
                let faders = e.mem.u32(FADER_MANAGER);
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0070_0960,
                    crate::interface::faders::create(
                        e,
                        engine_core::Ptr::new(faders),
                        0,
                        f32::from_bits(seconds),
                        false
                    )
                );
            }
            e.mem.set_u8(base + RESTING_ACTIVE, 1);
            let tile = e.mem.u32(base + FIELD_38);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(tile),
                    crate::word_as(ARGUMENT),
                    crate::word_as(0u32)
                )
            );
            let tile = e.mem.u32(base + TILE_1);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(tile),
                    crate::word_as(ARGUMENT),
                    crate::word_as(0u32)
                )
            );
            let in_bed = u32::from(e.mem.u8(base + SLEEPING_IN_BED));
            let trait_id = e.mem.u32(CURRENT_VALUE_TRAIT);
            let tile = e.mem.u32(base + TILE_1);
            let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(trait_id)); registers tile, trait_id).f64();
            let hours = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, value)
            ))
            .u32()
            .wrapping_add(1);
            let player = e.mem.u32(PLAYER);
            engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_1a00, crate::scripts::lifecycle::tesscriptfunctions_initialize_field_654(e, crate::word_as(player), crate::word_as(hours), crate::word_as(in_bed)); words player, hours, in_bed);
            if e.mem.u8(base + SLEEPING_IN_BED) != 0 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004d_5c60,
                    crate::forms::operations::misc_stat_manager_increment(
                        e,
                        crate::word_as(ARGUMENT_2)
                    )
                );
            }
            let player = e.mem.u32(PLAYER);
            if !(engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005c_7870,
                crate::scripts::fields::tesscriptfunctions_read_u8_at_75c(
                    e,
                    crate::word_as(player)
                )
            ) != 0)
            {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0097_4fc0,
                    crate::ai::process_lists::processlists_stop_all_actors_in_dialog(
                        e,
                        crate::word_as(PROCESS_LISTS)
                    )
                );
            }
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0097_5160,
                crate::ai::process_lists::processlists_kill_all_projectiles(
                    e,
                    crate::word_as(PROCESS_LISTS)
                )
            );
        }
        CASE_2 => {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_7280,
                crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
                    e,
                    crate::word_as(ARGUMENT_3)
                )
            );
            let player = e.mem.u32(PLAYER);
            engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_1a00, crate::scripts::lifecycle::tesscriptfunctions_initialize_field_654(e, crate::word_as(player), 0u32, 0u8); words player, 0u32, 0u32);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007c_01b0,
                crate::interface::operations::sleep_wait_menu_close(e)
            );
        }
        _ => {}
    };
}

// Typed from 007cf6a0
pub fn start_menu_do_still_down(e: &mut Engine, this: Ptr, code: i32, tile: Ptr) {
    const LIMIT: i32 = 0x66;
    const FIELD_114: u32 = 0x114;
    const TYPE_DESCRIPTOR_OPTION: u32 = 0x011a_0960;
    const TYPE_DESCRIPTOR_USER_OPTION: u32 = 0x011a_0980;
    const SLOT: u32 = 4;
    const FIELD_14: u32 = 0x14;
    const TRAIT_USER_3: u32 = 0x1007;
    const TRAIT_WIDTH: u32 = 0xfb1;
    const FIELD_20: u32 = 0x20;
    const P_DIRTY_OPTION: u32 = 0x1a4;
    if code != LIMIT {
        return;
    }
    let options = this.byte_add(FIELD_114);
    let item = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_1910,
        crate::interface::map_menu::fn_007a1910(e, crate::word_as(options))
    );
    let user_option = e
        .call(
            0x00ec_43fb,
            &args![
                item,
                0u32,
                TYPE_DESCRIPTOR_OPTION,
                TYPE_DESCRIPTOR_USER_OPTION,
                0u32
            ],
        )
        .u32();
    if user_option == 0 {
        return;
    }
    let parent = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0045_cd60,
        engine_core::typed::leaf::word_at_28(e, tile)
    );
    let highlighted = e.vcall(options.addr(), SLOT, &args![]).u32();
    if parent != highlighted {
        return;
    }
    let old = e.mem.u32(user_option + FIELD_14);
    let parent = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0045_cd60,
        engine_core::typed::leaf::word_at_28(e, tile)
    );
    let scale = f64::from(component_tile_value(
        e,
        Ptr::<()>::new(parent),
        TRAIT_USER_3,
    ));
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let width = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0074_7d00,
        crate::interface::caravan_menu::fn_00747d00(e, crate::word_as(manager))
    );
    let position = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_13d0,
        crate::dispatch::tile::absolute_x(e, crate::word_as(tile))
    );
    let scaled = ((x87_step(f64::from(width)) - f64::from(position)) * scale).value();
    let tile_width = component_tile_value(e, tile, TRAIT_WIDTH);
    let ratio = (x87_step(scaled) / f64::from(tile_width)).single();
    let rounded = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004e_4430, crate::cell_refs::operations::teswater_query(e, crate::word_as(ratio)); registers ratio).f64();
    let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, rounded)
    ))
    .i32();
    let count = e.mem.u32(user_option + FIELD_20);
    let value = if value < 0 {
        0u32
    } else if (u32::from_ne_bytes(value.to_ne_bytes())) > count.wrapping_sub(1) {
        count.wrapping_sub(1)
    } else {
        u32::from_ne_bytes(value.to_ne_bytes())
    };
    e.mem.set_u32(user_option + FIELD_14, value);
    if old != value {
        e.mem.set_u32(
            this.byte_add(P_DIRTY_OPTION).addr(),
            (Ptr::<()>::new(user_option)).addr(),
        );
    }
}

// Typed from 007e5590
pub fn surgery_menu_show_limb_condition(e: &mut Engine, this: Ptr) -> i32 {
    const SURGERY_MENU_ME: u32 = 0x011d_ada4;
    const HUNDRED: u32 = 0x0101_6410;
    const FIELD_C4: u32 = 0xc4;
    const CONDITION_75: u32 = 0x0102_f0f8;
    const CASE: u32 = 2;
    const CONDITION_50: u32 = 0x0101_b268;
    const CASE_2: u32 = 3;
    const CONDITION_25: u32 = 0x0101_81e8;
    const CASE_3: u32 = 4;
    const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
    const TABLE_TRAIT_NAME: u32 = 0x0106_ed18;
    const FIELD_70: u32 = 0x70;
    const FIELD_C0: u32 = 0xc0;
    const FIELD_4C: u32 = 0x4c;
    const ARGUMENT: u32 = 0xfc4;
    let base = this.addr();
    let percent = f64::from(engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::interface::FAMILY, 0x007e_58e0, crate::interface::character_menus::surgery_menu_get_limb_percent_from_sequences(e, crate::word_as(this)); inline)).f32());
    let healed = crate::native::to_float(
        (crate::native::Main24::narrow(1.0f64) - crate::native::Main24::narrow(percent)).wide(),
    )
    .to_bits();
    let me = e.mem.u32(SURGERY_MENU_ME);
    let hundred = engine_core::x87::x87_quiet_bits(e.mem.u32(HUNDRED));
    let (zero, one) = (
        crate::native::to_float(0.0f64).to_bits(),
        crate::native::to_float(1.0f64).to_bits(),
    );
    let condition = match e.mem.u32(me + FIELD_C4) {
        0 => hundred,
        1 => {
            let low = engine_core::x87::x87_quiet_bits(e.mem.u32(CONDITION_75));
            component_interpolate(hundred, zero, one, healed, e, low)
        }
        CASE => {
            let low = engine_core::x87::x87_quiet_bits(e.mem.u32(CONDITION_50));
            component_interpolate(hundred, zero, one, healed, e, low)
        }
        CASE_2 => {
            let low = engine_core::x87::x87_quiet_bits(e.mem.u32(CONDITION_25));
            component_interpolate(hundred, zero, one, healed, e, low)
        }
        CASE_3 => component_interpolate(hundred, zero, one, healed, e, zero),
        _ => zero,
    };
    let whole = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(
            e,
            f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(condition)))
        )
    ))
    .i32();
    let shown = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(whole))
            / crate::native::Main24::narrow(e.mem.f64(HUNDRED_DOUBLE)))
        .wide(),
    )
    .to_bits();
    let which = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(TABLE_TRAIT_NAME))
        )
        .to_ne_bytes(),
    );
    let tile = e.mem.u32(base + FIELD_70);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(which), crate::word_as(engine_core::x87::x87_quiet_bits(shown)), 1u8); words tile, which, engine_core::x87::x87_quiet_bits(shown), 1u32);
    let limb = e.mem.u32(base + FIELD_C0);
    let name = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0066_e950,
        crate::forms::actorvalue::actor_value_get_actor_value_name(e, crate::word_as(limb))
    );
    let tile = e.mem.u32(base + FIELD_4C);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(ARGUMENT), crate::word_as(name), 1u8); words tile, ARGUMENT, name, 1u32);
    whole
}

// Typed from 007e5ee0
pub fn surgery_menu_switch_skin_geometry(e: &mut Engine, this: Ptr, old: i32, new: i32) {
    const SKIN_ROOT_HOLDER: u32 = 0x011d_ade8;
    const SLOT: u32 = 0xe8;
    const SLOT_2: u32 = 0xdc;
    const FRAME_BYTES: u32 = 4;
    const SCAR_MESH_NAME: u32 = 0x0107_7780;
    const SLOT_3: u32 = 0x9c;
    const SURGERY_MENU_ME: u32 = 0x011d_ada4;
    const FIELD_E8: u32 = 0xe8;
    let root = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, SKIN_ROOT_HOLDER)
    );
    let old_skin = component_skin_of(this, e, old);
    e.vcall(root, SLOT, &args![old_skin]);
    let root = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, SKIN_ROOT_HOLDER)
    );
    let new_skin = component_skin_of(this, e, new);
    e.vcall(root, SLOT_2, &args![new_skin, 1u32]);
    let root = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, SKIN_ROOT_HOLDER)
    );
    e.with_stack(FRAME_BYTES, |e, name| {
        let fixed = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(name),
                crate::word_as(SCAR_MESH_NAME)
            )
        )
        .addr();
        let scar = e.vcall(root, SLOT_3, &args![fixed]).u32();
        let me = e.mem.u32(SURGERY_MENU_ME);
        e.mem.set_u32(me + FIELD_E8, scar);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name))
        );
    });
}

// Typed from 007e86c0
pub fn trait_select_menu_set_box_as_checked(e: &mut Engine, this: Ptr, index: i32, force: u8) {
    const CHECKED: u32 = 0x7c;
    const FIELD_80: u32 = 0x80;
    const ARGUMENT: u32 = 0xfa3;
    const FRAME_BYTES: u32 = 0xc;
    const ERASE_SOUND: u32 = 0x0107_7b40;
    const ARGUMENT_2: u32 = 0xfa2;
    const EIGHT_DOUBLE: u32 = 0x0102_40b0;
    const CHECKMARK_SOUND: u32 = 0x0107_7b28;
    let base = this.addr();
    if (force == 0) && (e.mem.i32(base + CHECKED) == index) {
        return;
    }
    let now = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    );
    e.mem.set_u32(base + FIELD_80, now);
    if component_checkmark(base, e) != 0 {
        if index == (-1) {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(component_checkmark(base, e)),
                    crate::word_as(ARGUMENT),
                    crate::word_as(0u32)
                )
            );
            e.with_stack(FRAME_BYTES, |e, handle| {
                component_play_sound(e, handle.addr(), ERASE_SOUND)
            });
        } else {
            if component_tile_at(e, this, u32::from_ne_bytes(index.to_ne_bytes())) != 0 {
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0070_0320,
                    crate::dispatch::tile::set_int(
                        e,
                        crate::word_as(component_checkmark(base, e)),
                        crate::word_as(ARGUMENT),
                        crate::word_as(1u32)
                    )
                );
                let tile = component_tile_at(e, this, u32::from_ne_bytes(index.to_ne_bytes()));
                let position = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(ARGUMENT_2)); registers tile, ARGUMENT_2).f64();
                let place = crate::native::to_float(
                    (crate::native::Main24::narrow(position)
                        - crate::native::Main24::narrow(e.mem.f64(EIGHT_DOUBLE)))
                    .wide(),
                )
                .to_bits();
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(component_checkmark(base, e)), crate::word_as(ARGUMENT_2), crate::word_as(engine_core::x87::x87_quiet_bits(place)), 1u8); words component_checkmark(base, e), ARGUMENT_2, engine_core::x87::x87_quiet_bits(place), 1u32);
                e.with_stack(FRAME_BYTES, |e, handle| {
                    component_play_sound(e, handle.addr(), CHECKMARK_SOUND)
                });
            }
        }
    }
    e.mem.set_i32(base + CHECKED, index);
}

// Typed from 007e9060
pub fn tutorial_menu_set_title_and_text(e: &mut Engine, this: Ptr, message: u32) {
    const ARGUMENT: u32 = 0x38;
    const FIELD_18: u32 = 0x18;
    const TRAIT_STRING: i32 = 0xfc4;
    const ARGUMENT_2: u32 = 0x28;
    const FIELD_24: u32 = 0x24;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x4353_4544;
    const VALUE: u8 = 0x3c;
    const TRAIT_IS_HTML: i32 = 0xfbe;
    const ARGUMENT_3: u32 = 0x40;
    const CURRENT_VALUE_NAME: u32 = 0x0107_02d8;
    if message == 0 {
        return;
    }
    let title_tile = e.mem.u32(this.addr() + ARGUMENT);
    if title_tile != 0 {
        let title = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(
                e,
                crate::word_as(message + FIELD_18)
            )
        );
        component_set_string(e, title_tile, TRAIT_STRING, title);
    }
    let text_tile = e.mem.u32(this.addr() + ARGUMENT_2);
    if text_tile != 0 {
        let text = e
            .vcall(message + FIELD_24, SLOT, &args![0u32, RECORD])
            .u32();
        if text != 0 {
            let marked = e.mem.i8(text) == i8::from_ne_bytes(VALUE.to_ne_bytes());
            component_set_trait_from_int(e, text_tile, TRAIT_IS_HTML, i32::from(marked));
            component_set_string(e, text_tile, TRAIT_STRING, text);
        }
    }
    let value_tile = e.mem.u32(this.addr() + ARGUMENT_3);
    if value_tile != 0 {
        let user_trait = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(CURRENT_VALUE_NAME),
                crate::word_as(-1)
            )
        );
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(value_tile), crate::word_as(user_trait), 0.0f32, crate::word_as(false)); words value_tile, user_trait, 0.0f32, false);
    }
}

// Typed from 007ebd10
pub fn vatsmenu_get_offset(e: &mut Engine, this: u32) -> f32 {
    const FIELD_37C: u32 = 0x37c;
    {
        let address = this + FIELD_37C;
        engine_core::x87::x87_quiet(e.mem.f32(address))
    }
}

// Typed from 007ebd30
pub fn vatsmenu_get_offset_2(e: &mut Engine, this: u32) -> f32 {
    const FIELD_374: u32 = 0x374;
    {
        let address = this + FIELD_374;
        engine_core::x87::x87_quiet(e.mem.f32(address))
    }
}

// Typed from 007f2890
pub fn vatsmenu_get_offset_3(e: &mut Engine, this: u32, out: u32, divisor: f32) -> u32 {
    const FIELD_4: u32 = 4;
    let x = e.mem.f32(this);
    let y = e.mem.f32(this + FIELD_4);
    e.mem.set_f32(
        out,
        crate::native::to_float(f64::from(engine_core::x87::x87_quiet(x)) / f64::from(divisor)),
    );
    e.mem.set_f32(
        out + FIELD_4,
        crate::native::to_float(f64::from(engine_core::x87::x87_quiet(y)) / f64::from(divisor)),
    );
    out
}

// Typed from 007fb150
pub fn fo_rendered_menu_trigger_burst(
    e: &mut Engine,
    this: Ptr,
    duration: f32,
    intensity: f32,
    chance: f32,
) {
    const B_BURST_ACTIVE: u32 = 0x4d;
    const FIELD_54: u32 = 0x54;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_58: u32 = 0x58;
    const FIELD_50: u32 = 0x50;
    const SOUNDS_ACTIVE: u32 = 0x011d_b378;
    const FRAME_BYTES: u32 = 0x40;
    const ARGUMENT: u32 = 0x18;
    const ARGUMENT_2: u32 = 0x24;
    const PIPBOY_STATIC_SOUND: u32 = 0x0107_84c0;
    const ARGUMENT_3: u32 = 0x121;
    let base = this.addr();
    e.mem.set_u8(this.byte_add(B_BURST_ACTIVE).addr(), 1);
    e.mem.set_u32(
        base + FIELD_54,
        engine_core::x87::x87_quiet_bits(duration.to_bits()),
    );
    e.mem.set_u32(
        base + FIELD_5C,
        engine_core::x87::x87_quiet_bits(intensity.to_bits()),
    );
    e.mem.set_u32(
        base + FIELD_58,
        engine_core::x87::x87_quiet_bits(intensity.to_bits()),
    );
    let now = component_now_milliseconds(e);
    e.mem.set_u32(base + FIELD_50, now);
    if e.mem.u8(SOUNDS_ACTIVE) == 0 {
        return;
    }
    if !engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004d_ff00,
        crate::scene::unplaced_a_004::random_chance(e, engine_core::x87::x87_quiet(chance))
    ) {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, frame| {
        let sound = component_local(frame, ARGUMENT);
        let temporary = component_local(frame, ARGUMENT_2);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, crate::word_as(sound))
        );
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let handle = e
            .call(
                0x00ad_7550,
                &args![audio, temporary, PIPBOY_STATIC_SOUND, ARGUMENT_3],
            )
            .u32();
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(sound),
                crate::word_as(handle)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(sound), crate::word_as(0u32))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(sound))
        );
    });
}

// Typed from 007ffba0
pub fn forenderedterminal_test_interface_manager(
    e: &mut Engine,
    this: Ptr,
    flag: u8,
    first: u32,
    second: u32,
) -> bool {
    const FIELD_E4: u32 = 0xe4;
    const FRAME_BYTES: u32 = 0x58;
    const ARGUMENT: u32 = 0x58;
    const ARGUMENT_2: u32 = 0x64;
    const ARGUMENT_3: u32 = 0x4c;
    const ARGUMENT_4: u32 = 8;
    let base = this.addr();
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let has_button = (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base + FIELD_E4)
    )) != 0;
    if has_button && (flag != 0) {
        let hit = e.with_stack(FRAME_BYTES, |e, frame| {
            let origin = component_local_2(frame, ARGUMENT);
            let direction = component_local_2(frame, ARGUMENT_2);
            let pick = component_local_2(frame, ARGUMENT_3);
            engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, origin)
            );
            engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, direction)
            );
            let mut camera = engine_core::typed_call!(crate::ai::FAMILY, 0x008b_6200, crate::ai::actor_limbs::part_path(e, crate::word_as(this)));
            if camera == 0 {
                let object = engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_c670, crate::game_update::readers::world_root(e));
                camera = engine_core::typed_call!(crate::multibound::FAMILY, 0x0066_29f0, crate::multibound::getters::multibound_of(e, crate::word_as(object)));
            }
            engine_core::typed_call!(
                crate::collision::FAMILY,
                0x00e9_8f20,
                crate::collision::pick_results::pick_construct(
                    e,
                    crate::word_as(pick),
                    0u32,
                    ARGUMENT_4,
                )
            );
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_8b30, crate::cell_refs::tes_p2::fn_00458b30(e, crate::word_as(pick), 0u8); words pick, 0u32);
            let button = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, base + FIELD_E4)
            );
            engine_core::typed_call!(crate::interface::FAMILY, 0x0070_5fc0, crate::interface::interface_ranges::fn_00705fc0(e, crate::word_as(pick), crate::word_as(button)));
            engine_core::typed_call!(crate::ai::FAMILY, 0x006e_cd40, crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(e, crate::word_as(pick), 1u32));
            let x = engine_core::typed_call!(crate::interface::FAMILY, 0x0079_2760, crate::interface::control::lovetestermenu_run(e, crate::word_as(interface)));
            let x = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, x))).u32();
            let y = engine_core::typed_call!(crate::ai::FAMILY, 0x009a_9350, crate::ai::combat_utilities::sectors::float_at_38(e, crate::word_as(interface)); registers interface).f64();
            let y = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, y))).u32();
            { let arg0 = camera; let arg1 = y; let arg2 = x; let arg3 = origin; let arg4 = direction; let arg5 = 0u32; engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_1080, crate::nimain::camera::window_point_to_ray(e, crate::word_as(arg0), crate::word_as(arg1), crate::word_as(arg2), crate::word_as(arg3), crate::word_as(arg4), crate::word_as(arg5)); registers arg0, arg1, arg2, arg3, arg4, arg5) };
            let mut hit = false;
            if engine_core::typed_call!(
                crate::collision::FAMILY,
                0x00e9_8e20,
                crate::collision::pick_results::pick_objects(
                    e,
                    crate::word_as(pick),
                    crate::word_as(origin),
                    crate::word_as(direction),
                    false,
                );
                words pick, origin, direction, 0u32
            ) {
                let results = engine_core::typed_call!(crate::scripts::FAMILY, 0x0050_0940, crate::scripts::run::plus_18(e, crate::word_as(pick)));
                let record = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0096_8670, crate::dispatch::refs::array_item(e, crate::word_as(results), 0u32));
                if record != 0 {
                    let object = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_8b50, crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(record)));
                    let button = engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x0055_9450,
                        engine_core::typed::leaf::word_at_0(e, base + FIELD_E4)
                    );
                    if object == button {
                        engine_core::typed_call!(crate::interface::FAMILY, 0x007f_fd50, crate::interface::operations::forenderedterminal_invoke_menu_object(e, crate::word_as(this)));
                        hit = true;
                    }
                }
            }
            engine_core::typed_call!(
                crate::collision::FAMILY,
                0x00e9_8fa0,
                crate::collision::pick_results::pick_destruct(e, crate::word_as(pick))
            );
            hit
        });
        if hit {
            return false;
        }
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_b790,
        crate::interface::menu_navigation::forenderedmenu_test_set_app_culled(
            e,
            crate::word_as(this),
            crate::word_as(u32::from(flag)),
            crate::word_as(first),
            crate::word_as(second)
        )
    )
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0075_e240, container_menu_get_stolen_value(Ptr, u32, i32, u8) -> i32),
        entry!(0x0076_0b80, creditsmenu_initialize_limit(Ptr)),
        entry!(
            0x0079_5630,
            lovetestermenu_invoke_get_total_points_used(u32)
        ),
        entry!(0x007b_4140, racesexmenu_invoke_highlight_value(Ptr)),
        entry!(0x007c_0220, sleep_wait_menu_do_click(Ptr, i32, u32)),
        entry!(0x007c_f6a0, start_menu_do_still_down(Ptr, i32, Ptr)),
        entry!(0x007e_5590, surgery_menu_show_limb_condition(Ptr) -> i32),
        entry!(0x007e_5e30, limb_skin_index(Ptr, i32) -> u32),
        entry!(
            0x007e_5ee0,
            surgery_menu_switch_skin_geometry(Ptr, i32, i32)
        ),
        entry!(
            0x007e_86c0,
            trait_select_menu_set_box_as_checked(Ptr, i32, u8)
        ),
        entry!(0x007e_9060, tutorial_menu_set_title_and_text(Ptr, u32)),
        entry!(0x007e_bd10, vatsmenu_get_offset(u32) -> f32),
        entry!(0x007e_bd30, vatsmenu_get_offset_2(u32) -> f32),
        entry!(0x007f_2890, vatsmenu_get_offset_3(u32, u32, f32) -> u32),
        entry!(
            0x007f_b150,
            fo_rendered_menu_trigger_burst(Ptr, f32, f32, f32)
        ),
        entry!(0x007f_fba0, forenderedterminal_test_interface_manager(Ptr, u8, u32, u32) -> bool),
    ]
}
