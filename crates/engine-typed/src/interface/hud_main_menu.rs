use crate::crt::{low_byte, low_half};
use crate::native::to_float;
use engine_core::prelude::*;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `HUDMainMenu` (Xbox PDB), 0x278 bytes. The offsets used here are
    /// confirmed by the PC instructions in this unit.
    pub struct HUDMainMenu: 0x278 {
        0x028 pTiles: u32,
        0x184 pActive: Ptr,
        0x188 fSeenLevel: f32,
        0x194 uiMessageStartTime: u32,
        0x1a8 pCurrSubtitle: Ptr,
        0x1b8 pLastObject: Ptr,
        0x1bc iHUDVisibilityMenuModeFlags: i32,
        0x1c0 iHUDVisibilityUserSettings: i32,
        0x1c4 eMenuMode: i32,
        0x1fc bScopeVisible: bool,
        0x204 bXPMeterFinishedMoving: bool,
        0x205 bForceObjectiveReminders: bool,
        0x208 uiKillRegionDisplay: u32,
        0x20c pQuestList: Ptr,
        0x210 iCompassImageWidth: i32,
        0x214 iCompassDisplayWidth: i32,
        0x218 iCompassHalfAngle: i32,
        0x21c pCurrentEnemy: Ptr,
        0x220 bWasSneaking: bool,
        0x244 iEnemyHealthTimer: u32,
        0x248 uiQuestReminderTimer: u32,
        0x24c uiDDTdisplayTimer: i32,
        0x250 uiEnemyDDTdisplayTimer: i32,
        0x254 bKillQuestUpdates: bool,
        0x260 bQuestNameShowing: bool,
        0x261 bObjectiveNameShowing: bool,
        0x274 fShake: f32,
    }
}

fn tile(this: Ptr<HUDMainMenu>, id: u32) -> u32 {
    this.addr() + 0x28 + id * 4
}

pub(crate) fn current_hud(e: &Engine) -> u32 {
    e.mem.u32(0x011d_96c0)
}

pub(crate) fn current_player(e: &Engine) -> u32 {
    e.mem.u32(0x011d_ea3c)
}

pub(crate) fn hud_field(e: &Engine, offset: u32) -> u32 {
    e.mem.u32(current_hud(e) + offset)
}

pub(crate) fn hud_tile(e: &Engine, id: u32) -> u32 {
    e.mem.u32(e.mem.u32(0x011d_96c0) + 0x28 + id * 4)
}

pub(crate) fn hud_trait(e: &mut Engine, hud_tile: u32, trait_id: u32, value: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(hud_tile),
            crate::word_as(trait_id),
            crate::word_as(value)
        )
    );
}

fn hud_float(e: &mut Engine, hud_tile: u32, trait_id: u32) -> f32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(hud_tile), crate::word_as(trait_id))
    )
    .into_ret()
    .f32()
}

pub(crate) fn hud_set_float(e: &mut Engine, hud_tile: u32, trait_id: u32, value: f32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(hud_tile),
            crate::word_as(trait_id),
            crate::word_as(value),
            crate::word_as(1_u32)
        )
    );
}

pub(crate) fn hud_set_text(e: &mut Engine, hud_tile: u32, text: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(hud_tile),
            crate::word_as(0xfc4_u32),
            crate::word_as(text),
            crate::word_as(1_u32)
        )
    );
}

fn set_info_target_string(e: &mut Engine) {
    let target_tile = hud_field(e, 0xf4);
    let text = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11f0,
        crate::dispatch::tile::get_string(
            e,
            crate::word_as(target_tile),
            crate::word_as(0x1004_u32)
        )
    )
    .addr();
    let target_tile = hud_field(e, 0xf4);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(target_tile),
            crate::word_as(0xfcc_u32),
            crate::word_as(text),
            crate::word_as(1_u32)
        )
    );
}

fn set_info_target_prompt(e: &mut Engine, mode: u32, string_trait: u32) {
    let target_tile = hud_field(e, 0xf4);
    hud_trait(e, target_tile, 0xff4, mode);
    let target_tile = hud_field(e, 0xf4);
    let text = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11f0,
        crate::dispatch::tile::get_string(
            e,
            crate::word_as(target_tile),
            crate::word_as(string_trait)
        )
    )
    .addr();
    let target_tile = hud_field(e, 0xf4);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(target_tile),
            crate::word_as(0xfcc_u32),
            crate::word_as(text),
            crate::word_as(1_u32)
        )
    );
}

fn set_info_unsupported_form(e: &mut Engine) -> bool {
    set_info_target_prompt(e, 1, 0x1004);
    for offset in [
        0xa8_u32, 0x9c, 0x7c, 0x80, 0x84, 0xac, 0xb0, 0xb4, 0xb8, 0xbc, 0xc0, 0xc4,
    ] {
        let target_tile = hud_field(e, offset);
        hud_trait(e, target_tile, 0xfa3, 0);
    }
    true
}

fn set_info_player_action(e: &mut Engine, action: u32) {
    let duration: f32 = quiet_f32(e.global(0x0101_7b78));
    let player = current_player(e);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_3eb0,
        crate::ai::playercharacter_p3::fn_00963eb0(
            e,
            crate::word_as(player),
            crate::word_as(action),
            crate::word_as(duration),
            crate::word_as(0_u32)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0097_81a0,
        crate::ai::process_lists::fn_009781a0(e, crate::word_as(0x011e_0e80_u32))
    );
}

fn set_info_locked_owner_action(e: &mut Engine, reference: Ptr, lock: u32) {
    if lock != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x0050_21a0,
            crate::forms::unplaced_a_004::flag_bit_0_at_8(e, crate::word_as(lock))
        )
        .into_ret()
        .bool()
    {
        let owner = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7790,
            crate::cell_refs::refr_ownership::owner(e, crate::word_as(reference))
        )
        .into_ret()
        .u32();
        if owner != 0
            && (e.mem.u32(lock + 4) == 0 || {
                let key = e.mem.u32(lock + 4);
                let player = current_player(e);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0057_5610,
                    crate::ai::actor_core::item_count_in_container(
                        e,
                        crate::word_as(player),
                        crate::word_as(key)
                    )
                )
                .into_ret()
                .i32()
                    < 1
            })
        {
            set_info_player_action(e, 0xb);
        }
    }
}

fn set_info_lock_text_alpha(e: &mut Engine, setting: u32) {
    // 007769bc / 00776a2c: `00403df0` takes no stack word (plain RET); the pushed 1 is
    // the last word of `00a01350` (RET 0xc), which `hud_set_text` passes.
    let text = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    let lock_tile = hud_field(e, 0xac);
    hud_set_text(e, lock_tile, text);
    set_info_lock_alpha(e);
}

fn set_info_lock_alpha(e: &mut Engine) {
    set_info_tile_alpha(e, 0xac);
}

fn set_info_tile_alpha(e: &mut Engine, offset: u32) {
    // 007769de / 00776a4e / 00776be5 / 00776d04: `00403e20` takes no stack word (plain
    // RET); the pushed 1 is the last word of `00a012d0` (RET 0xc), which `hud_set_float`
    // passes.
    let opacity_setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(0x011d_9774_u32))
    )
    .into_ret()
    .u32();
    let opacity = quiet_f32(e.mem.f32(opacity_setting));
    let alpha = (x87_step(f64::from(opacity)) * e.global::<f64>(0x0101_e568)).single();
    let target_tile = hud_field(e, offset);
    hud_set_float(e, target_tile, 0xfa9, alpha);
}

/// The action label of a creature target (`0x7775C3`..`0x777602`): its base data (`004181e0` +0x30)
/// asked whether it allows dialogue (slot +0x18); yes, the setting at `011d3708` (Pickpocket), no,
/// `011d4f48` (Steal).
fn creature_action_setting(e: &mut Engine, reference: u32) -> u32 {
    let process = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(reference))
    )
    .into_ret()
    .u32();
    let dialogue = e.vcall(process + 0x30, 0x18, &args![]).bool();
    if dialogue {
        0x011d_3708
    } else {
        0x011d_4f48
    }
}

fn set_info_action_setting(e: &mut Engine, setting: u32) {
    let text = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    let tile = hud_field(e, 0x9c);
    hud_set_text(e, tile, text);
}

/// PC 00776fb8–0077704d: destination shown next to a teleporting door.
fn set_info_teleport_name(e: &mut Engine, teleport: u32) {
    e.with_stack(8, |e, destination| {
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(destination))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_a2e0,
            crate::cell_refs::methods::door_teleport_data_get_teleport_cell_map_name(
                e,
                crate::word_as(teleport),
                crate::word_as(destination)
            )
        );
        let destination_name =
            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, destination));
        let separator = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(0x011d_3738_u32))
        )
        .into_ret()
        .u32();
        e.with_stack(0x104, |e, buffer| {
            e.call(
                0x0040_6d00,
                &args![
                    buffer,
                    0x104_u32,
                    0x0107_34e0_u32,
                    0x011d_9c48_u32,
                    separator,
                    destination_name
                ],
            );
            let name_tile = hud_field(e, 0xa8);
            hud_set_text(e, name_tile, buffer.addr());
        });
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(destination))
        );
    });
}

/// The action text and button glyph portion of `SetInfoForRef`, PC
/// 007773fe–00777c90. The string's lifetime ends before item details begin.
#[allow(clippy::too_many_arguments)] // Keep PC 007773fe live locals explicit at this branch boundary.
fn set_info_inventory_action(
    e: &mut Engine,
    reference: Ptr,
    inventory: u32,
    target_type: u32,
    form_type: u32,
    actor: bool,
    lock: u32,
    can_ignore_lock: bool,
    display_mask: &mut u32,
) {
    e.with_stack(8, |e, action| {
        typed_call!(
            crate::magic::FAMILY,
            0x0040_c0e0,
            crate::magic::lifecycle::construct(
                e,
                crate::word_as(action),
                crate::word_as(0x0101_1584_u32)
            )
        );
        if inventory != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0050_1c10,
                crate::forms::lifecycle::query(
                    e,
                    crate::word_as(action),
                    crate::word_as(inventory + 0x18)
                )
            );
        }
        if typed_call!(
            crate::magic::FAMILY,
            0x0040_48e0,
            crate::magic::methods::effectitem_query_offset(e, crate::word_as(action))
        )
        .into_ret()
        .u32()
            == 0
        {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            let cast = typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(base),
                    crate::word_as(0_u32),
                    crate::word_as(0x0118_3108_u32),
                    crate::word_as(0x0118_6584_u32),
                    crate::word_as(0_u32)
                )
            )
            .into_ret()
            .u32();
            if cast != 0 {
                e.with_stack(8, |e, name| {
                    let converted = typed_call!(
                        crate::forms::FAMILY,
                        0x0051_10e0,
                        crate::forms::lifecycle::query_string_copy(
                            e,
                            crate::word_as(cast),
                            crate::word_as(name)
                        )
                    )
                    .addr();
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0050_1c10,
                        crate::forms::lifecycle::query(
                            e,
                            crate::word_as(action),
                            crate::word_as(converted)
                        )
                    );
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0040_37d0,
                        crate::magic::lifecycle::destruct(e, crate::word_as(name))
                    );
                });
            }
        }
        if typed_call!(
            crate::magic::FAMILY,
            0x0040_48e0,
            crate::magic::methods::effectitem_query_offset(e, crate::word_as(action))
        )
        .into_ret()
        .u32()
            != 0
        {
            let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, action));
            let tile = hud_field(e, 0x9c);
            hud_set_text(e, tile, text);
            let name_tile = hud_field(e, 0xa8);
            hud_set_text(e, name_tile, 0x0101_1584);
            *display_mask |= 2;
        } else if target_type == 1
            && typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_9690,
                crate::cell_refs::scene_effects::owned_object_check(e, crate::word_as(reference))
            )
            .into_ret()
            .bool()
        {
            let setting = if actor
                && typed_call!(
                    crate::ai::FAMILY,
                    0x0056_6950,
                    crate::ai::movement::is_player_teammate(e, crate::word_as(reference))
                )
                .into_ret()
                .bool()
            {
                // 0077754f: MOV ECX,[0x011d517c] loads the Setting stored in table slot
                // 011d5160[7]; the other two settings are immediates (B9 imm32).
                e.mem.u32(0x011d_517c)
            } else if form_type == 0x2a {
                0x011d_3708
            } else if form_type == 0x2b {
                creature_action_setting(e, reference.addr())
            } else {
                0x011d_4f48
            };
            set_info_action_setting(e, setting);
            *display_mask |= 2;
        } else {
            // JIP LN NVSE's G06 at `0x0077765A` (group GH2's row and handler; JIP's own,
            // "Recognize custom ashpile activators"): JIP's 14 bytes there replace the two
            // compares of the base form with the ash and goo pile activators by a test of the
            // base's ash pile bit and jump to the `JZ` at `0x777675`. The seam with the reference
            // answers it: a low byte of 1 (an ash pile) takes the compares' "equal" path, 0 goes
            // on to the target type test at `0x777677`. One load while JIP is not installed.
            let jip_ash_pile = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0
            {
                e.site(0x0077_765a, &[reference.addr()])
            } else {
                None
            };
            let ash_pile = match jip_ash_pile {
                Some(answer) => answer & 0xff != 0,
                None => {
                    let first_base =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                    first_base == e.mem.u32(0x011c_a27c) || {
                        let second_base =
                            typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                        second_base == e.mem.u32(0x011c_a280)
                    }
                }
            };
            let special =
                ash_pile || (target_type == 2 && (form_type == 0x2a || form_type == 0x2b));
            if special {
                set_info_action_setting(e, 0x011d_38dc);
                *display_mask |= 2;
            } else if target_type == 8
                && form_type == 0x1c
                && !typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_b460,
                    crate::cell_refs::reference_queries::tesobjectrefr_test_argument(
                        e,
                        crate::word_as(reference)
                    )
                )
                .into_ret()
                .bool()
            {
                let first_state = typed_call!(
                    crate::forms::FAMILY,
                    0x0047_b250,
                    crate::forms::file_records::bgs_open_close_form_get_open_state(
                        e,
                        crate::word_as(reference)
                    )
                )
                .into_ret()
                .u32();
                let open = first_state == 1
                    || typed_call!(
                        crate::forms::FAMILY,
                        0x0047_b250,
                        crate::forms::file_records::bgs_open_close_form_get_open_state(
                            e,
                            crate::word_as(reference)
                        )
                    )
                    .into_ret()
                    .u32()
                        == 2;
                let setting = if lock != 0
                    && typed_call!(
                        crate::forms::FAMILY,
                        0x0050_21a0,
                        crate::forms::unplaced_a_004::flag_bit_0_at_8(e, crate::word_as(lock))
                    )
                    .into_ret()
                    .bool()
                    && {
                        let player = current_player(e);
                        !typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0057_85e0,
                            crate::cell_refs::scene_effects::tes_object_refr_is_an_owner(
                                e,
                                crate::word_as(reference),
                                crate::word_as(player),
                                crate::word_as(1_u32)
                            )
                        )
                        .into_ret()
                        .bool()
                    }
                    && !can_ignore_lock
                {
                    0x011d_45a0
                } else if open {
                    0x011d_22b0
                } else {
                    e.mem
                        .u32(0x011d_5160_u32.wrapping_add(target_type.wrapping_mul(4)))
                };
                set_info_action_setting(e, setting);
                *display_mask |= 2;
            } else if target_type == 4 && form_type == 0x2b {
                *display_mask &= !3;
            } else if target_type == 6 {
                let setting = e.mem.u32(0x011d_5164);
                set_info_action_setting(e, setting);
                *display_mask |= 2;
            } else if target_type != 0
                && (target_type as i32) < 0x14
                && !typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_b460,
                    crate::cell_refs::reference_queries::tesobjectrefr_test_argument(
                        e,
                        crate::word_as(reference)
                    )
                )
                .into_ret()
                .bool()
            {
                let essential = target_type == 1
                    && actor
                    && {
                        let player = current_player(e);
                        typed_call!(
                            crate::game_update::FAMILY,
                            0x0049_97b0,
                            crate::game_update::readers::is_walking(e, crate::word_as(player))
                        )
                        .into_ret()
                        .bool()
                    }
                    && typed_call!(
                        crate::ai::FAMILY,
                        0x0087_f3d0,
                        crate::ai::actor_core_values::get_essential(e, crate::word_as(reference))
                    )
                    .into_ret()
                    .bool();
                if !essential {
                    let setting = e
                        .mem
                        .u32(0x011d_5160_u32.wrapping_add(target_type.wrapping_mul(4)));
                    set_info_action_setting(e, setting);
                    *display_mask |= 2;
                }
            } else if e.vcall(reference.addr(), 0x224, &args![]).bool() {
                let process = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_81e0,
                    crate::extra_data::access::save_form(e, crate::word_as(reference))
                )
                .into_ret()
                .u32();
                if typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_cd80,
                    crate::game_update::tes_settings::world_space_water_height(
                        e,
                        crate::word_as(process)
                    )
                )
                .into_ret()
                .f64()
                    != e.global::<f64>(0x0101_2060)
                {
                    let setting = if typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_4d00,
                        crate::cell_refs::methods::modelloader_get_offset_2(
                            e,
                            crate::word_as(reference),
                            crate::word_as(0x200_u32)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        e.mem.u32(0x011d_5164)
                    } else {
                        0x011d_3588
                    };
                    set_info_action_setting(e, setting);
                    *display_mask |= 2;
                    let target_tile = hud_field(e, 0xf4);
                    hud_trait(e, target_tile, 0xff4, 1);
                    let target_tile = hud_field(e, 0xf4);
                    let text = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_11f0,
                        crate::dispatch::tile::get_string(
                            e,
                            crate::word_as(target_tile),
                            crate::word_as(0x1005_u32)
                        )
                    )
                    .addr();
                    let target_tile = hud_field(e, 0xf4);
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_1350,
                        crate::dispatch::tile::set_string(
                            e,
                            crate::word_as(target_tile),
                            crate::word_as(0xfcc_u32),
                            crate::word_as(text),
                            crate::word_as(1_u32)
                        )
                    );
                }
            }
        }

        let opacity_setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(0x011d_9774_u32))
        )
        .into_ret()
        .u32();
        let opacity = quiet_f32(e.mem.f32(opacity_setting));
        let alpha = (x87_step(f64::from(opacity)) * e.global::<f64>(0x0101_e568)).single();
        let alpha_trait = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(0x0107_27cc_u32))
        )
        .into_ret()
        .u32();
        let action_tile = hud_field(e, 0x9c);
        hud_set_float(e, action_tile, alpha_trait, alpha);

        let controls = typed_call!(
            crate::game_update::FAMILY,
            0x004b_71d0,
            crate::game_update::readers::platform_swap(e)
        )
        .into_ret()
        .bool();
        let input = e.mem.u32(0x011d_ea0c);
        // 00777a05 / 00777ad0: `00877720` takes no stack word (plain RET); the pushed
        // 5 and 3 (or 0) are the two words of `00703be0` (RET 8).
        let binding = typed_call!(
            crate::game_update::FAMILY,
            0x0087_7720,
            crate::game_update::readers::controls(e, crate::word_as(input))
        )
        .into_ret()
        .u32();
        let key = typed_call!(
            crate::interface::FAMILY,
            0x0070_3be0,
            crate::interface::interface_cpp::fn_00703be0(
                e,
                binding,
                5_u32,
                if controls { 3_u32 } else { 0_u32 }
            )
        );
        if controls {
            let glyph = match key {
                8 => Some(0x11),
                9 => Some(0x12),
                10 => Some(9),
                11 => Some(10),
                12 => Some(11),
                13 => Some(12),
                14 => Some(0x10),
                15 => Some(15),
                16 => Some(13),
                17 => Some(14),
                _ => None,
            };
            if let Some(glyph) = glyph {
                let trait_id = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1860,
                    crate::dispatch::text_traits::lookup(e, crate::word_as(0x0107_34d0_u32))
                )
                .into_ret()
                .u32();
                let action_tile = hud_field(e, 0x9c);
                hud_trait(e, action_tile, trait_id, glyph);
            }
        } else if key < 0xee && e.mem.u32(0x011d_52f0 + u32::from(key) * 4) != 0 {
            let setting = e.mem.u32(0x011d_52f0 + u32::from(key) * 4);
            let text = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(setting))
            )
            .into_ret()
            .u32();
            e.with_stack(0x20, |e, buffer| {
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(0x20_u32),
                        crate::word_as(text)
                    )
                );
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d50,
                    crate::crt::game_wrappers::strcat_s(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(0x20_u32),
                        crate::word_as(0x0103_d078_u32)
                    )
                );
                let trait_id = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1860,
                    crate::dispatch::text_traits::lookup(e, crate::word_as(0x0107_1358_u32))
                )
                .into_ret()
                .u32();
                let action_tile = hud_field(e, 0x9c);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1350,
                    crate::dispatch::tile::set_string(
                        e,
                        crate::word_as(action_tile),
                        crate::word_as(trait_id),
                        crate::word_as(buffer),
                        crate::word_as(1_u32)
                    )
                );
            });
        } else {
            let trait_id = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(0x0107_1358_u32))
            )
            .into_ret()
            .u32();
            let action_tile = hud_field(e, 0x9c);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1350,
                crate::dispatch::tile::set_string(
                    e,
                    crate::word_as(action_tile),
                    crate::word_as(trait_id),
                    crate::word_as(0x0101_1584_u32),
                    crate::word_as(1_u32)
                )
            );
        }
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(action))
        );
    });
}

/// PC 00777c95–0077886d: construct a temporary ItemChange, fill the item
/// summary, then position and reveal the HUD tiles. Compiler SEH is omitted.
fn set_info_item_details(
    e: &mut Engine,
    reference: Ptr,
    actor: bool,
    marked_actor: bool,
    mut display_mask: u32,
) -> bool {
    let is_dropped_item = e.vcall(reference.addr(), 0x224, &args![]).bool();
    let dropped = if is_dropped_item { reference.addr() } else { 0 };
    let has_nested = dropped != 0
        && typed_call!(
            crate::dispatch::FAMILY,
            0x009d_9f00,
            crate::dispatch::lifecycle::get_field_144(e, crate::word_as(dropped))
        )
        .into_ret()
        .u32()
            != 0;
    let dropped_form = if dropped != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_6c90,
            crate::scene::frame::word_at_f8(e, crate::word_as(dropped))
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    let item_form_override = if dropped_form != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x004c_0bf0,
            crate::forms::operations::inventorychanges_test_in_order(
                e,
                crate::word_as(dropped_form)
            )
        )
        .into_ret()
        .bool()
    {
        dropped_form
    } else {
        0
    };

    e.with_stack(0xc, |e, item| {
        if has_nested {
            let nested = rock_it_projectile_item(e, dropped, &mut display_mask);
            typed_call!(
                crate::forms::FAMILY,
                0x004b_c650,
                crate::forms::inventory_stacks::copy_item_change(
                    e,
                    crate::word_as(item),
                    crate::word_as(nested)
                )
            );
        } else {
            let form = if item_form_override != 0 {
                item_form_override
            } else {
                typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
            };
            e.with_stack(0xc, |e, temporary| {
                let constructed = typed_call!(
                    crate::forms::FAMILY,
                    0x004b_c550,
                    crate::forms::component_queries::item_change_item_change(
                        e,
                        crate::word_as(temporary),
                        crate::word_as(form),
                        crate::word_as(0_u32)
                    )
                )
                .addr();
                typed_call!(
                    crate::forms::FAMILY,
                    0x004b_c650,
                    crate::forms::inventory_stacks::copy_item_change(
                        e,
                        crate::word_as(item),
                        crate::word_as(constructed)
                    )
                );
                typed_call!(
                    crate::forms::FAMILY,
                    0x004b_c5f0,
                    crate::forms::inventory_stacks::release_extra_list(
                        e,
                        crate::word_as(temporary)
                    )
                );
            });
        }
        if e.mem.u32(item.addr()) == 0 {
            let storage = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(8_u32))
            )
            .into_ret()
            .u32();
            let list = if storage != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0096_a2d0,
                    crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(storage))
                )
                .addr()
            } else {
                0
            };
            e.mem.set_u32(item.addr(), list);
        }
        let extra = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        )
        .into_ret()
        .u32();
        e.with_stack(4, |e, extra_slot| {
            e.mem.set_u32(extra_slot.addr(), extra);
            let list = e.mem.u32(item.addr());
            typed_call!(
                crate::forms::FAMILY,
                0x005a_e3d0,
                crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    crate::word_as(list),
                    crate::word_as(extra_slot)
                )
            );
        });

        let first_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        let first_type = typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(first_form))
        )
        .into_ret()
        .u32();
        let water = if first_type == 0x15 || first_type == 0x23 {
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            e.vcall(form, 0x140, &args![]).u32()
        } else {
            0
        };
        let mut mask = display_mask;
        if water != 0 {
            let radiation = typed_call!(
                crate::interface::FAMILY,
                0x0077_8950,
                crate::interface::fields::hudmainmenu_read_u32_at_188(e, crate::word_as(water))
            )
            .into_ret()
            .u32();
            let health = typed_call!(
                crate::interface::FAMILY,
                0x0077_8970,
                crate::interface::fields::hudmainmenu_read_u32_at_18c(e, crate::word_as(water))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::interface::FAMILY,
                0x0077_8a90,
                crate::interface::framed::hud_main_menu_display_water_health(
                    e,
                    crate::word_as(health),
                    crate::word_as(0x23_u32),
                    crate::word_as(0x24_u32)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0077_8990,
                crate::interface::hud_main_menu::hud_main_menu_display_water_radiation(
                    e,
                    crate::word_as(radiation),
                    crate::word_as(0x25_u32),
                    crate::word_as(0x26_u32)
                )
            );
            mask |= 0xfc;
        } else {
            let value = quiet_f32(to_float(
                typed_call!(
                    crate::forms::FAMILY,
                    0x004b_d400,
                    crate::forms::inventory_updates::item_change_get_item_value(
                        e,
                        crate::word_as(item)
                    )
                )
                .into_ret()
                .f64(),
            ));
            let zero: f64 = e.global(0x0101_2060);
            if f64::from(value).partial_cmp(&zero) != Some(core::cmp::Ordering::Greater) {
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(0x011d_9c40_u32),
                        crate::word_as(8_u32),
                        crate::word_as(0x0104_7008_u32)
                    )
                );
            } else {
                let one: f64 = e.global(0x0101_2070);
                let format = if f64::from(value) < one {
                    0x0102_0768
                } else {
                    0x0106_ecc8
                };
                e.call(
                    0x0040_6d00,
                    &args![0x011d_9c40_u32, 8_u32, format, f64::from(value)],
                );
            }

            let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
            let form_type = typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
            )
            .into_ret()
            .u32();
            let mut weight = if form_type == 0x28 {
                let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                let mod_active = e.call(0x004b_da70, &args![item, 4_u32]).bool();
                quiet_f32(to_float(
                    typed_call!(
                        crate::forms::FAMILY,
                        0x004b_e380,
                        crate::forms::inventory_updates::tes_object_weap_get_form_weight(
                            e,
                            crate::word_as(form),
                            crate::word_as(mod_active)
                        )
                    )
                    .into_ret()
                    .f64(),
                ))
            } else {
                let player = current_player(e);
                let uses_weight = typed_call!(
                    crate::game_update::FAMILY,
                    0x004d_1360,
                    crate::game_update::readers::is_hardcore(e, crate::word_as(player))
                )
                .into_ret()
                .bool();
                let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                quiet_f32(to_float(
                    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_ebc0,
                        crate::forms::record_values::form_weight(
                            e,
                            crate::word_as(form),
                            crate::word_as(uses_weight)
                        )
                    ))
                    .f64(),
                ))
            };
            if form_type == 0x28 && f64::from(weight) >= e.global::<f64>(0x0102_0758) {
                e.with_stack(4, |e, factor| {
                    e.mem.set_f32(factor.addr(), 1.0);
                    let player = current_player(e);
                    e.call(0x005e_58f0, &args![0x49_u32, player, factor]);
                    weight = quiet_f32(weight * e.mem.f32(factor.addr()));
                });
            }
            let zero: f64 = e.global(0x0101_2060);
            if f64::from(weight).partial_cmp(&zero) != Some(core::cmp::Ordering::Greater) {
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(0x011d_9c38_u32),
                        crate::word_as(8_u32),
                        crate::word_as(0x0104_7008_u32)
                    )
                );
            } else {
                e.call(
                    0x0040_6d00,
                    &args![0x011d_9c38_u32, 8_u32, 0x0102_0768_u32, f64::from(weight)],
                );
            }
            let weight_tile = hud_field(e, 0xb4);
            hud_set_text(e, weight_tile, 0x011d_9c38);
            let weight_label = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(0x011d_2aa8_u32))
            )
            .into_ret()
            .u32();
            let weight_label_tile = hud_field(e, 0xb8);
            hud_set_text(e, weight_label_tile, weight_label);
            let value_tile = hud_field(e, 0xbc);
            hud_set_text(e, value_tile, 0x011d_9c40);
            let value_label = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(0x011d_26a0_u32))
            )
            .into_ret()
            .u32();
            let value_label_tile = hud_field(e, 0xc0);
            hud_set_text(e, value_label_tile, value_label);
        }

        if e.mem.u32(0x011d_9c34) & 1 == 0 {
            let flags = e.mem.u32(0x011d_9c34);
            e.mem.set_u32(0x011d_9c34, flags | 1);
            let parent = hud_field(e, 0x138);
            let button_text = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_8b20,
                crate::dispatch::tile::find_by_path(
                    e,
                    crate::word_as(parent),
                    crate::word_as(0x0107_34c4_u32)
                )
            )
            .addr();
            e.mem.set_u32(0x011d_9c30, button_text);
        }
        let usable = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_9690,
            crate::cell_refs::scene_effects::owned_object_check(e, crate::word_as(reference))
        )
        .into_ret()
        .bool();
        let hidden = (!usable
            || (actor
                && typed_call!(
                    crate::ai::FAMILY,
                    0x0056_6950,
                    crate::ai::movement::is_player_teammate(e, crate::word_as(reference))
                )
                .into_ret()
                .bool()))
            && (!actor || {
                let player = current_player(e);
                !typed_call!(
                    crate::ai::FAMILY,
                    0x008b_c700,
                    crate::ai::actor_p6b::in_combat_with_actor(
                        e,
                        crate::word_as(reference),
                        crate::word_as(player)
                    )
                )
                .into_ret()
                .bool()
                    && !marked_actor
            });
        let mode = if hidden { 1 } else { 2 };
        for offset in (0x9c_u32..=0xc4).step_by(4) {
            let target = hud_field(e, offset);
            hud_trait(e, target, 0xff4, mode);
        }
        let button_text = e.mem.u32(0x011d_9c30);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7530,
            crate::dispatch::tile_graph::add_needs_update(
                e,
                crate::word_as(button_text),
                crate::word_as(8_u32)
            )
        );

        let name_tile = hud_field(e, 0xa8);
        let name_y = hud_float(e, name_tile, 0x100c);
        let name_tile = hud_field(e, 0xa8);
        let font_size = hud_float(e, name_tile, 0xfba);
        let name_tile = hud_field(e, 0xa8);
        let font_raw = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(name_tile),
                crate::word_as(0xfb9_u32)
            )
        )
        .into_ret()
        .f64();
        let font = x87_to_int(e, font_raw);
        let name_tile = hud_field(e, 0xa8);
        let text = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11f0,
            crate::dispatch::tile::get_string(
                e,
                crate::word_as(name_tile),
                crate::word_as(0xfc4_u32)
            )
        )
        .addr();
        let measured_height = e.with_stack(12, |e, dimensions| {
            let manager = typed_call!(
                crate::scripts::FAMILY,
                0x005b_d5b0,
                crate::scripts::fields::tesscriptfunctions_read_debug_line_array(e)
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_b020,
                crate::dispatch::text_layout::manager_calculate_string_dimensions(
                    e,
                    crate::word_as(manager),
                    crate::word_as(dimensions),
                    crate::word_as(text),
                    crate::word_as(font),
                    crate::word_as(font_size),
                    crate::word_as(0_u32)
                )
            );
            e.mem.f32(dimensions.addr() + 4)
        });
        let action_tile = hud_field(e, 0x9c);
        let action_y = hud_float(e, action_tile, 0x1004);
        let shift = quiet_f32(
            (x87_step(f64::from(action_y))
                - (x87_step(f64::from(measured_height)) - f64::from(name_y)))
            .single(),
        );
        let shift_trait = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(0x0106_f8f4_u32))
        )
        .into_ret()
        .u32();
        let action_tile = hud_field(e, 0x9c);
        hud_set_float(e, action_tile, shift_trait, shift);
        let action_tile = hud_field(e, 0x9c);
        let action_height = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(action_tile),
                crate::word_as(0xfb0_u32)
            )
        )
        .into_ret()
        .f64();
        let name_tile = hud_field(e, 0xa8);
        hud_set_float(
            e,
            name_tile,
            0xfa2,
            quiet_f32((x87_step(action_height) + f64::from(shift)).single()),
        );
        let parent_tile = hud_field(e, 0x138);
        let parent_y = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(parent_tile),
                crate::word_as(0xfa2_u32)
            )
        )
        .into_ret()
        .f64();
        let background_tile = hud_field(e, 0x13c);
        let background_height = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(background_tile),
                crate::word_as(0xfb0_u32)
            )
        )
        .into_ret()
        .f64();
        let background_y = (x87_step(parent_y) + f64::from(shift)
            - background_height
            - e.global::<f64>(0x0101_e2c0))
        .single();
        let background_tile = hud_field(e, 0x13c);
        hud_set_float(e, background_tile, 0xfa2, quiet_f32(background_y));

        let action_tile = hud_field(e, 0x9c);
        hud_trait(e, action_tile, 0xfa3, mask & 2);
        let name_tile = hud_field(e, 0xa8);
        hud_trait(e, name_tile, 0xfa3, u32::from(mask & 4 != 0));
        if mask & 6 != 0 {
            for offset in [0x7c_u32, 0x80, 0x84] {
                let tile = hud_field(e, offset);
                hud_trait(e, tile, 0xfa3, 0);
            }
        }
        let lock_tile = hud_field(e, 0xac);
        hud_trait(e, lock_tile, 0xfa3, u32::from(mask & 4 != 0));
        let value = if mask & 4 == 0 {
            0
        } else {
            let lock_tile = hud_field(e, 0xac);
            let lock_alpha = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(lock_tile),
                    crate::word_as(0xfa9_u32)
                )
            )
            .into_ret()
            .f64();
            u32::from(lock_alpha == e.global::<f64>(0x0101_2060))
        };
        let container_tile = hud_field(e, 0xb0);
        hud_trait(e, container_tile, 0xfa3, value);
        for (offset, bit) in [
            (0xb4_u32, 8_u32),
            (0xb8, 0x10),
            (0xbc, 0x20),
            (0xc0, 0x40),
            (0xc4, 0x80),
        ] {
            let tile = hud_field(e, offset);
            hud_trait(e, tile, 0xfa3, u32::from(mask & bit != 0));
        }
        typed_call!(
            crate::forms::FAMILY,
            0x004b_c5f0,
            crate::forms::inventory_stacks::release_extra_list(e, crate::word_as(item))
        );
    });
    true
}

fn clear_info_target_tiles(e: &mut Engine) -> bool {
    for offset in [0x9c_u32, 0xa8, 0xac, 0xb0, 0xb4, 0xb8, 0xbc, 0xc0, 0xc4] {
        let target_tile = hud_field(e, offset);
        hud_trait(e, target_tile, 0xfa3, 0);
    }
    if e.mem.u8(0x011d_96ba) == 0 {
        let target_tile = hud_field(e, 0xf4);
        hud_trait(e, target_tile, 0xff4, 1);
    }
    set_info_target_string(e);
    e.mem.set_u8(0x011d_96bb, 0);
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8030,
        crate::cell_refs::tes_p2::fn_00458030(e)
    )
    .into_ret()
    .u32()
        == 2
    {
        let target_tile = hud_field(e, 0x120);
        hud_trait(e, target_tile, 0xfa3, 1);
    }
    true
}

// Typed from 0076be30
/// Destroys the HUD menu and its owned tiles, messages, arrays and base menu.
pub fn fn_0076be30(e: &mut Engine, this: Ptr<HUDMainMenu>) {
    e.mem.set_u32(this.addr(), 0x0107_2df4);
    let menu_tile = typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, e.mem.u32(0x011d_96c0))
    );
    if menu_tile != 0 {
        e.vcall(menu_tile, 0, &args![1_u32]);
    }
    let audio = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, crate::word_as(1_u32))
    )
    .into_ret()
    .u32();
    let fade = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, 0x011d_9770_u32)
    );
    e.vcall(audio, 0xe8, &args![fade]);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(0x011d_9770_u32),
            crate::word_as(0_u32)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(0x011d_975c_u32),
            crate::word_as(0_u32)
        )
    );
    e.mem.set_u32(0x011d_96bc, 0);
    loop {
        let node = typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, this.addr() + 0x18c)
        );
        let message = e.mem.u32(node);
        if message == 0 {
            break;
        }
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(message))
        );
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(this.addr() + 0x18c))
        );
    }
    e.mem.set_u32(0x011d_96c0, 0);
    for (offset, callee) in [
        (0x26c, 0x0046_ffb0),
        (0x264, 0x0046_ffb0),
        (0x258, 0x0046_ffb0),
        (0x1c8, 0x0070_1520),
        (0x1ac, 0x0048_3710),
        (0x198, 0x0077_f9a0),
        (0x18c, 0x0046_ffb0),
    ] {
        let field: Ptr = Ptr::new(this.addr() + offset);
        if callee == 0x0077_f9a0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0077_f9a0,
                crate::interface::components::hudmainmenu_clear(e, crate::word_as(field))
            );
        } else {
            crate::call_one_of!(e, callee, (field); (crate::scene::FAMILY, 0x0046_ffb0, crate::scene::containers::list_destruct), (crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1), (crate::interface::FAMILY, 0x0070_1520, crate::interface::interface_ranges::fn_00701520));
        }
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c520,
        crate::dispatch::menu_lifetime::destroy(e, crate::word_as(this))
    );
}

// Typed from 00770070
/// Checks whether the HUD's tile slots 1 through 85 are populated.
pub fn fn_00770070(e: &mut Engine, this: Ptr<HUDMainMenu>) -> bool {
    (1..0x56).all(|id| e.mem.u32(tile(this, id)) != 0)
}

// Typed from 007701e0
/// `HUDMainMenu::UpdateEnemyHealth`.
pub fn hud_main_menu_update_enemy_health(e: &mut Engine, this: Ptr<HUDMainMenu>, enemy: Ptr) {
    let actor_values = enemy.addr() + 0xa4;
    let maximum = e.vcall(actor_values, 0, &args![0x10_u32]).i32() as f32;
    let current = e.vcall(actor_values, 8, &args![0x10_u32]).i32() as f32;
    let player: Ptr = Ptr::new(e.mem.u32(0x011d_ea3c));
    let threshold = to_float(
        e.inline_helper()
            .call(0x0077_00f0, &engine_core::args![player, enemy])
            .f64(),
    );
    let zero: f64 = e.global(0x0101_2060);
    let ratio = if f64::from(maximum) > zero {
        to_float(f64::from(current) / f64::from(maximum))
    } else {
        0.0
    };
    if e.mem.u32(0x011d_97bc) & 1 == 0 {
        let flags = e.mem.u32(0x011d_97bc);
        e.mem.set_u32(0x011d_97bc, flags | 1);
        e.mem.set_f32(0x011d_97b8, ratio);
    }
    if ratio != e.mem.f32(0x011d_97b8) {
        let timer = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(this.addr() + 0x224))
        )
        .into_ret()
        .u32();
        e.set(this, HUDMainMenu::iEnemyHealthTimer, timer);
        e.mem.set_f32(0x011d_97b8, ratio);
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_7ba0,
        crate::forms::fields::test_bit_23_at_8(e, crate::word_as(enemy))
    )
    .into_ret()
    .bool()
    {
        let enemy_meter = e.mem.u32(this.addr() + 0x80);
        typed_call!(
            crate::interface::FAMILY,
            0x0077_48b0,
            crate::interface::hud_main_menu::hud_main_menu_update_meter(
                e,
                crate::word_as(Ptr::<()>::new(enemy_meter)),
                crate::word_as(0.0),
                crate::word_as(2),
                crate::word_as(0),
                crate::word_as(0)
            )
        );
    } else {
        let show = !e.vcall(enemy.addr(), 0x22c, &args![0_u32]).bool();
        let enemy_meter = e.mem.u32(this.addr() + 0x80);
        typed_call!(
            crate::interface::FAMILY,
            0x0077_48b0,
            crate::interface::hud_main_menu::hud_main_menu_update_meter(
                e,
                crate::word_as(Ptr::<()>::new(enemy_meter)),
                crate::word_as(ratio),
                crate::word_as(2),
                crate::word_as(i32::from(show)),
                crate::word_as(0)
            )
        );
    }
    e.with_stack(0x108, |e, storage| {
        e.mem.set_f32(storage.addr(), 0.0);
        let current_player = e.mem.u32(0x011d_ea3c);
        e.call(0x005e_58f0, &args![0x2f_u32, current_player, storage]);
        if f64::from(e.mem.f32(storage.addr())) > zero {
            let damage_label = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(0x011d_396c_u32))
            )
            .into_ret()
            .u32();
            let health_as_int = typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, f64::from(current))
            )
            .into_ret()
            .i32();
            let health_label = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(0x011d_50b0_u32))
            )
            .into_ret()
            .u32();
            let name = typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(enemy))
            )
            .into_ret()
            .u32();
            e.call(
                0x00ec_623a,
                &args![
                    storage.addr() + 4,
                    0x0107_3460_u32,
                    name,
                    health_label,
                    health_as_int,
                    damage_label,
                    f64::from(threshold)
                ],
            );
            let current_menu = e.mem.u32(0x011d_96c0);
            let hud_text = e.mem.u32(current_menu + 0x84);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1350,
                crate::dispatch::tile::set_string(
                    e,
                    crate::word_as(hud_text),
                    crate::word_as(0xfc4_u32),
                    crate::word_as(storage.addr() + 4),
                    crate::word_as(1_u32)
                )
            );
        } else {
            let name = typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(enemy))
            )
            .into_ret()
            .u32();
            let current_menu = e.mem.u32(0x011d_96c0);
            let hud_text = e.mem.u32(current_menu + 0x84);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1350,
                crate::dispatch::tile::set_string(
                    e,
                    crate::word_as(hud_text),
                    crate::word_as(0xfc4_u32),
                    crate::word_as(name),
                    crate::word_as(1_u32)
                )
            );
        }
    });
}

fn quiet_f32(value: f32) -> f32 {
    let bits = value.to_bits();
    f32::from_bits(
        if bits & 0x7f80_0000 == 0x7f80_0000 && bits & 0x007f_ffff != 0 {
            bits | 0x0040_0000
        } else {
            bits
        },
    )
}

/// `FISTP` truncating to 64 bits, the low word kept (`0` when the value does not fit).
pub(crate) fn fistp_i64_low(value: f64) -> u32 {
    crate::pathing::low_word(engine_core::x87::fistp_chop64(value))
}

/// Seconds to milliseconds as the HUD does it: FLD float, FMUL double 1000.0, the product
/// rounded with the running thread's control word (770d0b, 771277, 7714d7, 77ac49, 77b028,
/// 77b0a5, 77b0fc, 77db85, 77e1d1, 77e394).
fn seconds_to_ms(e: &Engine, seconds_bits: u32) -> f64 {
    x87_mul(x87_load32(seconds_bits), e.global::<f64>(0x0101_7b70))
}

fn set_visibility_trait(e: &mut Engine, offset: u32, mask: u32) {
    let menu = e.mem.u32(0x011d_96c0);
    let value = e.mem.u32(menu + 0x1bc) & mask;
    let current_tile = e.mem.u32(e.mem.u32(0x011d_96c0) + offset);
    hud_trait(e, current_tile, 0xfa3, value);
}

// Typed from 00771700
/// `HUDMainMenu::SetMenuMode`.
pub fn hud_main_menu_set_menu_mode(e: &mut Engine, requested_mode: i32) {
    if e.mem.u32(0x011d_96c0) == 0 {
        return;
    }
    let mut mode = requested_mode;
    let menu = e.mem.u32(0x011d_96c0);
    if typed_call!(
        crate::forms::FAMILY,
        0x0059_bb30,
        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(menu))
    )
    .into_ret()
    .i32()
        != 1
    {
        let menu = e.mem.u32(0x011d_96c0);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_db20,
            crate::dispatch::menu_archive::start_fade_in(e, crate::word_as(menu))
        );
    }
    if mode == 1 {
        let top_menu = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_23c0,
            crate::interface::interface_cpp::interface_get_top_menu_id(e)
        );
        mode = match top_menu {
            0 | 0x3ec => {
                let player = e.mem.u32(0x011d_ea3c);
                if e.vcall(player, 0x214, &args![]).u32() == 4 {
                    0xb
                } else {
                    let player = e.mem.u32(0x011d_ea3c);
                    if e.vcall(player, 0x214, &args![]).u32() == 9 {
                        0xb
                    } else {
                        let player = e.mem.u32(0x011d_ea3c);
                        if e.vcall(player, 0x214, &args![]).u32() != 0 {
                            10
                        } else if typed_call!(
                            leaf::FAMILY,
                            0x0044_ddc0,
                            leaf::word_at_8(e, 0x011f_2250_u32)
                        ) == 4
                        {
                            8
                        } else {
                            let player = e.mem.u32(0x011d_ea3c);
                            if typed_call!(
                                crate::game_update::FAMILY,
                                0x005a_03f0,
                                crate::game_update::readers::controls_disabled(
                                    e,
                                    crate::word_as(player),
                                    crate::word_as(1_u32)
                                )
                            )
                            .into_ret()
                            .u8()
                                != 0
                            {
                                typed_call!(
                                    crate::interface::FAMILY,
                                    0x0077_1700,
                                    crate::interface::hud_main_menu::hud_main_menu_set_menu_mode(
                                        e,
                                        crate::word_as(0xc)
                                    )
                                );
                                1
                            } else {
                                let player = e.mem.u32(0x011d_ea3c);
                                if typed_call!(
                                    crate::ai::FAMILY,
                                    0x008b_bc10,
                                    crate::ai::actor_p6::iron_sights(e, crate::word_as(player))
                                )
                                .into_ret()
                                .u8()
                                    != 0
                                {
                                    0x16
                                } else {
                                    2
                                }
                            }
                        }
                    }
                }
            }
            0x3ea | 0x3eb | 0x3f6 | 0x3ff | 0x40b | 0x425 => 3,
            0x3ef => 5,
            0x3f0 => 9,
            0x3f1 => 6,
            0x3f4 => 0xb,
            0x3f5 => 4,
            0x41f | 0x421 => 0x10,
            0x420 => 7,
            _ => 1,
        };
    }
    if mode == 0x16 {
        let weapon = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, 0x011d_9770_u32)
        );
        if weapon != 0 {
            let weapon = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, 0x011d_9770_u32)
            );
            if typed_call!(
                crate::multibound::FAMILY,
                0x0045_bc00,
                crate::multibound::getters::node_child(
                    e,
                    crate::word_as(weapon),
                    crate::word_as(0_u32)
                )
            )
            .into_ret()
            .u32()
                != 0
            {
                let player = e.mem.u32(0x011d_ea3c);
                if typed_call!(
                    crate::ai::FAMILY,
                    0x008a_16d0,
                    crate::ai::actor_p3::actor_is_weapon_drawn(e, crate::word_as(player))
                )
                .into_ret()
                .u8()
                    != 0
                {
                    mode = 0x17;
                }
            }
        }
    }
    if mode != 0x18 && mode != 4 && mode != 5 {
        let player = e.mem.u32(0x011d_ea3c);
        if typed_call!(
            crate::game_update::FAMILY,
            0x005a_03f0,
            crate::game_update::readers::controls_disabled(
                e,
                crate::word_as(player),
                crate::word_as(1_u32)
            )
        )
        .into_ret()
        .u8()
            != 0
        {
            let selected = typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::interface_manager_singleton(e)
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::interface::FAMILY,
                0x0071_9ae0,
                crate::interface::methods::interfacemanager_test_object(
                    e,
                    crate::word_as(selected)
                )
            )
            .into_ret()
            .u8()
                != 0
            {
                mode = 2;
            } else if mode != 6 {
                mode = 0xc;
            }
        }
    }
    let flags = match mode {
        2 | 0xd | 0x14 | 0x16 => {
            let player = e.mem.u32(0x011d_ea3c);
            let flags = if typed_call!(
                crate::game_update::FAMILY,
                0x005a_03f0,
                crate::game_update::readers::controls_disabled(
                    e,
                    crate::word_as(player),
                    crate::word_as(0x20_u32)
                )
            )
            .into_ret()
            .u8()
                != 0
            {
                0x1fdff
            } else {
                0x1ffff
            };
            let menu = e.mem.u32(0x011d_96c0);
            e.mem.set_u32(menu + 0x1bc, flags);
            typed_call!(
                crate::interface::FAMILY,
                0x0077_8b10,
                crate::interface::operations::hud_main_menu_refresh_info_for_ref(e)
            );
            None
        }
        3 | 7 => Some(0x100),
        4 | 5 | 0xe | 0x11 | 0x12 | 0x15 | 0x18 | 0x13 | 0x19 => Some(0),
        6 => Some(0x1110),
        8 => Some(0x108),
        9 => Some(0x1000),
        10 => Some(0x11dbf),
        0xb => Some(0x11fff),
        0xc => Some(0x1514),
        0xf | 0x10 => Some(0x1010),
        0x17 => Some(8),
        _ => None,
    };
    if let Some(flags) = flags {
        if !matches!(mode, 10..=0xc) {
            let menu = e.mem.u32(0x011d_96c0);
            typed_call!(
                crate::interface::FAMILY,
                0x0077_5670,
                crate::interface::components::hud_main_menu_hide_subtitle(e, crate::word_as(menu))
            );
        }
        let menu = e.mem.u32(0x011d_96c0);
        e.mem.set_u32(menu + 0x1bc, flags);
    }
    let menu = e.mem.u32(0x011d_96c0);
    let flags = e.mem.u32(menu + 0x1bc) & e.mem.u32(menu + 0x1c0);
    e.mem.set_u32(menu + 0x1bc, flags);
    if e.mem.u8(0x011d_96bb) != 0 {
        let menu = e.mem.u32(0x011d_96c0);
        let flags = e.mem.u32(menu + 0x1bc);
        e.mem.set_u32(menu + 0x1bc, flags & !8);
    }
    let player = e.mem.u32(0x011d_ea3c);
    if player != 0
        && typed_call!(
            crate::interface::FAMILY,
            0x0077_21a0,
            crate::interface::fields::hudmainmenu_read_u32_at_e34(
                e,
                crate::word_as(Ptr::<()>::new(player))
            )
        )
        .addr()
            != 0
    {
        let player = e.mem.u32(0x011d_ea3c);
        if typed_call!(
            crate::forms::FAMILY,
            0x0052_4d10,
            crate::forms::fields::tesobjectweap_read_u8_at_64b(e, crate::word_as(player))
        )
        .into_ret()
        .u8()
            == 0
        {
            let menu = e.mem.u32(0x011d_96c0);
            let flags = e.mem.u32(menu + 0x1bc);
            e.mem.set_u32(menu + 0x1bc, flags & !0x40);
        }
    }
    let meter_tile = hud_tile(e, 0x47);
    let value = to_float(
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(meter_tile),
                crate::word_as(0x1007_u32)
            )
        )
        .into_ret()
        .f64(),
    );
    let value = if mode == 6 {
        (x87_step(f64::from(value)) - e.global::<f64>(0x0107_3488)).single()
    } else {
        value
    };
    let meter_tile = hud_tile(e, 0x47);
    hud_set_float(e, meter_tile, 0xfa2, value);
    let menu = e.mem.u32(0x011d_96c0);
    let prior_mode = e.mem.u32(menu + 0x1c4);
    if prior_mode != 0x17 && mode == 0x17 {
        typed_call!(
            crate::interface::FAMILY,
            0x0077_f3c0,
            crate::interface::components::hud_main_menu_set_gun_scope_visible(
                e,
                crate::word_as(1_u32)
            )
        );
    } else if prior_mode == 0x17 && mode != 0x17 {
        typed_call!(
            crate::interface::FAMILY,
            0x0077_f3c0,
            crate::interface::components::hud_main_menu_set_gun_scope_visible(
                e,
                crate::word_as(0_u32)
            )
        );
    }
    let menu = e.mem.u32(0x011d_96c0);
    e.mem.set_u32(menu + 0x1c4, mode as u32);
    if !matches!(
        mode,
        0x14 | 6 | 2 | 5 | 0xe | 0x11 | 9 | 0xb | 0x12 | 0x13 | 0x19
    ) {
        let menu = e.mem.u32(0x011d_96c0);
        e.mem.set_u8(menu + 0x254, 1);
    }
    for (offset, bit) in [
        (0x114, 1),
        (0x118, 2),
        (0x11c, 4),
        (0x120, 8),
        (0x124, 0x10),
        (0x128, 0x20),
        (0x12c, 0x40),
        (0x130, 0x80),
        (0x134, 0x100),
        (0x138, 0x200),
        (0x13c, 0x400),
        (0x140, 0x800),
        (0x144, 0x1000),
        (0x148, 0x2000),
        (0x14c, 0x4000),
        (0x150, 0x8000),
        (0x15c, 1),
        (0x160, 0x10000),
        (0x180, 1),
    ] {
        set_visibility_trait(e, offset, bit);
    }
    let menu = e.mem.u32(0x011d_96c0);
    if e.mem.u32(menu + 0x1bc) & 1 == 0 {
        for offset in [0x154, 0x170] {
            let menu = e.mem.u32(0x011d_96c0);
            let current_tile = e.mem.u32(menu + offset);
            hud_trait(e, current_tile, 0xfa3, 0);
        }
    }
    let menu = e.mem.u32(0x011d_96c0);
    if e.mem.u32(menu + 0x1bc) & 8 == 0 {
        for offset in [0x158, 0x174] {
            let menu = e.mem.u32(0x011d_96c0);
            let current_tile = e.mem.u32(menu + offset);
            hud_trait(e, current_tile, 0xfa3, 0);
        }
    }
    let menu = e.mem.u32(0x011d_96c0);
    if typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8ce0,
        crate::bs_audio::handle::is_valid(e, crate::word_as(menu + 0x1ac))
    )
    .into_ret()
    .u8()
        != 0
    {
        let menu = e.mem.u32(0x011d_96c0);
        if e.mem.u32(menu + 0x1bc) & 4 != 0 {
            let menu = e.mem.u32(0x011d_96c0);
            typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8830,
                crate::bs_audio::handle::play(
                    e,
                    crate::word_as(menu + 0x1ac),
                    crate::word_as(0_u32)
                )
            );
        } else {
            let menu = e.mem.u32(0x011d_96c0);
            typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_88b0,
                crate::bs_audio::handle::pause(e, crate::word_as(menu + 0x1ac))
            );
        }
    }
}

// Typed from 00772840
/// `HUDMainMenu::HeadingBetweenLocations`.
pub fn hud_main_menu_heading_between_locations(e: &mut Engine, from: Ptr, to: Ptr) -> f64 {
    e.with_stack(12, |e, relative| {
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(to),
                crate::word_as(relative),
                crate::word_as(from)
            )
        );
        let x = e.mem.f32(relative.addr());
        let y = e.mem.f32(relative.addr() + 4);
        let mut radians = 0.0_f32;
        if y != 0.0 {
            let ratio = to_float(f64::from(x) / f64::from(y));
            radians = typed_call!(
                crate::forms::FAMILY,
                0x004b_1460,
                crate::forms::inventory_updates::globalfunc_query_crt_arc_tangent(
                    e,
                    crate::word_as(ratio)
                )
            )
            .into_ret()
            .f32();
            if y < 0.0 {
                let pi: f64 = e.global(0x0101_ff40);
                radians = (x87_step(f64::from(radians)) + pi).single();
            }
        } else if x < 0.0 {
            radians = e.global(0x0102_b3c8);
        }
        let clamped = typed_call!(
            crate::forms::FAMILY,
            0x004b_1480,
            crate::forms::inventory_updates::clamp_angle(e, crate::word_as(radians))
        )
        .into_ret()
        .f32();
        let degrees_per_radian: f64 = e.global(0x0102_f248);
        f64::from((x87_step(f64::from(clamped)) * degrees_per_radian).single())
    })
}

// Typed from 00773190
/// `HUDMainMenu::SetEnemyActor`.
pub fn hud_main_menu_set_enemy_actor(e: &mut Engine, enemy: Ptr) {
    let blocked = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(0x011e_0988_u32))
    )
    .into_ret()
    .u32();
    if e.mem.u8(blocked) != 0
        || (!enemy.is_null() && e.vcall(enemy.addr(), 0x22c, &args![0_u32]).bool())
    {
        return;
    }
    let menu = e.mem.u32(0x011d_96c0);
    if menu == 0 {
        return;
    }
    let mode = typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, 0x011f_2250_u32)
    )
    .into_ret()
    .i32();
    let chosen = if mode == 4 {
        let alternative = e.mem.u32(0x011f_21cc);
        if alternative != 0 && e.vcall(alternative, 0x100, &args![]).bool() {
            alternative
        } else {
            0
        }
    } else {
        enemy.addr()
    };
    e.mem.set_u32(menu + 0x21c, chosen);
    if chosen != 0 {
        let name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(chosen))
        )
        .into_ret()
        .u32();
        let current_menu = e.mem.u32(0x011d_96c0);
        let name_tile = e.mem.u32(current_menu + 0x84);
        hud_set_text(e, name_tile, name);
        let current_menu = e.mem.u32(0x011d_96c0);
        typed_call!(
            crate::interface::FAMILY,
            0x0077_1520,
            crate::interface::lifecycle::hudmainmenu_invoke_in_order(
                e,
                crate::word_as(Ptr::<()>::new(current_menu + 0x224))
            )
        );
        let current_menu = e.mem.u32(0x011d_96c0);
        let now = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(current_menu + 0x224))
        )
        .into_ret()
        .u32();
        let current_menu = e.mem.u32(0x011d_96c0);
        e.mem.set_u32(current_menu + 0x244, now);
    }
}

pub(crate) fn x87_to_int(e: &mut Engine, value: f64) -> i32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    )
    .into_ret()
    .i32()
}

/// The number of images of a HUD meter: `ftol(width * fraction / scale)` as `UpdateMeter`
/// (007748b0) and `UpdateMeter_ov2` (00774b00) compute it with FILD width, FMUL float
/// fraction, FIDIV scale and `00ec62c0`. The product and the quotient each round with the
/// running thread's control word.
fn meter_quotient(e: &mut Engine, width: i32, fraction: f32, scale: i32) -> i32 {
    let product = x87_mul(f64::from(width), f64::from(fraction));
    x87_to_int(e, x87_div(product, f64::from(scale)))
}

// Typed from 007748b0, read against fnv_decomp
/// `HUDMainMenu::UpdateMeter`.
pub fn hud_main_menu_update_meter(
    e: &mut Engine,
    target: Ptr,
    mut fraction: f32,
    anchor: i32,
    minimum_images: i32,
    x_offset: i32,
) {
    for (bit, name, slot) in [
        (1_u32, 0x0107_3424_u32, 0x011d_9c14_u32),
        (2, 0x0107_3418, 0x011d_9c10),
        (4, 0x0107_3430, 0x011d_9c0c),
    ] {
        let flags = e.mem.u32(0x011d_9c18);
        if flags & bit == 0 {
            e.mem.set_u32(0x011d_9c18, flags | bit);
            let trait_id = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0940,
                crate::dispatch::tile_graph::add_user_trait(
                    e,
                    crate::word_as(name),
                    crate::word_as(u32::MAX)
                )
            )
            .into_ret()
            .u32();
            e.mem.set_u32(slot, trait_id);
        }
    }
    if target.is_null() || e.mem.u32(0x011d_96c0) == 0 {
        return;
    }
    let one: f64 = e.global(0x0101_2070);
    if f64::from(fraction) > one {
        fraction = 1.0;
    } else if f64::from(fraction) < e.global::<f64>(0x0101_2060) {
        fraction = 0.0;
    }
    let width_trait = e.mem.u32(0x011d_9c14);
    let width_raw = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(target), crate::word_as(width_trait))
    )
    .into_ret()
    .f64();
    let width = x87_to_int(e, width_raw);
    let image_trait = e.mem.u32(0x011d_9c10);
    let image_raw = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(target), crate::word_as(image_trait))
    )
    .into_ret()
    .f64();
    let image = x87_to_int(e, image_raw);
    let zero: f64 = e.global(0x0101_2060);
    let positive = if f64::from(fraction) >= zero {
        fraction
    } else {
        0.0
    };
    let scale = if anchor == 2 {
        image.wrapping_shl(1)
    } else {
        image
    };
    // 00774a19..00774a2a and 00774a59..00774a62.
    let quotient = meter_quotient(e, width, positive, scale);
    let mut displayed_width = quotient.wrapping_mul(scale);
    let minimum_width = image.wrapping_mul(minimum_images);
    if displayed_width < minimum_width {
        displayed_width = minimum_width;
    }
    let x_trait = e.mem.u32(0x011d_9c0c);
    let x_raw = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(target), crate::word_as(x_trait))
    )
    .into_ret()
    .f64();
    let mut position = x87_to_int(e, x_raw);
    if anchor == 1 {
        position = position.wrapping_sub(displayed_width);
    } else if anchor == 2 {
        position = position.wrapping_sub(displayed_width / 2);
    }
    position = position.wrapping_add(x_offset);
    hud_trait(
        e,
        target.addr(),
        0xfb1,
        crate::crt::unsigned(displayed_width),
    );
    hud_trait(e, target.addr(), 0xfa1, crate::crt::unsigned(position));
}

// Typed from 00774b00, read against fnv_decomp
/// `HUDMainMenu::UpdateMeter_ov2`.
pub fn hud_main_menu_update_meter_ov2(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    mut first_fraction: f32,
    mut second_fraction: f32,
    anchor: i32,
    minimum_images: i32,
) {
    for (bit, name, slot) in [
        (1_u32, 0x0107_3424_u32, 0x011d_9c28_u32),
        (2, 0x0107_3418, 0x011d_9c24),
        (4, 0x0107_3430, 0x011d_9c20),
        (8, 0x0107_34b8, 0x011d_9c1c),
    ] {
        let flags = e.mem.u32(0x011d_9c2c);
        if flags & bit == 0 {
            e.mem.set_u32(0x011d_9c2c, flags | bit);
            let trait_id = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0940,
                crate::dispatch::tile_graph::add_user_trait(
                    e,
                    crate::word_as(name),
                    crate::word_as(u32::MAX)
                )
            )
            .into_ret()
            .u32();
            e.mem.set_u32(slot, trait_id);
        }
    }
    if first.is_null() || second.is_null() || e.mem.u32(0x011d_96c0) == 0 {
        return;
    }
    for fraction in [&mut first_fraction, &mut second_fraction] {
        if f64::from(*fraction) > e.global::<f64>(0x0101_2070) {
            *fraction = 1.0;
        } else if f64::from(*fraction) < e.global::<f64>(0x0101_2060) {
            *fraction = 0.0;
        }
    }
    let total_trait = e.mem.u32(0x011d_9c28);
    let total_raw = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(first), crate::word_as(total_trait))
    )
    .into_ret()
    .f64();
    let total_width = x87_to_int(e, total_raw);
    let image_trait = e.mem.u32(0x011d_9c24);
    let image_raw = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(first), crate::word_as(image_trait))
    )
    .into_ret()
    .f64();
    let image_width = x87_to_int(e, image_raw);
    let scale = if anchor == 2 {
        image_width.wrapping_shl(1)
    } else {
        image_width
    };
    let first_positive = if f64::from(first_fraction) >= e.global::<f64>(0x0101_2060) {
        first_fraction
    } else {
        0.0
    };
    // Each width is FILD total / FMUL float / FIDIV scale, the product and the quotient
    // rounded to the thread's precision (00774cda..00774ce8, 00774cfb..00774d09,
    // 00774d3b..00774d41, 00774d50..00774d56).
    let _first_width_before_second_conversion =
        meter_quotient(e, total_width, first_positive, scale).wrapping_mul(scale);
    let mut second_width =
        meter_quotient(e, total_width, second_fraction, scale).wrapping_mul(scale);
    // The PC body recalculates the first width after both conversions, so
    // preserve this callback-visible ordering rather than reuse first_width.
    let first_positive = if f64::from(first_fraction) >= e.global::<f64>(0x0101_2060) {
        first_fraction
    } else {
        0.0
    };
    // 00774d88..00774d96, 00774dc8..00774dce.
    let first_width = meter_quotient(e, total_width, first_positive, scale).wrapping_mul(scale);
    let original_x_trait = e.mem.u32(0x011d_9c20);
    let original_x_raw = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(
            e,
            crate::word_as(first),
            crate::word_as(original_x_trait)
        )
    )
    .into_ret()
    .f64();
    let mut first_x = x87_to_int(e, original_x_raw);
    if anchor == 1 {
        first_x = first_x.wrapping_sub(first_width);
    } else if anchor == 2 {
        first_x = first_x.wrapping_sub(first_width / 2);
    }
    let original_x_trait = e.mem.u32(0x011d_9c20);
    let original_x_raw = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(
            e,
            crate::word_as(second),
            crate::word_as(original_x_trait)
        )
    )
    .into_ret()
    .f64();
    let mut second_x = x87_to_int(e, original_x_raw);
    if anchor == 1 {
        let width_difference = second_width.wrapping_sub(first_width);
        second_x = first_x.wrapping_sub(width_difference);
        let original_x_trait = e.mem.u32(0x011d_9c20);
        let original_x_raw = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(second),
                crate::word_as(original_x_trait)
            )
        )
        .into_ret()
        .f64();
        let original_x = x87_to_int(e, original_x_raw);
        second_width = typed_call!(
            crate::forms::FAMILY,
            0x004a_8f20,
            crate::forms::methods::object_get_2(
                e,
                crate::word_as(width_difference),
                crate::word_as(original_x.wrapping_sub(second_x))
            )
        )
        .into_ret()
        .i32();
    } else if anchor == 0 {
        second_x = second_x.wrapping_add(first_width);
    } else if anchor == 2 {
        second_x = second_x.wrapping_sub(second_width / 2);
        second_width = first_x.wrapping_sub(second_x);
        let child_storage = typed_call!(
            crate::interface::FAMILY,
            0x0073_ac90,
            crate::interface::interface_ranges::fn_0073ac90(e, crate::word_as(second.addr() + 4))
        )
        .into_ret()
        .u32();
        let child = e.mem.u32(child_storage);
        hud_trait(e, child, 0xfb1, second_width as u32);
        hud_trait(
            e,
            child,
            0xfa1,
            crate::crt::unsigned(first_x.wrapping_add(first_width)),
        );
        if !typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7ed0,
            crate::dispatch::tile_graph::has_fade_control(
                e,
                crate::word_as(child),
                crate::word_as(0xfa9_u32)
            )
        )
        .into_ret()
        .bool()
        {
            let target_alpha: f32 = quiet_f32(e.global(0x0102_3cd8));
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_7c60,
                crate::dispatch::tile_graph::add_fade_control(
                    e,
                    crate::word_as(child),
                    crate::word_as(0xfa9_u32),
                    crate::word_as(0.0_f32),
                    crate::word_as(target_alpha),
                    crate::word_as(1.0_f32),
                    crate::word_as(1_u32)
                )
            );
        }
    }
    if first_width == 0 && second_width < image_width.wrapping_mul(minimum_images) {
        second_width = image_width.wrapping_mul(minimum_images);
    }
    hud_trait(e, first.addr(), 0xfb1, crate::crt::unsigned(first_width));
    hud_trait(e, first.addr(), 0xfa1, crate::crt::unsigned(first_x));
    hud_trait(e, second.addr(), 0xfb1, second_width as u32);
    hud_trait(e, second.addr(), 0xfa1, crate::crt::unsigned(second_x));
    if !typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7ed0,
        crate::dispatch::tile_graph::has_fade_control(
            e,
            crate::word_as(second),
            crate::word_as(0xfa9_u32)
        )
    )
    .into_ret()
    .bool()
    {
        let target_alpha: f32 = quiet_f32(e.global(0x0102_3cd8));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7c60,
            crate::dispatch::tile_graph::add_fade_control(
                e,
                crate::word_as(second),
                crate::word_as(0xfa9_u32),
                crate::word_as(0.0_f32),
                crate::word_as(target_alpha),
                crate::word_as(1.0_f32),
                crate::word_as(1_u32)
            )
        );
    }
}

// Typed from 00774fd0
/// `HUDMainMenu::ShowSubtitle`.
#[allow(clippy::too_many_arguments)]
pub fn hud_main_menu_show_subtitle(
    e: &mut Engine,
    this: Ptr<HUDMainMenu>,
    text: Ptr,
    sound_0: u32,
    sound_1: u32,
    sound_2: u32,
    point_0: u32,
    point_1: u32,
    point_2: u32,
    speaker: Ptr,
    force_priority: u8,
) -> bool {
    e.with_stack(12, |e, sound| {
        e.mem.set_u32(sound.addr(), sound_0);
        e.mem.set_u32(sound.addr() + 4, sound_1);
        e.mem.set_u32(sound.addr() + 8, sound_2);
        let mut shown = false;
        let actor = if speaker.is_null() || !e.vcall(speaker.addr(), 0x100, &args![]).bool() {
            0
        } else {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(speaker),
                    crate::word_as(0_u32),
                    crate::word_as(0x0118_41cc_u32),
                    crate::word_as(0x0118_46d4_u32),
                    crate::word_as(0_u32)
                )
            )
            .into_ret()
            .u32()
        };
        if !text.is_null() {
            let subtitles_setting = typed_call!(
                crate::game_update::FAMILY,
                0x0040_8d60,
                crate::game_update::readers::setting_byte(e, crate::word_as(0x011d_8928_u32))
            )
            .into_ret()
            .u32();
            let allowed = e.mem.u8(subtitles_setting) != 0
                || (actor != 0
                    && typed_call!(
                        crate::ai::FAMILY,
                        0x008c_1bc0,
                        crate::ai::actor_p7::always_show_subtitles(e, crate::word_as(actor))
                    )
                    .into_ret()
                    .bool());
            if allowed {
                let allocated = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, crate::word_as(0x11c_u32))
                )
                .into_ret()
                .u32();
                let subtitle = if allocated == 0 {
                    0
                } else {
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0077_5210,
                        crate::interface::methods::hudmainmenu_get_offset_3(
                            e,
                            crate::word_as(Ptr::<()>::new(allocated))
                        )
                    )
                    .addr()
                };
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(subtitle),
                        crate::word_as(0x104_u32),
                        crate::word_as(text)
                    )
                );
                for (offset, value) in [(0x10c, point_0), (0x110, point_1), (0x114, point_2)] {
                    e.mem.set_u32(subtitle + offset, value);
                }
                let duration_ms = typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8b30,
                    crate::bs_audio::handle::get_duration(e, crate::word_as(sound))
                )
                .into_ret()
                .i32();
                let duration =
                    (x87_step(f64::from(duration_ms)) / e.global::<f64>(0x0101_7b70)).single();
                e.mem.set_f32(subtitle + 0x108, duration);
                if f64::from(duration) == e.global::<f64>(0x0101_2060) {
                    let length = typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_6130,
                        crate::crt::string::strlen(e, crate::word_as(text))
                    )
                    .into_ret()
                    .u32();
                    let rate_setting = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3e20,
                        crate::game_update::readers::setting_float(
                            e,
                            crate::word_as(0x011d_2178_u32)
                        )
                    )
                    .into_ret()
                    .u32();
                    let fallback = to_float(f64::from(e.mem.f32(rate_setting)) * f64::from(length));
                    e.mem.set_f32(subtitle + 0x108, fallback);
                }
                let priority = if force_priority != 0 {
                    i32::MAX
                } else if speaker.addr() == e.mem.u32(0x011d_ea3c) {
                    0
                } else if speaker.is_null() {
                    1
                } else {
                    2
                };
                e.mem.set_i32(subtitle + 0x118, priority);
                let now = typed_call!(
                    crate::scene::FAMILY,
                    0x0082_5c00,
                    crate::scene::frame::word_at_14(e, crate::word_as(this.addr() + 0x224))
                )
                .into_ret()
                .u32();
                e.mem.set_u32(subtitle + 0x104, now);
                e.with_stack(4, |e, pointer| {
                    e.mem.set_u32(pointer.addr(), subtitle);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x007c_b2e0,
                        crate::ai::components::hitdata_update_array_reserve_slot(
                            e,
                            crate::word_as(this.addr() + 0x198),
                            crate::word_as(pointer)
                        )
                    );
                });
                shown = true;
            }
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(sound))
        );
        shown
    })
}

// Typed from 00775230
/// Chooses the subtitle record by squared distance from the player, priority and the
/// forced-priority sentinel.
pub fn fn_00775230(e: &mut Engine, this: Ptr<HUDMainMenu>) -> Ptr {
    let mut selected = 0;
    let mut best_distance: f32 = quiet_f32(e.global(0x0101_6970));
    let player = e.mem.u32(0x011d_ea3c);
    let player_position = e.vcall(player, 0x1f4, &args![]).u32();
    e.with_stack(24, |e, scratch| {
        let difference = scratch.addr();
        let copied_position = difference + 12;
        for offset in [0_u32, 4, 8] {
            e.mem.set_u32(
                copied_position + offset,
                e.mem.u32(player_position + offset),
            );
        }
        let mut index = 0_u32;
        loop {
            let count = typed_call!(
                leaf::FAMILY,
                0x0044_ddc0,
                leaf::word_at_8(e, this.addr() + 0x198)
            );
            if index >= count {
                break;
            }
            let element = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, this.addr() + 0x198, index)
            );
            let subtitle = e.mem.u32(element);
            let vector = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(subtitle + 0x10c),
                    crate::word_as(difference),
                    crate::word_as(copied_position)
                )
            )
            .addr();
            let distance = to_float(
                typed_call!(
                    crate::pathing::FAMILY,
                    0x004a_7290,
                    crate::pathing::point::length_squared(e, crate::word_as(vector))
                )
                .into_ret()
                .f64(),
            );
            let in_range = if selected == 0 {
                let threshold: f32 = quiet_f32(e.global(0x0101_3d84));
                let threshold = typed_call!(
                    crate::magic::FAMILY,
                    0x0068_5d20,
                    crate::magic::operations::bstempeffectgeometrydecal_query(
                        e,
                        crate::word_as(threshold),
                        crate::word_as(2_u32)
                    )
                )
                .into_ret()
                .f64();
                f64::from(distance) <= threshold
            } else {
                true
            };
            let mut choose = selected == 0 && in_range;
            if selected != 0 && distance < best_distance {
                let element = typed_call!(
                    leaf::FAMILY,
                    0x0087_7a30,
                    leaf::array_element(e, this.addr() + 0x198, index)
                );
                let subtitle = e.mem.u32(element);
                choose = e.mem.i32(subtitle + 0x118) >= e.mem.i32(selected + 0x118);
            }
            if !choose {
                let element = typed_call!(
                    leaf::FAMILY,
                    0x0087_7a30,
                    leaf::array_element(e, this.addr() + 0x198, index)
                );
                let subtitle = e.mem.u32(element);
                choose = e.mem.i32(subtitle + 0x118) == i32::MAX;
            }
            if choose {
                let element = typed_call!(
                    leaf::FAMILY,
                    0x0087_7a30,
                    leaf::array_element(e, this.addr() + 0x198, index)
                );
                selected = e.mem.u32(element);
                best_distance = distance;
            }
            index = index.wrapping_add(1);
        }
    });
    Ptr::new(selected)
}

/// A HUD corner message record's layout: its text buffer, then the icon path and the sound name
/// (0x104 bytes each) and the display time (`f32`). The exe's text buffer is 0x104 bytes (record
/// 0x310); JIP LN NVSE's G10 ("Increase corner message max text length to 0x203 characters", a
/// fix row: 16 bytes in `fn_00775380`, `DoIdle` and `HideMessage`) makes it 0x204 (record 0x410),
/// moving the icon, sound and time 0x100 later. The icon and sound buffers stay 0x104 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CornerMessage {
    /// The text buffer's size (and the text copy's limit).
    text: u32,
}

// Typed from 00775380
/// Queues a HUD corner message, choosing its default icon from the PC jump table when no path is
/// supplied.
#[allow(clippy::too_many_arguments)]
pub fn fn_00775380(
    e: &mut Engine,
    this: Ptr<HUDMainMenu>,
    text: Ptr,
    icon_kind: u32,
    icon_path: Ptr,
    sound_name: Ptr,
    duration: f32,
    urgent: u8,
) -> bool {
    if text.is_null() {
        return false;
    }
    // JIP LN NVSE's G10 at `0x007753B8` (group GA's row and handler, a fix row): the record's
    // layout, the exe's or JIP's 0x203-character one ([`CornerMessage`]).
    let layout = CornerMessage::at(e, 0x0077_53b8);
    let record = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(layout.size()))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(record),
            crate::word_as(layout.text),
            crate::word_as(text)
        )
    );
    e.mem.set_f32(record + layout.time(), quiet_f32(duration));
    if !icon_path.is_null() && e.mem.u8(icon_path.addr()) != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(record + layout.icon()),
                crate::word_as(0x104_u32),
                crate::word_as(icon_path)
            )
        );
    } else {
        // The four cases are ordered by the jump table at 00775658.
        let default_icon = match icon_kind {
            0 => Some(0x0102_08e0_u32),
            1 => Some(0x0103_a830),
            2 => Some(0x0102_08a0),
            3 => Some(0x0104_bfe8),
            _ => None,
        };
        if let Some(path) = default_icon {
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(record + layout.icon()),
                    crate::word_as(0x104_u32),
                    crate::word_as(path)
                )
            );
        }
    }
    if sound_name.is_null() {
        e.mem.set_u8(record + layout.sound(), 0);
    } else {
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(record + layout.sound()),
                crate::word_as(0x104_u32),
                crate::word_as(sound_name)
            )
        );
    }
    e.with_stack(4, |e, record_pointer| {
        e.mem.set_u32(record_pointer.addr(), record);
        let list = this.addr() + 0x18c;
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            typed_call!(
                crate::ai::FAMILY,
                0x0090_5820,
                crate::ai::actor_state::list_append(
                    e,
                    crate::word_as(list),
                    crate::word_as(record_pointer)
                )
            );
            let first_node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
            let first_record = e.mem.u32(first_node);
            let menu = e.mem.u32(0x011d_96c0);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1350,
                crate::dispatch::tile::set_string(
                    e,
                    crate::word_as(e.mem.u32(menu + 0x90)),
                    crate::word_as(0xfc4_u32),
                    crate::word_as(first_record),
                    crate::word_as(1_u32)
                )
            );
            let first_node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
            let first_record = e.mem.u32(first_node);
            let menu = e.mem.u32(0x011d_96c0);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1350,
                crate::dispatch::tile::set_string(
                    e,
                    crate::word_as(e.mem.u32(menu + 0x8c)),
                    crate::word_as(0xfcc_u32),
                    crate::word_as(first_record + layout.icon()),
                    crate::word_as(1_u32)
                )
            );
            if !sound_name.is_null() {
                e.with_stack(12, |e, sound| {
                    let instance = typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_3a70,
                        crate::game_update::readers::audio(e)
                    )
                    .into_ret()
                    .u32();
                    let handle = e
                        .call(0x00ad_7550, &args![instance, sound, sound_name, 0x121_u32])
                        .u32();
                    typed_call!(
                        crate::bs_audio::FAMILY,
                        0x00ad_8830,
                        crate::bs_audio::handle::play(
                            e,
                            crate::word_as(handle),
                            crate::word_as(0_u32)
                        )
                    );
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0048_3710,
                        crate::dispatch::refs::nothing_1(e, crate::word_as(sound))
                    );
                });
            }
        } else {
            let mut tail = list;
            loop {
                let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, tail));
                if next == 0 {
                    break;
                }
                tail = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, tail));
            }
            let node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, tail));
            let old_record = e.mem.u32(node);
            let duplicate = typed_call!(
                crate::dispatch::FAMILY,
                0x0040_8b20,
                crate::dispatch::forward::forward_strcmp(
                    e,
                    crate::word_as(old_record),
                    crate::word_as(record)
                )
            )
            .into_ret()
            .i32()
                == 0;
            if duplicate {
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, crate::word_as(record))
                );
            } else if urgent == 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5820,
                    crate::ai::actor_state::list_append(
                        e,
                        crate::word_as(list),
                        crate::word_as(record_pointer)
                    )
                );
            } else {
                let first_node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
                let first_record = e.mem.u32(first_node);
                e.mem.set_f32(first_record + layout.time(), 0.0);
                typed_call!(
                    crate::forms::FAMILY,
                    0x005a_e3d0,
                    crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                        e,
                        crate::word_as(list),
                        crate::word_as(record_pointer)
                    )
                );
            }
        }
    });
    true
}

// Typed from 007756e0
/// `HUDMainMenu::HideMessage`.
pub fn hud_main_menu_hide_message(e: &mut Engine, this: Ptr<HUDMainMenu>) {
    let list = this.addr() + 0x18c;
    if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        return;
    }
    let mut node = list;
    while node != 0 {
        let node_value = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let record = e.mem.u32(node_value);
        if record != 0 {
            let menu = e.mem.u32(0x011d_96c0);
            let tile = e.mem.u32(menu + 0x90);
            let displayed = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11f0,
                crate::dispatch::tile::get_string(
                    e,
                    crate::word_as(tile),
                    crate::word_as(0xfc4_u32)
                )
            )
            .addr();
            if typed_call!(
                crate::dispatch::FAMILY,
                0x0040_8b20,
                crate::dispatch::forward::forward_strcmp(
                    e,
                    crate::word_as(record),
                    crate::word_as(displayed)
                )
            )
            .into_ret()
            .i32()
                == 0
            {
                e.with_stack(4, |e, record_pointer| {
                    e.mem.set_u32(record_pointer.addr(), record);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0090_5330,
                        crate::ai::combat_behavior::remove_list_item_by_pointer(
                            e,
                            crate::word_as(list),
                            crate::word_as(record_pointer)
                        )
                    );
                });
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, crate::word_as(record))
                );
                if !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
                    let first_node =
                        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
                    let first_record = e.mem.u32(first_node);
                    // JIP LN NVSE's G10 at `0x007757B1` (group GA's row): the next record's
                    // sound and icon places.
                    let layout = CornerMessage::at(e, 0x0077_57b1);
                    if e.mem.u8(first_record + layout.sound()) != 0 {
                        let first_node =
                            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
                        let first_record = e.mem.u32(first_node);
                        e.with_stack(12, |e, sound| {
                            let player = e.mem.u32(0x011d_ea3c);
                            typed_call!(
                                crate::ai::FAMILY,
                                0x0093_3270,
                                crate::ai::mobile_object::play_sound_by_editor_name(
                                    e,
                                    crate::word_as(player),
                                    crate::word_as(sound),
                                    crate::word_as(first_record + layout.sound()),
                                    crate::word_as(0_u32),
                                    crate::word_as(0x121_u32),
                                    crate::word_as(0_u32)
                                )
                            );
                            typed_call!(
                                crate::dispatch::FAMILY,
                                0x0048_3710,
                                crate::dispatch::refs::nothing_1(e, crate::word_as(sound))
                            );
                        });
                    }
                    let first_node =
                        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
                    let first_record = e.mem.u32(first_node);
                    let menu = e.mem.u32(0x011d_96c0);
                    let tile = e.mem.u32(menu + 0x90);
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_1350,
                        crate::dispatch::tile::set_string(
                            e,
                            crate::word_as(tile),
                            crate::word_as(0xfc4_u32),
                            crate::word_as(first_record),
                            crate::word_as(1_u32)
                        )
                    );
                    let first_node =
                        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
                    let first_record = e.mem.u32(first_node);
                    let menu = e.mem.u32(0x011d_96c0);
                    let tile = e.mem.u32(menu + 0x8c);
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_1350,
                        crate::dispatch::tile::set_string(
                            e,
                            crate::word_as(tile),
                            crate::word_as(0xfcc_u32),
                            crate::word_as(first_record + layout.icon()),
                            crate::word_as(1_u32)
                        )
                    );
                    let now = typed_call!(
                        crate::scene::FAMILY,
                        0x0082_5c00,
                        crate::scene::frame::word_at_14(e, crate::word_as(this.addr() + 0x224))
                    )
                    .into_ret()
                    .u32();
                    e.mem.set_u32(this.addr() + 0x194, now);
                } else {
                    for offset in [0x90_u32, 0x8c, 0x94] {
                        let start = quiet_f32(e.mem.f32(0x011d_979c));
                        let duration: f32 = quiet_f32(e.global(0x0102_1f44));
                        let menu = e.mem.u32(0x011d_96c0);
                        let tile = e.mem.u32(menu + offset);
                        typed_call!(
                            crate::dispatch::FAMILY,
                            0x00a0_7c60,
                            crate::dispatch::tile_graph::add_fade_control(
                                e,
                                crate::word_as(tile),
                                crate::word_as(0xfa9_u32),
                                crate::word_as(start),
                                crate::word_as(0.0_f32),
                                crate::word_as(duration),
                                crate::word_as(0_u32)
                            )
                        );
                    }
                    e.mem.set_u32(this.addr() + 0x194, 0);
                }
                return;
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 00773e90
/// Displays a status icon and its alpha according to four configured thresholds.
pub fn fn_00773e90(
    e: &mut Engine,
    _this: Ptr<HUDMainMenu>,
    target: Ptr,
    value: f32,
    advance_blink: bool,
) {
    let threshold = |e: &mut Engine, setting| {
        let address = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(setting))
        )
        .into_ret()
        .u32();
        e.mem.f32(address)
    };
    let high = threshold(e, 0x011d_07fc_u32);
    if value >= high {
        hud_trait(e, target.addr(), 0xff4, 2);
        let alpha = e.mem.f32(0x011d_9b04);
        hud_set_float(e, target.addr(), 0xfa9, alpha);
    } else if value >= threshold(e, 0x011d_132c_u32) {
        hud_trait(e, target.addr(), 0xff4, 2);
        hud_trait(e, target.addr(), 0xfa9, 0xff);
    } else if value >= threshold(e, 0x011d_0c84_u32) {
        hud_trait(e, target.addr(), 0xff4, 1);
        hud_trait(e, target.addr(), 0xfa9, 0xff);
    } else if value >= threshold(e, 0x011d_05a4_u32) {
        hud_trait(e, target.addr(), 0xff4, 1);
        hud_trait(e, target.addr(), 0xfa9, 0x7c);
    } else {
        hud_trait(e, target.addr(), 0xff4, 1);
        hud_trait(e, target.addr(), 0xfa9, 0);
    }
    if !advance_blink {
        return;
    }
    let now = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(0x011f_6394_u32))
    )
    .into_ret()
    .u32();
    let elapsed = now.wrapping_sub(e.mem.u32(0x011d_9b00));
    e.mem.set_u32(0x011d_9b00, now);
    let rate: f32 = e.global(0x0101_6248);
    let alpha = e.mem.f32(0x011d_9b04);
    let change = (x87_step(f64::from(elapsed)) * f64::from(rate)).value();
    let next = if e.mem.u8(0x011d_9afc) != 0 {
        (x87_step(f64::from(alpha)) - change).single()
    } else {
        (x87_step(f64::from(alpha)) + change).single()
    };
    e.mem.set_f32(0x011d_9b04, next);
    if next >= to_float(e.global::<f64>(0x0101_e568)) {
        e.mem.set_u8(0x011d_9afc, 1);
    }
    if next <= to_float(e.global::<f64>(0x0102_e430)) {
        e.mem.set_u8(0x011d_9afc, 0);
    }
    let minimum: f32 = e.global(0x0101_e704);
    let maximum: f32 = e.global(0x0102_3cd8);
    typed_call!(
        crate::game_update::FAMILY,
        0x0053_30e0,
        crate::game_update::image_space::clamp(
            e,
            crate::word_as(0x011d_9b04_u32),
            crate::word_as(minimum),
            crate::word_as(maximum)
        )
    );
}

fn radiation_bar_position(e: &mut Engine, amount: f32) -> f32 {
    let limit: f32 = e.global(0x0101_3974);
    let bounded = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(e, crate::word_as(amount), crate::word_as(limit))
    )
    .into_ret()
    .f32();
    // 0077433f and 007743b9 call 00404010(bounded, 0.0).
    let bounded = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, crate::word_as(bounded), crate::word_as(0.0_f32))
    )
    .into_ret()
    .f32();
    let low: f32 = e.global(0x0101_e580);
    let high: f32 = e.global(0x0107_34b4);
    typed_call!(
        crate::scene::FAMILY,
        0x004b_3ab0,
        crate::scene::maths::lerp(
            e,
            crate::word_as(low),
            crate::word_as(high),
            crate::word_as(0.0_f32),
            crate::word_as(limit),
            crate::word_as(bounded)
        )
    )
    .into_ret()
    .f32()
}

/// Fades `target`'s alpha (trait 0xfa9) to `alpha`, starting from `start_tile`'s alpha. The
/// transition branch starts each of the four tiles from its own alpha (007744c5..0077458c);
/// the fade-out branch starts all four from the first tile's, hud+0x6c (00774721..007747d3).
fn radiation_fade(e: &mut Engine, start_tile: u32, target: u32, alpha: f32) {
    let start = hud_float(e, start_tile, 0xfa9);
    let duration: f32 = e.global(0x0101_622c);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7c60,
        crate::dispatch::tile_graph::add_fade_control(
            e,
            crate::word_as(target),
            crate::word_as(0xfa9_u32),
            crate::word_as(start),
            crate::word_as(alpha),
            crate::word_as(duration),
            crate::word_as(0_u32)
        )
    );
}

// Typed from 00774090, read against fnv_decomp
/// `HUDMainMenu::UpdateRadiationMeter`: moves and fades the radiation gauge during and after a
/// radiation event.
pub fn hud_main_menu_update_radiation_meter(e: &mut Engine, _this: Ptr<HUDMainMenu>) {
    let meter = hud_tile(e, 0x13);
    let expiry = hud_float(e, meter, 0x100a);
    let now = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(0x011f_6394_u32))
    )
    .into_ret()
    .u32();
    let pending = f64::from(now) < f64::from(expiry);
    let status = typed_call!(
        crate::forms::FAMILY,
        0x0050_98e0,
        crate::forms::methods::tesfurniture_get_offset(e, crate::word_as(0x011e_0e80_u32))
    )
    .into_ret()
    .bool();
    if !status && !pending && e.mem.u32(0x011a_0120) == 4 {
        return;
    }
    let mut transition = false;
    let zero: f64 = e.global(0x0101_2060);
    let mut all_hidden = true;
    for id in 0x11..=0x14 {
        let item = hud_tile(e, id);
        if !typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7fc0,
            crate::dispatch::tile_graph::get_fade_finished(
                e,
                crate::word_as(item),
                crate::word_as(0xfa9_u32)
            )
        )
        .into_ret()
        .bool()
            || f64::from(hud_float(e, item, 0xfa9)) != zero
        {
            all_hidden = false;
            break;
        }
    }
    if all_hidden {
        e.mem.set_u32(0x011a_0120, 4);
    }
    let state = e.mem.u32(0x011a_0120);
    if (state == 4 || state == 2) && (status || pending) {
        e.mem.set_u32(0x011a_0120, 8);
        transition = true;
    }
    let meter = hud_tile(e, 0x13);
    let marked = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(meter), crate::word_as(0x100b_u32))
    )
    .into_ret()
    .bool();
    let pending_gauge = marked || pending;
    let mut difference = 0.0_f32;
    let mut actual_position = 0.0_f32;
    let mut difference_position = 0.0_f32;
    if status || pending || transition {
        let player = e.mem.u32(0x011d_ea3c);
        let raw = e.vcall(player + 0xa4, 8, &args![0x36_u32]).i32() as f32;
        let mut display_text = false;
        if status || transition || pending_gauge {
            display_text = true;
            let meter = hud_tile(e, 0x13);
            difference = hud_float(e, meter, 0x1009);
            difference_position =
                radiation_bar_position(e, to_float(f64::from(raw) - f64::from(difference)));
        }
        if (pending && transition) || pending_gauge || status {
            display_text = true;
            actual_position = radiation_bar_position(e, raw);
        }
        if display_text {
            let amount = x87_to_int(e, f64::from(difference));
            let text_number = typed_call!(
                crate::forms::FAMILY,
                0x0064_7b70,
                crate::forms::methods::object_get_3(
                    e,
                    crate::word_as(1_u32),
                    crate::word_as(amount)
                )
            )
            .into_ret()
            .u32();
            e.call(
                0x0040_6d00,
                &args![0x011d_9b08_u32, 0x104_u32, 0x0107_34b0_u32, text_number],
            );
            let meter = hud_tile(e, 0x13);
            hud_set_text(e, meter, 0x011d_9b08);
        }
    }
    let upper: f32 = e.global(0x0107_34b4);
    if transition {
        e.mem.set_u32(0x011a_0120, 8);
        let selected = if status {
            actual_position
        } else {
            difference_position
        };
        let limited = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(e, crate::word_as(selected), crate::word_as(upper))
        )
        .into_ret()
        .f32();
        let target = hud_tile(e, 0x12);
        hud_set_float(e, target, 0xfa1, limited);
        let indicator = hud_tile(e, 0x3d);
        hud_trait(e, indicator, 0xfa3, 1);
        let alpha: f32 = e.global(0x011d_979c);
        for id in 0x11..=0x14 {
            let target = hud_tile(e, id);
            radiation_fade(e, target, target, alpha);
        }
    } else if status {
        let limited = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(
                e,
                crate::word_as(actual_position),
                crate::word_as(upper)
            )
        )
        .into_ret()
        .f32();
        let target = hud_tile(e, 0x12);
        hud_set_float(e, target, 0xfa1, limited);
    }
    if pending_gauge {
        let meter = hud_tile(e, 0x13);
        hud_trait(e, meter, 0x100b, 0);
        let limited = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(
                e,
                crate::word_as(actual_position),
                crate::word_as(upper)
            )
        )
        .into_ret()
        .f32();
        let gauge = hud_tile(e, 0x12);
        hud_set_float(e, gauge, 0x1004, limited);
        let fifty: f32 = e.global(0x0101_b268);
        let limited_amount = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(e, crate::word_as(fifty), crate::word_as(difference))
        )
        .into_ret()
        .f32();
        let start_time: f32 = e.global(0x0101_6088);
        let end_time: f32 = e.global(0x0101_7718);
        let duration = typed_call!(
            crate::scene::FAMILY,
            0x004b_3ab0,
            crate::scene::maths::lerp(
                e,
                crate::word_as(start_time),
                crate::word_as(end_time),
                crate::word_as(0.0_f32),
                crate::word_as(fifty),
                crate::word_as(limited_amount)
            )
        )
        .into_ret()
        .f32();
        let gauge = hud_tile(e, 0x12);
        let start = hud_float(e, gauge, 0xfa1);
        let position = hud_float(e, gauge, 0x1004);
        let floor: f32 = e.global(0x0101_e580);
        let end = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(e, crate::word_as(position), crate::word_as(floor))
        )
        .into_ret()
        .f32();
        if !status {
            let gauge = hud_tile(e, 0x12);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_7c60,
                crate::dispatch::tile_graph::add_fade_control(
                    e,
                    crate::word_as(gauge),
                    crate::word_as(0xfa1_u32),
                    crate::word_as(start),
                    crate::word_as(end),
                    crate::word_as(duration),
                    crate::word_as(0_u32)
                )
            );
        }
    }
    if !status && !pending {
        e.mem.set_u32(0x011a_0120, 2);
        for id in 0x11..=0x14 {
            let start_tile = hud_tile(e, 0x11);
            let target = hud_tile(e, id);
            radiation_fade(e, start_tile, target, 0.0);
        }
    }
}

fn sneak_alpha(e: &mut Engine) -> f32 {
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(0x011d_9774_u32))
    )
    .into_ret()
    .u32();
    (x87_step(f64::from(e.mem.f32(setting))) * e.global::<f64>(0x0101_e568)).single()
}

fn sneak_set_label(e: &mut Engine, setting: u32) {
    let text = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    let tile = hud_tile(e, 0x18);
    hud_set_text(e, tile, text);
}

// Typed from 007732d0
/// `HUDMainMenu::UpdateSneak`.
pub fn hud_main_menu_update_sneak(e: &mut Engine, _this: Ptr<HUDMainMenu>) {
    e.with_stack(1, |e, combat_detail| {
        e.mem.set_u8(combat_detail.addr(), 0);
        let player = e.mem.u32(0x011d_ea3c);
        let combat = typed_call!(
            crate::ai::FAMILY,
            0x0095_3c50,
            crate::ai::actor_steps::player_in_combat(
                e,
                crate::word_as(player),
                crate::word_as(combat_detail)
            )
        )
        .into_ret()
        .bool();
        let detail = e.mem.u8(combat_detail.addr()) != 0;
        let mut alert_fade = false;
        if combat || detail {
            let tile = hud_tile(e, 0x18);
            hud_trait(e, tile, 0xff4, 2);
            alert_fade = !detail;
            sneak_set_label(e, if detail { 0x011d_4804 } else { 0x011d_4eb8 });
        } else {
            let player = e.mem.u32(0x011d_ea3c);
            if typed_call!(
                crate::interface::FAMILY,
                0x0077_35b0,
                crate::interface::fields::hudmainmenu_read_u8_at_5f8(
                    e,
                    crate::word_as(Ptr::<()>::new(player))
                )
            )
            .into_ret()
            .u8()
                != 0
            {
                let tile = hud_tile(e, 0x18);
                hud_trait(e, tile, 0xff4, 2);
                sneak_set_label(e, 0x011d_4804);
            } else {
                let player = e.mem.u32(0x011d_ea3c);
                let detected = typed_call!(
                    crate::ai::FAMILY,
                    0x0097_3710,
                    crate::ai::process_lists::highest_notice_value(
                        e,
                        crate::word_as(0x011e_0e80_u32),
                        crate::word_as(player),
                        crate::word_as(0_u32)
                    )
                )
                .into_ret()
                .i32();
                let tile = hud_tile(e, 0x18);
                hud_trait(e, tile, 0xff4, 1);
                if detected <= 0 {
                    sneak_set_label(e, 0x011d_27b4);
                } else {
                    let player = e.mem.u32(0x011d_ea3c);
                    if typed_call!(
                        crate::interface::FAMILY,
                        0x0077_35b0,
                        crate::interface::fields::hudmainmenu_read_u8_at_5f8(
                            e,
                            crate::word_as(Ptr::<()>::new(player))
                        )
                    )
                    .into_ret()
                    .u8()
                        == 0
                    {
                        sneak_set_label(e, 0x011d_2490);
                    }
                }
            }
        }
        let tile = hud_tile(e, 0x18);
        if alert_fade
            && !typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1230,
                crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(0x1004_u32))
            )
            .into_ret()
            .bool()
        {
            let alpha = sneak_alpha(e);
            let duration: f32 = e.global(0x0101_6248);
            let tile = hud_tile(e, 0x18);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_7c60,
                crate::dispatch::tile_graph::add_fade_control(
                    e,
                    crate::word_as(tile),
                    crate::word_as(0xfa9_u32),
                    crate::word_as(0.0_f32),
                    crate::word_as(alpha),
                    crate::word_as(duration),
                    crate::word_as(2_u32)
                )
            );
        } else {
            let fade_type = if alert_fade {
                -1
            } else {
                let tile = hud_tile(e, 0x18);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_8070,
                    crate::dispatch::tile_graph::get_fade_type(
                        e,
                        crate::word_as(tile),
                        crate::word_as(0xfa9_u32)
                    )
                )
                .into_ret()
                .i32()
            };
            let needs_fade = if !alert_fade && fade_type == 2 {
                true
            } else {
                let tile = hud_tile(e, 0x18);
                if !typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_7fc0,
                    crate::dispatch::tile_graph::get_fade_finished(
                        e,
                        crate::word_as(tile),
                        crate::word_as(0xfa9_u32)
                    )
                )
                .into_ret()
                .bool()
                {
                    false
                } else {
                    let tile = hud_tile(e, 0x18);
                    let current = hud_float(e, tile, 0xfa9);
                    let alpha = sneak_alpha(e);
                    current != alpha
                }
            };
            if needs_fade {
                let alpha = sneak_alpha(e);
                let duration: f32 = e.global(0x0101_6248);
                let tile = hud_tile(e, 0x18);
                let current = hud_float(e, tile, 0xfa9);
                let tile = hud_tile(e, 0x18);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_7c60,
                    crate::dispatch::tile_graph::add_fade_control(
                        e,
                        crate::word_as(tile),
                        crate::word_as(0xfa9_u32),
                        crate::word_as(current),
                        crate::word_as(alpha),
                        crate::word_as(duration),
                        crate::word_as(0_u32)
                    )
                );
            }
        }
        let tile = hud_tile(e, 0x18);
        hud_trait(e, tile, 0x1004, u32::from(alert_fade));
    });
}

fn inventory_count_for(e: &mut Engine, player: u32, item: u32) -> i32 {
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
    typed_call!(
        crate::dispatch::FAMILY,
        0x004c_8f30,
        crate::dispatch::refs::item_count(e, crate::word_as(changes), crate::word_as(item))
    )
    .into_ret()
    .i32()
}

// Typed from 007721c0
/// Refreshes the equipped weapon's ammunition and condition indicators.
pub fn fn_007721c0(e: &mut Engine, this: Ptr<HUDMainMenu>) {
    let player = e.mem.u32(0x011d_ea3c);
    if player == 0 {
        return;
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
    if process == 0 {
        return;
    }
    let alpha_setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(0x011d_9774_u32))
    )
    .into_ret()
    .u32();
    let alpha =
        (x87_step(f64::from(e.mem.f32(alpha_setting))) * e.global::<f64>(0x0101_e568)).single();
    let player = e.mem.u32(0x011d_ea3c);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
    let item_change = e.vcall(process, 0x148, &args![]).u32();
    if e.mem.u32(0x011d_9ae8) & 1 == 0 {
        let flags = e.mem.u32(0x011d_9ae8);
        e.mem.set_u32(0x011d_9ae8, flags | 1);
        e.mem.set_f32(0x011d_9ae4, alpha);
    }
    e.call(
        0x0040_6d00,
        &args![0x011d_99e0_u32, 0x104_u32, 0x0101_9f08_u32, 0x0101_1584_u32],
    );
    let ammo_label = e.mem.u32(this.addr() + 0x15c);
    hud_set_text(e, ammo_label, 0x011d_99e0);
    if item_change == 0 {
        let sentinel: f32 = e.global(0x0102_efc4);
        for address in [0x011a_011c_u32, 0x011a_0118, 0x011a_0110] {
            e.mem.set_f32(address, sentinel);
        }
        e.mem.set_u32(0x011d_98d4, 0);
        for address in [
            hud_tile(e, 0x0c),
            e.mem.u32(this.addr() + 0x50),
            e.mem.u32(this.addr() + 0x54),
            hud_tile(e, 0x09),
            e.mem.u32(this.addr() + 0x180),
        ] {
            hud_trait(e, address, 0xfa3, 0);
        }
        return;
    }
    let weapon = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item_change));
    let mut loaded = 0.0_f32;
    let mut reserve = 0.0_f32;
    let form_type = typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6390,
        crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(weapon))
    )
    .into_ret()
    .i32();
    if (10..=13).contains(&form_type) {
        loaded = typed_call!(
            crate::game_update::FAMILY,
            0x0052_4b60,
            crate::game_update::readers::ammo_per_shot(e, crate::word_as(weapon))
        )
        .into_ret()
        .u8() as f32;
        let player = e.mem.u32(0x011d_ea3c);
        let total = inventory_count_for(e, player, weapon);
        reserve = to_float(f64::from(total) - f64::from(loaded));
    } else {
        let player = e.mem.u32(0x011d_ea3c);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
        let acquired = e.vcall(process, 0x14c, &args![]).u32();
        let mut converted = 0;
        if acquired != 0 {
            let acquired_form =
                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, acquired));
            if acquired_form != 0 {
                let acquired_form =
                    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, acquired));
                converted = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_43fb,
                    crate::crt::rtti::rt_dyn_cast(
                        e,
                        crate::word_as(acquired_form),
                        crate::word_as(0_u32),
                        crate::word_as(0x0118_3108_u32),
                        crate::word_as(0x0118_40c4_u32),
                        crate::word_as(0_u32)
                    )
                )
                .into_ret()
                .u32();
            }
        }
        if converted != 0 {
            let attachment = typed_call!(
                crate::interface::FAMILY,
                0x0077_2820,
                crate::interface::methods::hudmainmenu_get_offset(
                    e,
                    crate::word_as(Ptr::<()>::new(converted))
                )
            )
            .addr();
            let name = if attachment == 0 {
                0x0101_1584
            } else {
                attachment
            };
            e.call(
                0x0040_6d00,
                &args![0x011d_98d8_u32, 0x104_u32, 0x0101_9f08_u32, name],
            );
            let ammo_label = e.mem.u32(this.addr() + 0x15c);
            hud_set_text(e, ammo_label, 0x011d_98d8);
            let shifted = e.mem.u8(0x011d_96b8) != 0;
            if attachment == 0 && shifted {
                e.inline_helper()
                    .call(0x0077_f890, &engine_core::args![this, 0x32i32]);
                e.mem.set_u8(0x011d_96b8, 0);
            } else if attachment != 0 && !shifted {
                e.inline_helper()
                    .call(0x0077_f890, &engine_core::args![this, -0x32i32]);
                e.mem.set_u8(0x011d_96b8, 1);
            }
        }
        let modification = e.call(0x004b_da70, &args![item_change, 6_u32]).bool();
        let rate = e
            .inline_helper()
            .call(
                0x0070_9430,
                &engine_core::args![Ptr::<()>::new(weapon), modification],
            )
            .f64();
        let mut subtract_loaded = true;
        if rate > e.global::<f64>(0x0101_2060) {
            let modification = e.call(0x004b_da70, &args![item_change, 2_u32]).u8();
            reserve = typed_call!(
                crate::forms::FAMILY,
                0x004f_e160,
                crate::forms::bgsprojectile::tes_object_weap_get_form_clip_rounds(
                    e,
                    crate::word_as(weapon),
                    crate::word_as(modification)
                )
            )
            .into_ret()
            .i32() as f32;
            subtract_loaded = false;
        }
        let player = e.mem.u32(0x011d_ea3c);
        let ammo = e.call(0x0052_5980, &args![weapon, player]).u32();
        if ammo != 0 && acquired != 0 {
            loaded = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, acquired))
                .into_ret()
                .i32() as f32;
            if subtract_loaded {
                let player = e.mem.u32(0x011d_ea3c);
                let ammo = e.call(0x0052_5980, &args![weapon, player]).u32();
                let player = e.mem.u32(0x011d_ea3c);
                let count = inventory_count_for(e, player, ammo);
                reserve = to_float(f64::from(count) - f64::from(loaded));
            }
        } else if typed_call!(
            crate::forms::FAMILY,
            0x0047_4a80,
            crate::forms::bgsammoform::bgs_ammo_form_is_rock_it_launcher(
                e,
                crate::word_as(weapon + 0xa4)
            )
        )
        .into_ret()
        .bool()
        {
            let player = e.mem.u32(0x011d_ea3c);
            loaded = typed_call!(
                crate::ai::FAMILY,
                0x0096_9040,
                crate::ai::playercharacter_p4::player_character_get_num_rock_it_ammo(
                    e,
                    crate::word_as(player)
                )
            )
            .into_ret()
            .i32() as f32;
            reserve = loaded;
        }
    }
    if typed_call!(
        crate::game_update::FAMILY,
        0x0064_50c0,
        crate::game_update::readers::is_melee(e, crate::word_as(weapon))
    )
    .into_ret()
    .bool()
    {
        let ammo_count_tile = e.mem.u32(this.addr() + 0x58);
        hud_trait(e, ammo_count_tile, 0xfa3, 0);
    } else if loaded != e.mem.f32(0x011a_011c)
        || reserve != e.mem.f32(0x011a_0118)
        || weapon != e.mem.u32(0x011d_98d4)
    {
        let reserve_int = x87_to_int(e, f64::from(reserve));
        let loaded_int = x87_to_int(e, f64::from(loaded));
        e.call(
            0x0040_6d00,
            &args![
                0x011d_97d0_u32,
                0x104_u32,
                0x0107_14ec_u32,
                loaded_int,
                reserve_int
            ],
        );
        let ammo_count_tile = e.mem.u32(this.addr() + 0x58);
        hud_set_text(e, ammo_count_tile, 0x011d_97d0);
        let ammo_count_tile = e.mem.u32(this.addr() + 0x58);
        hud_trait(e, ammo_count_tile, 0xfa3, 1);
        e.mem.set_f32(0x011a_011c, loaded);
        e.mem.set_f32(0x011a_0118, reserve);
    }
    if e.mem.u32(0x011d_98d4) != weapon {
        for offset in [0x4c_u32, 0x50, 0x54, 0x180] {
            let item = e.mem.u32(this.addr() + offset);
            if offset == 0x180 {
                condition_arrows_on_weapon_change(e, item);
            } else {
                hud_trait(e, item, 0xfa3, 1);
            }
        }
        e.mem.set_u32(0x011d_98d4, weapon);
        if e.mem.u8(0x011d_96b8) != 0 {
            e.inline_helper()
                .call(0x0077_f890, &engine_core::args![this, 0x32i32]);
        }
        e.mem.set_u8(0x011d_96b8, 0);
    }
    let _first_health = typed_call!(
        crate::forms::FAMILY,
        0x004b_cdb0,
        crate::forms::component_queries::item_change_get_item_health(
            e,
            crate::word_as(item_change),
            crate::word_as(0_u32)
        )
    )
    .into_ret()
    .f32();
    let condition = typed_call!(
        crate::forms::FAMILY,
        0x004b_cdb0,
        crate::forms::component_queries::item_change_get_item_health(
            e,
            crate::word_as(item_change),
            crate::word_as(1_u32)
        )
    )
    .into_ret()
    .f32();
    let warning_limit: f64 = e.global(0x0104_f2f0);
    if f64::from(condition) < warning_limit {
        typed_call!(
            crate::game_update::FAMILY,
            0x0053_30e0,
            crate::game_update::image_space::clamp(
                e,
                crate::word_as(0x011d_9ae4_u32),
                crate::word_as(0.0_f32),
                crate::word_as(alpha)
            )
        );
        let current_alpha = e.mem.f32(0x011d_9ae4);
        if current_alpha == 0.0 || current_alpha == alpha {
            let old = e.mem.u8(0x011a_0114);
            e.mem.set_u8(0x011a_0114, u8::from(old == 0));
        }
        let change = condition_flash_step(e, alpha);
        let next = if e.mem.u8(0x011a_0114) != 0 {
            (x87_step(f64::from(current_alpha)) - change).single()
        } else {
            (x87_step(f64::from(current_alpha)) + change).single()
        };
        e.mem.set_f32(0x011d_9ae4, next);
    } else {
        e.mem.set_f32(0x011d_9ae4, alpha);
    }
    let condition_tile = e.mem.u32(this.addr() + 0x50);
    let condition_alpha = e.mem.f32(0x011d_9ae4);
    hud_set_float(e, condition_tile, 0xfa9, condition_alpha);
    if condition != e.mem.f32(0x011a_0110) {
        let health = typed_call!(
            crate::forms::FAMILY,
            0x004b_cdb0,
            crate::forms::component_queries::item_change_get_item_health(
                e,
                crate::word_as(item_change),
                crate::word_as(0_u32)
            )
        )
        .into_ret()
        .f32();
        let has_mod = e.call(0x004b_da70, &args![item_change, 10_u32]).u8();
        let maximum = typed_call!(
            crate::forms::FAMILY,
            0x004b_cf00,
            crate::forms::inventory_updates::tes_object_weap_get_form_health(
                e,
                crate::word_as(weapon),
                crate::word_as(has_mod)
            )
        )
        .into_ret()
        .i32() as f32;
        let ratio = to_float(f64::from(health) / f64::from(maximum));
        let ratio = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(e, crate::word_as(0.0_f32), crate::word_as(ratio))
        )
        .into_ret()
        .f32();
        let ratio = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(e, crate::word_as(1.0_f32), crate::word_as(ratio))
        )
        .into_ret()
        .f32();
        let offset = if e.mem.u8(0x011d_96b8) != 0 { -50 } else { 0 };
        let health_tile = e.mem.u32(this.addr() + 0x50);
        typed_call!(
            crate::interface::FAMILY,
            0x0077_48b0,
            crate::interface::hud_main_menu::hud_main_menu_update_meter(
                e,
                crate::word_as(Ptr::<()>::new(health_tile)),
                crate::word_as(ratio),
                crate::word_as(0),
                crate::word_as(0),
                crate::word_as(offset)
            )
        );
        e.mem.set_f32(0x011a_0110, condition);
    }
}

// Typed from 007739f0
/// `HUDMainMenu::UpdateStatusModeUI`.
pub fn hud_main_menu_update_status_mode_ui(
    e: &mut Engine,
    this: Ptr<HUDMainMenu>,
    status_mode: bool,
) {
    let menu = e.mem.u32(0x011d_96c0);
    for (setting, offset) in [
        (0x011d_4d74_u32, 0x17c_u32),
        (0x011d_3e74, 0x178),
        (0x011d_1f08, 0x164),
        (0x011d_37c8, 0x16c),
        (0x011d_246c, 0x168),
    ] {
        let label = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(setting))
        )
        .into_ret()
        .u32();
        let target = e.mem.u32(menu + offset);
        hud_set_text(e, target, label);
    }
    let player = e.mem.u32(0x011d_ea3c);
    let values = if player == 0 { 0 } else { player + 0xa4 };
    let mut destroyed = 0_u8;
    for part in [0x1b_u32, 0x1d, 0x1e, 0x1c, 0x19, 0x1a] {
        let condition = typed_call!(
            crate::forms::FAMILY,
            0x0064_6800,
            crate::forms::component_queries::combat_formulas_get_body_part_condition(
                e,
                crate::word_as(values),
                crate::word_as(part),
                crate::word_as(0_u32)
            )
        )
        .into_ret()
        .f32();
        if condition == 0.0 {
            destroyed = destroyed.wrapping_add(1);
        }
    }
    let condition = if destroyed == 0 {
        0.0
    } else {
        let setting = match destroyed {
            1 => 0x011d_05a4,
            2 => 0x011d_0c84,
            3 => 0x011d_132c,
            _ => 0x011d_07fc,
        };
        let ptr = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(setting))
        )
        .into_ret()
        .u32();
        to_float(f64::from(e.mem.f32(ptr)) + 1.0)
    };
    // GetActorValue takes only the id; the word the exe pushes before it
    // (00773cf2, 00773dc0, 00773dff, 00773e3e) is 00773e90's blink flag.
    let actor_value = |e: &mut Engine, id: u32| e.vcall(values, 8, &args![id]).i32() as f32;
    let radiation = actor_value(e, 0x36);
    let radiation_tile = e.mem.u32(menu + 0x178);
    typed_call!(
        crate::interface::FAMILY,
        0x0077_3e90,
        crate::interface::hud_main_menu::fn_00773e90(
            e,
            crate::word_as(this),
            crate::word_as(Ptr::<()>::new(radiation_tile)),
            crate::word_as(radiation),
            crate::word_as(false)
        )
    );
    let damaged_limb_tile = e.mem.u32(menu + 0x17c);
    typed_call!(
        crate::interface::FAMILY,
        0x0077_3e90,
        crate::interface::hud_main_menu::fn_00773e90(
            e,
            crate::word_as(this),
            crate::word_as(Ptr::<()>::new(damaged_limb_tile)),
            crate::word_as(condition),
            crate::word_as(!status_mode)
        )
    );
    if !status_mode {
        for offset in [0x164_u32, 0x168, 0x16c] {
            let target = e.mem.u32(menu + offset);
            hud_set_float(e, target, 0xfa9, 0.0);
        }
    } else {
        for (offset, id, advance_blink) in [
            (0x164_u32, 0x49_u32, false),
            (0x168, 0x4b, false),
            (0x16c, 0x4a, true),
        ] {
            let value = actor_value(e, id);
            let item = e.mem.u32(menu + offset);
            typed_call!(
                crate::interface::FAMILY,
                0x0077_3e90,
                crate::interface::hud_main_menu::fn_00773e90(
                    e,
                    crate::word_as(this),
                    crate::word_as(Ptr::<()>::new(item)),
                    crate::word_as(value),
                    crate::word_as(advance_blink)
                )
            );
        }
    }
}

/// `SetInfoForRef`'s weapon test at `0x777123` (`MOV ECX,[EBP-0x9C]; CALL 0x47BCF0`: the weapon
/// is playable, its flag byte +0x100 without 0x80). JIP LN NVSE's G80 (group GA's row and
/// handler, a fix row: `WriteRelJump(0x777123, RolloverWeaponHook)`, back at `0x77712E` with the
/// answer in AL) answers the same test and also appends "+" to the name at `0x11D9C48` for a
/// modded weapon: the seam with the weapon and the reference answers in its low byte. One load
/// while JIP's fixes are not in.
fn rollover_weapon_playable(e: &mut Engine, weapon: u32, reference: Ptr) -> bool {
    let jip = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(0x0077_7123, &[weapon, reference.addr()])
    } else {
        None
    };
    match jip {
        Some(answer) => answer & 0xff != 0,
        None => typed_call!(
            crate::forms::FAMILY,
            0x0047_bcf0,
            crate::forms::fields::test_bit_7_at_100(e, crate::word_as(weapon))
        )
        .into_ret()
        .bool(),
    }
}

// Typed from 00775a00
/// `HUDMainMenu::SetInfoForRef`.
// The PC function installs an SEH frame at entry; exception unwinding is not translated.
pub fn hud_main_menu_set_info_for_ref(
    e: &mut Engine,
    mut reference: Ptr,
    _unused_2: u32,
    refresh: u8,
) -> bool {
    let menu = current_hud(e);
    let player = current_player(e);
    if menu == 0 || player == 0 {
        return false;
    }
    if reference.addr() == player {
        reference = Ptr::new(0);
    }
    if refresh == 0 && reference.addr() == e.mem.u32(menu + 0x1b8) {
        if e.mem.u8(0x011d_96ba) != 0 && e.mem.u8(0x011d_96b9) != 0 {
            set_info_target_string(e);
            let target_tile = hud_field(e, 0xf4);
            hud_trait(e, target_tile, 0xff4, 2);
        } else {
            let reset = if reference.is_null() {
                true
            } else if e.vcall(reference.addr(), 0x100, &args![]).bool() {
                let player = current_player(e);
                !typed_call!(
                    crate::ai::FAMILY,
                    0x008b_c700,
                    crate::ai::actor_p6b::in_combat_with_actor(
                        e,
                        crate::word_as(reference),
                        crate::word_as(player)
                    )
                )
                .into_ret()
                .bool()
            } else {
                false
            };
            if reset {
                if reference.is_null() {
                    set_info_target_string(e);
                    let target_tile = hud_field(e, 0xf4);
                    hud_trait(e, target_tile, 0xff4, 1);
                }
                e.mem.set_u8(0x011d_96bb, 0);
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_8030,
                    crate::cell_refs::tes_p2::fn_00458030(e)
                )
                .into_ret()
                .u32()
                    == 2
                {
                    let target_tile = hud_field(e, 0x120);
                    hud_trait(e, target_tile, 0xfa3, 1);
                }
            }
        }
        return false;
    }

    // The seam at the reference's copy (`0x775B9B`, ADR-0016): JIP LN NVSE's
    // InteractionDisabled hook answers no reference for one the player may not activate. While
    // the hook has no user: one load.
    if e.hook_users(engine_core::extend::Hook::InteractionDisabled) != 0 {
        if let Some(kept) = e.site(0x0077_5b9b, &[reference.addr()]) {
            reference = Ptr::new(kept);
        }
    }
    if reference.is_null() {
        let player = current_player(e);
        typed_call!(
            crate::game_update::FAMILY,
            0x0096_3e00,
            crate::game_update::player_steps::remove_player_action(
                e,
                crate::word_as(player),
                crate::word_as(0xc_u32),
                crate::word_as(0_u32)
            )
        );
        let player = current_player(e);
        typed_call!(
            crate::game_update::FAMILY,
            0x0096_3e00,
            crate::game_update::player_steps::remove_player_action(
                e,
                crate::word_as(player),
                crate::word_as(0xb_u32),
                crate::word_as(0_u32)
            )
        );
        let menu = current_hud(e);
        e.mem.set_u32(menu + 0x1b8, 0);
        return clear_info_target_tiles(e);
    }

    let actor = e.vcall(reference.addr(), 0x100, &args![]).bool();
    let terminal_base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    let terminal = typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    )
    .into_ret()
    .u32()
        == 0x17;
    if reference.addr() == e.mem.u32(current_hud(e) + 0x1b8) {
        let player = current_player(e);
        typed_call!(
            crate::game_update::FAMILY,
            0x0096_3e00,
            crate::game_update::player_steps::remove_player_action(
                e,
                crate::word_as(player),
                crate::word_as(0xc_u32),
                crate::word_as(0_u32)
            )
        );
        let player = current_player(e);
        typed_call!(
            crate::game_update::FAMILY,
            0x0096_3e00,
            crate::game_update::player_steps::remove_player_action(
                e,
                crate::word_as(player),
                crate::word_as(0xb_u32),
                crate::word_as(0_u32)
            )
        );
    } else if actor {
        let player = current_player(e);
        if typed_call!(
            crate::game_update::FAMILY,
            0x0049_97b0,
            crate::game_update::readers::is_walking(e, crate::word_as(player))
        )
        .into_ret()
        .bool()
        {
            if !typed_call!(
                crate::ai::FAMILY,
                0x0056_6950,
                crate::ai::movement::is_player_teammate(e, crate::word_as(reference))
            )
            .into_ret()
            .bool()
            {
                set_info_player_action(e, 0xc);
            }
        } else {
            let player = current_player(e);
            typed_call!(
                crate::game_update::FAMILY,
                0x0096_3e00,
                crate::game_update::player_steps::remove_player_action(
                    e,
                    crate::word_as(player),
                    crate::word_as(0xc_u32),
                    crate::word_as(0_u32)
                )
            );
            let player = current_player(e);
            typed_call!(
                crate::game_update::FAMILY,
                0x0096_3e00,
                crate::game_update::player_steps::remove_player_action(
                    e,
                    crate::word_as(player),
                    crate::word_as(0xb_u32),
                    crate::word_as(0_u32)
                )
            );
        }
    } else {
        let lock = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9160,
            crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(reference))
        )
        .into_ret()
        .u32();
        if terminal {
            if !engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_1ae0,
                crate::forms::terminal::is_unlocked(
                    e,
                    crate::word_as(terminal_base),
                    crate::word_as(reference)
                )
            ) {
                let owner = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7790,
                    crate::cell_refs::refr_ownership::owner(e, crate::word_as(reference))
                )
                .into_ret()
                .u32();
                if owner != 0 {
                    set_info_player_action(e, 0xb);
                }
            }
        } else {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            let form_type = typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
            )
            .into_ret()
            .u32();
            if form_type == 0x1b {
                let owner = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7790,
                    crate::cell_refs::refr_ownership::owner(e, crate::word_as(reference))
                )
                .into_ret()
                .u32();
                if owner != 0 {
                    if typed_call!(
                        crate::forms::FAMILY,
                        0x0057_5590,
                        crate::forms::unplaced_a_005::inventory::ref_visible_stack_count_minus_one(
                            e,
                            crate::word_as(reference),
                            crate::word_as(0_u32),
                            crate::word_as(1_u32)
                        )
                    )
                    .into_ret()
                    .i32()
                        > 0
                        && lock != 0
                        && typed_call!(
                            crate::forms::FAMILY,
                            0x0050_21a0,
                            crate::forms::unplaced_a_004::flag_bit_0_at_8(e, crate::word_as(lock))
                        )
                        .into_ret()
                        .bool()
                        && (e.mem.u32(lock + 4) == 0 || {
                            let key = e.mem.u32(lock + 4);
                            let player = current_player(e);
                            typed_call!(
                                crate::ai::FAMILY,
                                0x0057_5610,
                                crate::ai::actor_core::item_count_in_container(
                                    e,
                                    crate::word_as(player),
                                    crate::word_as(key)
                                )
                            )
                            .into_ret()
                            .i32()
                                < 1
                        })
                    {
                        set_info_player_action(e, 0xb);
                    }
                } else {
                    set_info_locked_owner_action(e, reference, lock);
                }
            } else {
                set_info_locked_owner_action(e, reference, lock);
            }
        }
    }
    if refresh == 0 {
        let menu = current_hud(e);
        e.mem.set_u32(menu + 0x1b8, reference.addr());
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_7ba0,
        crate::forms::fields::test_bit_23_at_8(e, crate::word_as(reference))
    )
    .into_ret()
    .bool()
        && !actor
    {
        return clear_info_target_tiles(e);
    }
    // Seam (JohnnyGuitar's `HandleCrosshairEvent`, `WriteRelCall(0x776010, ..)` over the target
    // type): words the reference (0 for none); no answer read. Asked only while JG's events are in.
    if e.jg_events() {
        e.site(0x0077_6010, &[reference.addr()]);
    }
    let target_type = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_9280,
        crate::cell_refs::refr_queries::tes_object_refr_get_target_type(
            e,
            crate::word_as(reference)
        )
    );
    if target_type == 3 || target_type == 5 {
        let marker_found = e.with_stack(0x20, |e, marker| {
            e.mem.set_u32(marker.addr(), 0);
            typed_call!(
                crate::forms::FAMILY,
                0x0050_9890,
                crate::forms::methods::tesfurniture_initialize_offset(
                    e,
                    crate::word_as(marker.addr() + 4),
                    crate::word_as(0xff_u32)
                )
            );
            let player = current_player(e);
            // 00776044: slot 0x1f4 takes no stack words; the five pushed words
            // are the rest of `005686b0` (RET 0x18).
            let location = e.vcall(player, 0x1f4, &args![]).u32();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_86b0,
                crate::cell_refs::object_refr_p2::tes_object_refr_get_closest_free_marker(
                    e,
                    crate::word_as(reference),
                    crate::word_as(location),
                    crate::word_as(1_u32),
                    crate::word_as(1_u32),
                    crate::word_as(marker.addr() + 4),
                    crate::word_as(marker),
                    crate::word_as(1_u32)
                )
            )
            .into_ret()
            .bool()
        });
        if !marker_found {
            return false;
        }
    }

    let player = current_player(e);
    let perceived = if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_7090,
        crate::ai::playercharacter_p3::player_character_is_actor_perceived(
            e,
            crate::word_as(player),
            crate::word_as(reference)
        )
    )
    .addr()
        != 0
    {
        let player = current_player(e);
        let perception = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_7090,
            crate::ai::playercharacter_p3::player_character_is_actor_perceived(
                e,
                crate::word_as(player),
                crate::word_as(reference)
            )
        )
        .addr();
        e.mem.u8(perception + 4) != 0
    } else {
        false
    };
    if target_type == 0 && !perceived {
        set_info_target_prompt(e, 1, 0x1004);
    } else if !typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_9690,
        crate::cell_refs::scene_effects::owned_object_check(e, crate::word_as(reference))
    )
    .into_ret()
    .bool()
        || (actor
            && typed_call!(
                crate::ai::FAMILY,
                0x0056_6950,
                crate::ai::movement::is_player_teammate(e, crate::word_as(reference))
            )
            .into_ret()
            .bool())
    {
        if !perceived {
            if !actor
                || !typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0049_3bb0,
                    crate::ai_queries::queries::byte_at_104(e, crate::word_as(reference))
                )
                .into_ret()
                .bool()
            {
                set_info_target_prompt(e, 1, 0x1005);
            } else {
                set_info_target_prompt(e, 1, 0x1004);
            }
        } else {
            set_info_target_prompt(e, 2, 0x1004);
        }
    } else {
        set_info_target_prompt(e, 2, 0x1005);
    }

    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    let form_type = typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    )
    .into_ret()
    .u32();
    let mut display_mask = 0_u32;
    let mut _armor_form = 0_u32;
    let mut weapon_form = 0_u32;
    let mut ammo_form = 0_u32;
    match form_type {
        0x15 | 0x16 | 0x17 | 0x1b | 0x1c | 0x27 | 0x2a | 0x2b => {}
        0x18 => {
            _armor_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            display_mask |= 0xfc;
        }
        0x1e => {
            set_info_target_prompt(e, 1, 0x1004);
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            if !typed_call!(
                crate::forms::FAMILY,
                0x0046_f070,
                crate::forms::fields::tesdatahandler_test_bit_1_at_a8(e, crate::word_as(form))
            )
            .into_ret()
            .bool()
            {
                return true;
            }
            display_mask |= 0xfc;
        }
        0x20 | 0x21 | 0x25 => return set_info_unsupported_form(e),
        0x28 => {
            weapon_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            if typed_call!(
                crate::forms::FAMILY,
                0x0047_bcf0,
                crate::forms::fields::test_bit_7_at_100(e, crate::word_as(weapon_form))
            )
            .into_ret()
            .bool()
            {
                display_mask |= 0xfc;
            }
        }
        0x29 => {
            ammo_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            if typed_call!(
                crate::forms::FAMILY,
                0x004c_94d0,
                crate::forms::fields::inventorychanges_test_bit_1_at_ac(
                    e,
                    crate::word_as(ammo_form)
                )
            )
            .into_ret()
            .bool()
            {
                display_mask |= 0xfc;
            }
        }
        0x33 => {
            let nested = typed_call!(
                crate::dispatch::FAMILY,
                0x009d_9f00,
                crate::dispatch::lifecycle::get_field_144(e, crate::word_as(reference))
            )
            .into_ret()
            .u32();
            let mut inspect_direct_form = nested == 0;
            if nested != 0 {
                let nested = typed_call!(
                    crate::dispatch::FAMILY,
                    0x009d_9f00,
                    crate::dispatch::lifecycle::get_field_144(e, crate::word_as(reference))
                )
                .into_ret()
                .u32();
                let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, nested));
                inspect_direct_form = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_1170,
                    crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
                )
                .into_ret()
                .u32()
                    == 0x1f;
            }
            if inspect_direct_form {
                if typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_1170,
                    crate::dispatch::form_words::byte_at_4(e, crate::word_as(reference))
                )
                .into_ret()
                .u32()
                    == 0x3d
                {
                    return set_info_unsupported_form(e);
                }
                display_mask |= 0xfc;
            }
        }
        0x1f | 0x23 | 0x2f | 0x67 => display_mask |= 0xfc,
        _ => {
            let target_tile = hud_field(e, 0xf4);
            hud_trait(e, target_tile, 0xff4, 1);
        }
    }

    let teleport = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8e50,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
            e,
            crate::word_as(reference)
        )
    )
    .into_ret()
    .u32();
    let lock = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9160,
        crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(reference))
    )
    .into_ret()
    .u32();
    let _lock_base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    let _second_base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    let can_ignore_lock = if form_type == 0x1c {
        let player = current_player(e);
        e.call(0x0051_8f00, &args![reference, player, 0_u32, 1_u32])
            .bool()
    } else if form_type == 0x1b {
        if lock == 0
            || !typed_call!(
                crate::forms::FAMILY,
                0x0050_21a0,
                crate::forms::unplaced_a_004::flag_bit_0_at_8(e, crate::word_as(lock))
            )
            .into_ret()
            .bool()
        {
            true
        } else if e.mem.u32(lock + 4) != 0 {
            let key = e.mem.u32(lock + 4);
            e.with_stack(4, |e, found| {
                e.mem.set_u32(found.addr(), 0);
                let player = current_player(e);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0089_1db0,
                    crate::ai::actor_p3::actor_has_objects(
                        e,
                        crate::word_as(player),
                        crate::word_as(key),
                        crate::word_as(0_u32),
                        crate::word_as(1_u32),
                        crate::word_as(0_u32),
                        crate::word_as(found)
                    )
                )
                .into_ret()
                .bool()
            })
        } else {
            false
        }
    } else {
        true
    };
    let terminal_level = if terminal {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_11a0,
            crate::forms::terminal::hack_lock_level(
                e,
                crate::word_as(terminal_base),
                crate::word_as(reference)
            )
        )
    } else {
        0
    };
    let player = current_player(e);
    let first_access = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_6c60,
        crate::ai::playercharacter_p3::player_character_get_terminal_access(
            e,
            crate::word_as(player),
            crate::word_as(reference)
        )
    );
    let access = if first_access == 2 {
        true
    } else {
        let player = current_player(e);
        let second_access = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_6c60,
            crate::ai::playercharacter_p3::player_character_get_terminal_access(
                e,
                crate::word_as(player),
                crate::word_as(reference)
            )
        );
        if second_access == 3 {
            true
        } else {
            let player = current_player(e);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_6c60,
                crate::ai::playercharacter_p3::player_character_get_terminal_access(
                    e,
                    crate::word_as(player),
                    crate::word_as(reference)
                )
            ) == 4
        }
    };
    let hide_lock = (!terminal || !access)
        && !typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_b460,
            crate::cell_refs::reference_queries::tesobjectrefr_test_argument(
                e,
                crate::word_as(reference)
            )
        )
        .into_ret()
        .bool()
        && (lock == 0
            || !typed_call!(
                crate::forms::FAMILY,
                0x0050_21a0,
                crate::forms::unplaced_a_004::flag_bit_0_at_8(e, crate::word_as(lock))
            )
            .into_ret()
            .bool());
    if hide_lock {
        let lock_tile = hud_field(e, 0xac);
        hud_trait(e, lock_tile, 0xfa9, 0);
    } else {
        let raw_level = if terminal {
            terminal_level
        } else {
            let numeric = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_91b0,
                crate::cell_refs::operations::tes_object_refr_get_lock_level(
                    e,
                    crate::word_as(reference)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::extra_data::FAMILY,
                0x0043_0b40,
                crate::extra_data::objects::lock_bracket(e, crate::word_as(numeric))
            )
            .into_ret()
            .u32()
        };
        let clamped = typed_call!(
            crate::forms::FAMILY,
            0x0064_7b70,
            crate::forms::methods::object_get_3(
                e,
                crate::word_as(raw_level),
                crate::word_as(0_u32)
            )
        )
        .into_ret()
        .u32();
        let level = typed_call!(
            crate::forms::FAMILY,
            0x004a_8f20,
            crate::forms::methods::object_get_2(e, crate::word_as(clamped), crate::word_as(5_u32))
        )
        .into_ret()
        .u32();
        let has_key = if lock != 0 && e.mem.u32(lock + 4) != 0 {
            let key = e.mem.u32(lock + 4);
            e.with_stack(4, |e, found| {
                e.mem.set_u32(found.addr(), 0);
                let player = current_player(e);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0089_1db0,
                    crate::ai::actor_p3::actor_has_objects(
                        e,
                        crate::word_as(player),
                        crate::word_as(key),
                        crate::word_as(0_u32),
                        crate::word_as(1_u32),
                        crate::word_as(0_u32),
                        crate::word_as(found)
                    )
                )
                .into_ret()
                .bool()
            })
        } else {
            false
        };
        if lock != 0
            && typed_call!(
                crate::extra_data::FAMILY,
                0x0043_0ae0,
                crate::extra_data::objects::lock_is_broken(e, crate::word_as(lock))
            )
            .into_ret()
            .bool()
        {
            set_info_lock_text_alpha(e, 0x011d_2f28);
        } else if typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_b460,
            crate::cell_refs::reference_queries::tesobjectrefr_test_argument(
                e,
                crate::word_as(reference)
            )
        )
        .into_ret()
        .bool()
        {
            set_info_lock_text_alpha(e, 0x011d_44d4);
        } else {
            let lock_form = form_type == 0x1b || form_type == 0x1c;
            if (lock_form && (!can_ignore_lock || has_key)) || form_type == 0x17 {
                if has_key {
                    let key_text = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3df0,
                        crate::game_update::readers::setting_string(
                            e,
                            crate::word_as(0x011d_3be0_u32)
                        )
                    )
                    .into_ret()
                    .u32();
                    let lock_text = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3df0,
                        crate::game_update::readers::setting_string(
                            e,
                            crate::word_as(0x011d_2454_u32)
                        )
                    )
                    .into_ret()
                    .u32();
                    e.call(
                        0x0040_6d00,
                        &args![
                            0x011d_9d50_u32,
                            0x104_u32,
                            0x0107_34ec_u32,
                            lock_text,
                            key_text
                        ],
                    );
                } else if level == 5 {
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d30,
                        crate::crt::game_wrappers::strcpy_s(
                            e,
                            crate::word_as(0x011d_9d50_u32),
                            crate::word_as(0x104_u32),
                            crate::word_as(0x0106_3e28_u32)
                        )
                    );
                    let setting = e.mem.u32(0x0118_4a98 + level * 4);
                    let name = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3df0,
                        crate::game_update::readers::setting_string(e, crate::word_as(setting))
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d50,
                        crate::crt::game_wrappers::strcat_s(
                            e,
                            crate::word_as(0x011d_9d50_u32),
                            crate::word_as(0x104_u32),
                            crate::word_as(name)
                        )
                    );
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d50,
                        crate::crt::game_wrappers::strcat_s(
                            e,
                            crate::word_as(0x011d_9d50_u32),
                            crate::word_as(0x104_u32),
                            crate::word_as(0x0106_3e18_u32)
                        )
                    );
                } else {
                    let setting = e.mem.u32(0x0118_4a98 + level * 4);
                    let name = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3df0,
                        crate::game_update::readers::setting_string(e, crate::word_as(setting))
                    )
                    .into_ret()
                    .u32();
                    let lock_text = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3df0,
                        crate::game_update::readers::setting_string(
                            e,
                            crate::word_as(0x011d_2454_u32)
                        )
                    )
                    .into_ret()
                    .u32();
                    e.call(
                        0x0040_6d00,
                        &args![0x011d_9d50_u32, 0x104_u32, 0x0107_34ec_u32, lock_text, name],
                    );
                }
                let lock_tile = hud_field(e, 0xac);
                hud_set_text(e, lock_tile, 0x011d_9d50);
                set_info_lock_alpha(e);
            } else {
                let lock_tile = hud_field(e, 0xac);
                hud_trait(e, lock_tile, 0xfa9, 0);
            }
        }
    }

    let extra = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    )
    .into_ret()
    .u32();
    let ash_pile = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_e310,
        crate::extra_data::links::ash_pile_ref(e, crate::word_as(extra))
    )
    .into_ret()
    .u32();
    let empty_ash_pile = ash_pile != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d310,
            crate::cell_refs::script::has_container(e, crate::word_as(ash_pile))
        )
        .into_ret()
        .u32()
            != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x0057_5590,
            crate::forms::unplaced_a_005::inventory::ref_visible_stack_count_minus_one(
                e,
                crate::word_as(ash_pile),
                crate::word_as(0_u32),
                crate::word_as(0_u32)
            )
        )
        .into_ret()
        .i32()
            < 1;
    let extra = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    )
    .into_ret()
    .u32();
    let blocked = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_df00,
        crate::extra_data::links::first_dropped_of_type_28(e, crate::word_as(extra))
    )
    .into_ret()
    .u32()
        != 0;
    let empty_container = !blocked
        && ((typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d310,
            crate::cell_refs::script::has_container(e, crate::word_as(reference))
        )
        .into_ret()
        .u32()
            != 0
            && typed_call!(
                crate::forms::FAMILY,
                0x0057_5590,
                crate::forms::unplaced_a_005::inventory::ref_visible_stack_count_minus_one(
                    e,
                    crate::word_as(reference),
                    crate::word_as(0_u32),
                    crate::word_as(0_u32)
                )
            )
            .into_ret()
            .i32()
                < 1)
            || empty_ash_pile)
        && (!actor || e.vcall(reference.addr(), 0x22c, &args![1_u32]).bool());
    if empty_container {
        set_info_tile_alpha(e, 0xb0);
    } else {
        let container_tile = hud_field(e, 0xb0);
        hud_trait(e, container_tile, 0xfa9, 0);
    }

    let player = current_player(e);
    let heading = e.vcall(player, 0x2bc, &args![0_u32]).f64();
    let degrees_per_radian: f64 = e.global(0x0102_f248);
    let _player_heading = quiet_f32((x87_step(heading) * degrees_per_radian).single());
    let mut _target_heading = 0.0_f32;
    if hud_field(e, 0x21c) != 0 {
        let target = hud_field(e, 0x21c);
        let location = e.vcall(target, 0x1f4, &args![]).u32();
        let player = current_player(e);
        let player_location = e.vcall(player, 0x1f4, &args![]).u32();
        _target_heading = quiet_f32(to_float(
            typed_call!(
                crate::interface::FAMILY,
                0x0077_2840,
                crate::interface::hud_main_menu::hud_main_menu_heading_between_locations(
                    e,
                    crate::word_as(player_location),
                    crate::word_as(location)
                )
            )
            .into_ret()
            .f64(),
        ));
    }
    let highlighted_target = if hud_field(e, 0x21c) == 0 {
        false
    } else {
        let target = hud_field(e, 0x21c);
        !e.vcall(target, 0x22c, &args![0_u32]).bool()
            && {
                let target = hud_field(e, 0x21c);
                !typed_call!(
                    crate::forms::FAMILY,
                    0x0047_7ba0,
                    crate::forms::fields::test_bit_23_at_8(e, crate::word_as(target))
                )
                .into_ret()
                .bool()
            }
            && e.mem.u8(0x011d_96c5) != 0
            && hud_field(e, 0x21c) == reference.addr()
    };
    if e.vcall(reference.addr(), 0x224, &args![]).bool() {
        let nested = typed_call!(
            crate::dispatch::FAMILY,
            0x009d_9f00,
            crate::dispatch::lifecycle::get_field_144(e, crate::word_as(reference))
        )
        .into_ret()
        .u32();
        if nested != 0 {
            let nested = typed_call!(
                crate::dispatch::FAMILY,
                0x009d_9f00,
                crate::dispatch::lifecycle::get_field_144(e, crate::word_as(reference))
            )
            .into_ret()
            .u32();
            let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, nested));
            let name = typed_call!(
                crate::forms::FAMILY,
                0x0048_2720,
                crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(form))
            )
            .addr();
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(0x011d_9c48_u32),
                    crate::word_as(0x104_u32),
                    crate::word_as(name)
                )
            );
        } else {
            let direct = crosshair_projectile_weapon(e, reference.addr());
            if direct != 0 {
                let mut form = typed_call!(
                    crate::scene::FAMILY,
                    0x0047_6c90,
                    crate::scene::frame::word_at_f8(e, crate::word_as(reference))
                )
                .into_ret()
                .u32();
                if e.call(0x0052_5a90, &args![form, 0_u32]).u32() != 0 {
                    let candidate = e.call(0x0052_5a90, &args![form, 0_u32]).u32();
                    if typed_call!(
                        crate::forms::FAMILY,
                        0x004f_d400,
                        crate::forms::fields::read_u32_at_a0(e, crate::word_as(candidate))
                    )
                    .into_ret()
                    .u32()
                        != 0
                    {
                        let candidate = e.call(0x0052_5a90, &args![form, 0_u32]).u32();
                        form = typed_call!(
                            crate::forms::FAMILY,
                            0x004f_d400,
                            crate::forms::fields::read_u32_at_a0(e, crate::word_as(candidate))
                        )
                        .into_ret()
                        .u32();
                    }
                }
                let name = typed_call!(
                    crate::forms::FAMILY,
                    0x0048_2720,
                    crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(form))
                )
                .addr();
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(0x011d_9c48_u32),
                        crate::word_as(0x104_u32),
                        crate::word_as(name)
                    )
                );
            } else {
                let name = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_d520,
                    crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(reference))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(0x011d_9c48_u32),
                        crate::word_as(0x104_u32),
                        crate::word_as(name)
                    )
                );
            }
        }
    } else {
        let name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(reference))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(0x011d_9c48_u32),
                crate::word_as(0x104_u32),
                crate::word_as(name)
            )
        );
    }
    let player = current_player(e);
    let actors_in_combat = typed_call!(
        crate::ai::FAMILY,
        0x0095_3c20,
        crate::ai::methods::player_character_get_number_actors_in_combat(e, crate::word_as(player))
    )
    .into_ret()
    .i32()
        > 0;
    if e.mem.u8(0x011d_9c48) == 0 {
        let name_tile = hud_field(e, 0xa8);
        hud_set_text(e, name_tile, 0x0102_0770);
    } else if teleport == 0 {
        let actor_name_allowed = if !actor {
            true
        } else {
            let out_of_combat = if reference.addr() != hud_field(e, 0x21c) {
                let player = current_player(e);
                !typed_call!(
                    crate::ai::FAMILY,
                    0x008b_c700,
                    crate::ai::actor_p6b::in_combat_with_actor(
                        e,
                        crate::word_as(reference),
                        crate::word_as(player)
                    )
                )
                .into_ret()
                .bool()
            } else {
                false
            };
            out_of_combat
                || !actors_in_combat
                || e.vcall(reference.addr(), 0x22c, &args![0_u32]).bool()
        };
        if actor_name_allowed && !highlighted_target {
            let extra = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(reference)
                )
            )
            .into_ret()
            .u32();
            let count = low_half(
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8770,
                    crate::extra_data::access::count(e, crate::word_as(extra))
                )
                .into_ret()
                .u32(),
            ) as i16;
            let mut displayed = true;
            if count == 1 {
                if actor {
                    let name_tile = hud_field(e, 0xa8);
                    hud_set_text(e, name_tile, 0x011d_9c48);
                } else if (ammo_form == 0
                    || !typed_call!(
                        crate::forms::FAMILY,
                        0x004c_94d0,
                        crate::forms::fields::inventorychanges_test_bit_1_at_ac(
                            e,
                            crate::word_as(ammo_form)
                        )
                    )
                    .into_ret()
                    .bool())
                    && (weapon_form == 0 || !rollover_weapon_playable(e, weapon_form, reference))
                    && (weapon_form != 0 || ammo_form != 0)
                {
                    displayed = false;
                } else {
                    let form =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                    let form_type = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0040_1170,
                        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
                    )
                    .into_ret()
                    .u32();
                    let stack_count = if form_type == 0x29 {
                        let form =
                            typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                        typed_call!(
                            crate::dispatch::FAMILY,
                            0x0040_1170,
                            crate::dispatch::form_words::byte_at_4(e, crate::word_as(form + 0x80))
                        )
                        .into_ret()
                        .i32()
                    } else {
                        0
                    };
                    if stack_count > 1 {
                        let quantity = typed_call!(
                            crate::interface::FAMILY,
                            0x0077_8930,
                            crate::interface::hud_main_menu::fn_00778930(
                                e,
                                crate::word_as(reference)
                            )
                        )
                        .into_ret()
                        .u32();
                        e.with_stack(0x104, |e, buffer| {
                            e.call(
                                0x0040_6d00,
                                &args![
                                    buffer,
                                    0x104_u32,
                                    0x0106_eb00_u32,
                                    0x011d_9c48_u32,
                                    quantity
                                ],
                            );
                            let name_tile = hud_field(e, 0xa8);
                            hud_set_text(e, name_tile, buffer.addr());
                        });
                    } else {
                        let name_tile = hud_field(e, 0xa8);
                        hud_set_text(e, name_tile, 0x011d_9c48);
                    }
                }
            } else {
                let extra = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(reference)
                    )
                )
                .into_ret()
                .u32();
                let count = low_half(
                    typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8770,
                        crate::extra_data::access::count(e, crate::word_as(extra))
                    )
                    .into_ret()
                    .u32(),
                ) as i16;
                e.with_stack(0x104, |e, buffer| {
                    e.call(
                        0x0040_6d00,
                        &args![
                            buffer,
                            0x104_u32,
                            0x0106_eb00_u32,
                            0x011d_9c48_u32,
                            count as i32
                        ],
                    );
                    let name_tile = hud_field(e, 0xa8);
                    hud_set_text(e, name_tile, buffer.addr());
                });
            }
            for offset in [0x7c_u32, 0x80, 0x84] {
                let tile = hud_field(e, offset);
                hud_trait(e, tile, 0xfa3, 0);
            }
            if displayed {
                display_mask |= 4;
            }
        }
    } else {
        // DoorTeleportData::GetTeleportCellMapName writes an 8-byte string
        // temporary. The PC body formats the door name, localized separator,
        // and destination into the fixed 0x104-byte stack buffer.
        set_info_teleport_name(e, teleport);
        display_mask |= 4;
    }

    let inventory_target_type = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_9280,
        crate::cell_refs::refr_queries::tes_object_refr_get_target_type(
            e,
            crate::word_as(reference)
        )
    );
    let mut marked_actor = false;
    if actor {
        let player = current_player(e);
        let mut node = typed_call!(
            crate::forms::FAMILY,
            0x0059_5d10,
            crate::forms::media::media_list(e, crate::word_as(player))
        )
        .into_ret()
        .u32();
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let entry = e.mem.u32(slot);
            if e.mem.u32(entry) == reference.addr() && e.mem.u8(entry + 4) != 0 {
                marked_actor = true;
                break;
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
    if !highlighted_target {
        let actor_inventory_allowed = if inventory_target_type != 7 || !actor {
            true
        } else {
            let out_of_combat = if !marked_actor && reference.addr() != hud_field(e, 0x21c) {
                let player = current_player(e);
                !typed_call!(
                    crate::ai::FAMILY,
                    0x008b_c700,
                    crate::ai::actor_p6b::in_combat_with_actor(
                        e,
                        crate::word_as(reference),
                        crate::word_as(player)
                    )
                )
                .into_ret()
                .bool()
            } else {
                false
            };
            out_of_combat
                || (!e.vcall(reference.addr(), 0x274, &args![0_u32]).bool()
                    && !typed_call!(
                        crate::ai::FAMILY,
                        0x0089_4900,
                        crate::ai::actor_steps::is_attacking(e, crate::word_as(reference))
                    )
                    .into_ret()
                    .bool()
                    && !marked_actor)
        };
        if actor_inventory_allowed
            && !typed_call!(
                crate::forms::FAMILY,
                0x0047_7ba0,
                crate::forms::fields::test_bit_23_at_8(e, crate::word_as(reference))
            )
            .into_ret()
            .bool()
        {
            let inventory = typed_call!(
                crate::dispatch::FAMILY,
                0x0052_7080,
                crate::dispatch::loaded_refs::extra_data_lookup(
                    e,
                    crate::word_as(reference),
                    crate::word_as(0x53_u32)
                )
            )
            .into_ret()
            .u32();
            set_info_inventory_action(
                e,
                reference,
                inventory,
                inventory_target_type,
                form_type,
                actor,
                lock,
                can_ignore_lock,
                &mut display_mask,
            );
        }
    }
    set_info_item_details(e, reference, actor, marked_actor, display_mask)
}

// Typed from 00778930
/// Gets the count of an extra-data list reached through the input object.
pub fn fn_00778930(e: &mut Engine, object: Ptr) -> i32 {
    let extra_list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(object))
    )
    .into_ret()
    .u32();
    low_half(
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8770,
            crate::extra_data::access::count(e, crate::word_as(extra_list))
        )
        .into_ret()
        .i32() as u32,
    ) as i16 as i32
}

// Typed from 00778990
/// `HUDMainMenu::DisplayWaterRadiation`.
pub fn hud_main_menu_display_water_radiation(
    e: &mut Engine,
    radiation: i32,
    amount_tile_id: u32,
    label_tile_id: u32,
) {
    let player = current_player(e);
    let resistance = typed_call!(
        crate::ai::FAMILY,
        0x008c_4330,
        crate::ai::actor_magic::radiation_resistance_mult(e, crate::word_as(player))
    )
    .into_ret()
    .f32();
    e.with_stack(4, |e, multiplier| {
        e.mem.set_f32(multiplier.addr(), 1.0);
        let player = current_player(e);
        e.call(0x005e_58f0, &args![0x1a_u32, player, multiplier]);
        let resistance = to_float(f64::from(resistance) * f64::from(e.mem.f32(multiplier.addr())));
        let amount = to_float(f64::from(radiation) * f64::from(resistance));
        let zero: f64 = e.global(0x0101_2060);
        let one: f64 = e.global(0x0101_2070);
        let displayed = if f64::from(amount) > zero && f64::from(amount) < one {
            1
        } else {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, f64::from(amount))
            )
            .into_ret()
            .i32()
        };
        e.with_stack(0x108, |e, buffer| {
            e.call(0x00ec_623a, &args![buffer, 0x0102_0774_u32, displayed]);
            let tile = hud_tile(e, amount_tile_id);
            hud_set_text(e, tile, buffer.addr());
        });
    });
    let label = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(0x011d_30c0_u32))
    )
    .into_ret()
    .u32();
    let tile = hud_tile(e, label_tile_id);
    hud_set_text(e, tile, label);
}

fn compass_take_tile(e: &mut Engine, pool: Ptr, cursor: &mut u32) -> u32 {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), *cursor);
        let entry = typed_call!(
            crate::scene::FAMILY,
            0x0057_cbe0,
            crate::scene::frame::list_step(
                e,
                crate::word_as(pool.addr() + 4),
                crate::word_as(slot)
            )
        )
        .into_ret()
        .u32();
        *cursor = e.mem.u32(slot.addr());
        e.mem.u32(entry)
    })
}

// Typed from 0077a650
/// `HUDMainMenu::UpdateQuestText`.
pub fn hud_main_menu_update_quest_text(e: &mut Engine, this: Ptr<HUDMainMenu>) {
    if current_hud(e) == 0 || matches!(e.mem.i32(this.addr() + 0x1c4), 7..=9) {
        return;
    }
    let now = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(0x011f_6394_u32))
    )
    .into_ret()
    .u32();
    if now.wrapping_sub(e.mem.u32(0x011d_96ac)) < 2000 {
        return;
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0071_78a0,
        crate::interface::interface_manager_p2::interface_manager_is_in_pipboy_menu(e)
    );
    let queue: Ptr = Ptr::new(e.mem.u32(0x011d_96bc));
    if !e.inline_helper().call(0x0077_35d0, &args![this]).bool()
        && !typed_call!(
            crate::interface::FAMILY,
            0x0077_b2c0,
            crate::interface::components::hudmainmenu_get_record_2(e, crate::word_as(queue))
        )
        .into_ret()
        .bool()
    {
        let objectives_showing = e.inline_helper().call(0x0077_3650, &args![this]).bool();
        let objectives_alpha = if objectives_showing {
            let hud = current_hud(e);
            let tile_slot = typed_call!(
                crate::interface::FAMILY,
                0x0073_ac90,
                crate::interface::interface_ranges::fn_0073ac90(
                    e,
                    crate::word_as(e.mem.u32(hud + 0x5c) + 4)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(e.mem.u32(tile_slot)),
                    crate::word_as(0xfa9_u32)
                )
            )
            .into_ret()
            .f64()
        } else {
            0.0
        };
        if !objectives_showing || objectives_alpha == 0.0 {
            let interface = typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::interface_manager_singleton(e)
            )
            .into_ret()
            .u32();
            let normal_state = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_23a0,
                crate::interface::interface_cpp::fn_007023a0(e, crate::word_as(interface))
            );
            let unobstructed = !normal_state
                || engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0070_2680,
                    crate::interface::interface_cpp::interface_is_menu_id_visible(
                        e,
                        crate::word_as(0x3f1_u32),
                        crate::word_as(0_u32)
                    )
                ))
                .bool()
                || engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0070_3d50,
                    crate::interface::interface_cpp::interface_is_console_visible(e)
                );
            if unobstructed
                && typed_call!(
                    leaf::FAMILY,
                    0x0044_ddc0,
                    leaf::word_at_8(e, 0x011f_2250_u32)
                ) == 0
            {
                e.mem.set_u8(this.addr() + 0x260, 1);
                quest_popup_start(e, this);
            }
        }
    }
    if e.inline_helper().call(0x0077_35d0, &args![this]).bool() {
        let hud = current_hud(e);
        typed_call!(
            crate::interface::FAMILY,
            0x0077_c170,
            crate::interface::hud_main_menu::hud_main_menu_handle_cinematic_fade(
                e,
                crate::word_as(this),
                crate::word_as(e.mem.u32(hud + 0x60))
            )
        );
    } else if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(e, crate::word_as(0x418_u32))
    ))
    .bool()
        && (e.inline_helper().call(0x0077_3650, &args![this]).bool()
            || !typed_call!(
                leaf::FAMILY,
                0x0082_56d0,
                leaf::both_words_zero(e, this.addr() + 0x258)
            ))
        && !e.inline_helper().call(0x0077_35d0, &args![this]).bool()
    {
        let hud = current_hud(e);
        let reminder_tile = e.mem.u32(hud + 0x5c);
        typed_call!(
            crate::interface::FAMILY,
            0x0077_b430,
            crate::interface::hud_main_menu::hud_main_menu_handle_reminder_fade(
                e,
                crate::word_as(this),
                crate::word_as(Ptr::<()>::new(reminder_tile))
            )
        );
    }
}

fn quest_queue_head(e: &mut Engine) -> u32 {
    let queue: Ptr = Ptr::new(e.mem.u32(0x011d_96bc));
    typed_call!(
        crate::interface::FAMILY,
        0x0077_b2a0,
        crate::interface::components::hudmainmenu_get_record(e, crate::word_as(queue))
    )
    .addr()
}

fn quest_popup_start(e: &mut Engine, this: Ptr<HUDMainMenu>) {
    e.with_stack(24, |e, handle| {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
        );
        let head = quest_queue_head(e);
        let kind = e.mem.u32(head + 4);
        let sound_name = match kind {
            0 => 0x0106_f370,
            3 => quest_queue_head(e) + 0x220,
            _ => 0x0107_3700,
        };
        e.with_stack(12, |e, temporary| {
            let audio = typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            )
            .into_ret()
            .u32();
            let sound = e
                .call(0x00ad_7550, &args![audio, temporary, sound_name, 0x121_u32])
                .u32();
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8900,
                crate::extra_data::access::sound_handle_copy(
                    e,
                    crate::word_as(handle),
                    crate::word_as(sound)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
            );
        });
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0_u32))
        );
        let now = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(0x011f_6394_u32))
        )
        .into_ret()
        .u32();
        let hud = current_hud(e);
        let tile_list = e.mem.u32(hud + 0x60);
        let tile_slot = typed_call!(
            crate::interface::FAMILY,
            0x0073_ac90,
            crate::interface::interface_ranges::fn_0073ac90(e, crate::word_as(tile_list + 4))
        )
        .into_ret()
        .u32();
        let tile = e.mem.u32(tile_slot);
        let head = quest_queue_head(e);
        let kind = e.mem.u32(head + 4);
        let text = match kind {
            0..=2 => {
                let setting = match kind {
                    0 => 0x011d_282c,
                    2 => 0x011d_27c0,
                    _ => 0x011d_237c,
                };
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3df0,
                    crate::game_update::readers::setting_string(e, crate::word_as(setting))
                )
                .into_ret()
                .u32()
            }
            3 => quest_queue_head(e) + 8,
            _ => {
                e.call(0x005b_5e40, &args![7_u32, 0x0107_36b0_u32, kind]);
                0
            }
        };
        if kind <= 3 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1350,
                crate::dispatch::tile::set_string(
                    e,
                    crate::word_as(tile),
                    crate::word_as(0xfc4_u32),
                    crate::word_as(text),
                    crate::word_as(1_u32)
                )
            );
        }
        hud_trait(e, tile, 0xfa3, 1);
        hud_trait(e, tile, 0xfa9, 0);
        let mut font = 7;
        let head = quest_queue_head(e);
        if e.mem.u32(head + 4) == 3 {
            let head = quest_queue_head(e);
            if e.mem.i32(head + 0x218) != -1 {
                let head = quest_queue_head(e);
                font = e.mem.u32(head + 0x218);
            }
        }
        hud_trait(e, tile, 0xfb9, font);
        let (available_width, justification_factor, text_width) =
            e.with_stack(12, |e, dimensions| {
                let scale = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11b0,
                    crate::dispatch::tile::get_float(
                        e,
                        crate::word_as(tile),
                        crate::word_as(0xfba_u32)
                    )
                )
                .into_ret()
                .f32();
                let tile_font = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11b0,
                    crate::dispatch::tile::get_float(
                        e,
                        crate::word_as(tile),
                        crate::word_as(0xfb9_u32)
                    )
                )
                .into_ret()
                .f64();
                let tile_font = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_62c0,
                    crate::crt::math::ftol2_sse(e, tile_font)
                )
                .into_ret()
                .i32();
                let text = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11f0,
                    crate::dispatch::tile::get_string(
                        e,
                        crate::word_as(tile),
                        crate::word_as(0xfc4_u32)
                    )
                )
                .addr();
                let manager = typed_call!(
                    crate::scripts::FAMILY,
                    0x005b_d5b0,
                    crate::scripts::fields::tesscriptfunctions_read_debug_line_array(e)
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a1_b020,
                    crate::dispatch::text_layout::manager_calculate_string_dimensions(
                        e,
                        crate::word_as(manager),
                        crate::word_as(dimensions),
                        crate::word_as(text),
                        crate::word_as(tile_font),
                        crate::word_as(scale),
                        crate::word_as(0_u32)
                    )
                );
                let measured_width = e.mem.f32(dimensions.addr());
                let text_width = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_62c0,
                    crate::crt::math::ftol2_sse(e, f64::from(measured_width))
                )
                .into_ret()
                .i32();
                let top = to_float(
                    -(f64::from(e.mem.f32(dimensions.addr() + 4)) + e.global::<f64>(0x0101_5a38)),
                );
                hud_set_float(e, tile, 0xfa2, top);
                let width = typed_call!(
                    crate::interface::FAMILY,
                    0x0071_5d40,
                    crate::interface::interface_manager::interface_manager_get_screen_width(e)
                )
                .into_ret()
                .f64();
                let width = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_62c0,
                    crate::crt::math::ftol2_sse(e, width)
                )
                .into_ret()
                .i32();
                let margin = typed_call!(
                    crate::interface::FAMILY,
                    0x0071_77c0,
                    crate::interface::interface_manager_p2::fn_007177c0(e)
                )
                .into_ret()
                .f64();
                let margin = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_62c0,
                    crate::crt::math::ftol2_sse(e, margin)
                )
                .into_ret()
                .i32();
                let available_width = width.wrapping_sub(margin.wrapping_mul(2));
                let mut justification_factor = 0.0_f32;
                let head = quest_queue_head(e);
                if e.mem.u32(head + 4) == 3 {
                    let head = quest_queue_head(e);
                    let justification = e.mem.i32(head + 0x210);
                    let (alignment, factor) = match justification {
                        0 => (1, 0.0_f32),
                        1 => (2, e.global::<f32>(0x0101_6248)),
                        2 => (4, 1.0_f32),
                        _ => {
                            e.call(
                                0x005b_5e40,
                                &args![7_u32, 0x0107_3640_u32, justification, 0_u32],
                            );
                            (1, 0.0_f32)
                        }
                    };
                    let half_width = text_width / 2;
                    let x = to_float(
                        f64::from(available_width.wrapping_sub(half_width)) * f64::from(factor),
                    );
                    hud_set_float(e, tile, 0xfa1, x);
                    hud_trait(e, tile, 0xfb7, alignment);
                    justification_factor = factor;
                }
                (available_width, justification_factor, text_width)
            });
        // 0077ac19: the show time goes through 00715c60 (FILD qword of the
        // zero-extended tick, so unsigned), not the signed 00700320.
        typed_call!(
            crate::interface::FAMILY,
            0x0071_5c60,
            crate::interface::interface_manager::fn_00715c60(
                e,
                crate::word_as(tile),
                crate::word_as(0x1004_u32),
                crate::word_as(now)
            )
        );
        let timing_setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(0x011d_4d14_u32))
        )
        .into_ret()
        .u32();
        // 0077ac49..0077ac57: FMUL double, FADD double, FSTP float.
        let duration = to_float(x87_add(
            seconds_to_ms(e, e.mem.u32(timing_setting)),
            f64::from(now),
        ));
        hud_set_float(e, tile, 0x1005, duration);
        e.inline_helper()
            .call(0x0077_4800, &engine_core::args![Ptr::<()>::new(tile), 0u32]);
        quest_popup_text(
            e,
            this,
            available_width,
            justification_factor,
            text_width,
            now,
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

fn quest_popup_text(
    e: &mut Engine,
    this: Ptr<HUDMainMenu>,
    available_width: i32,
    justification_factor: f32,
    mut text_width: i32,
    mut now: u32,
) {
    let head = quest_queue_head(e);
    if e.mem.u32(head + 4) == 1 {
        typed_call!(
            crate::interface::FAMILY,
            0x0077_f5e0,
            crate::interface::hud_main_menu::hud_main_menu_kill_quest_objectives(
                e,
                crate::word_as(this)
            )
        );
    }
    e.with_stack(0x104, |e, title| {
        let head = quest_queue_head(e);
        let source = if e.mem.u32(head + 4) == 3 {
            quest_queue_head(e) + 0x10c
        } else {
            let record = quest_queue_head(e);
            let location = e.mem.u32(record);
            typed_call!(crate::cell_refs::FAMILY, 0x0040_8da0, crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(location + 0x30))).into_ret().u32()
        };
        typed_call!(crate::crt::FAMILY, 0x0040_6d30, crate::crt::game_wrappers::strcpy_s(e, crate::word_as(title), crate::word_as(0x104_u32), crate::word_as(source)));
        for index in 0..0x104_u32 {
            let letter = i32::from(e.mem.u8(title.addr() + index) as i8);
            let upper = typed_call!(crate::crt::FAMILY, 0x00ec_a7f4, crate::crt::string::toupper(e, crate::word_as(letter))).into_ret().u32();
            e.mem.set_u8(title.addr() + index, low_byte(upper));
        }
        let length = typed_call!(crate::forms::FAMILY, 0x0044_a670, crate::forms::debug_string::text_length(e, crate::word_as(title))).into_ret().i32();
        let mut wrap = 32_i32;
        if length >= 32 {
            for index in (0..=32_u32).rev() {
                if e.mem.u8(title.addr() + index) == b' ' {
                    wrap = index as i32;
                    break;
                }
            }
        }
        let mut font = 8;
        let head = quest_queue_head(e);
        if e.mem.u32(head + 4) == 3 {
            let head = quest_queue_head(e);
            if e.mem.i32(head + 0x21c) != -1 {
                let head = quest_queue_head(e);
                font = e.mem.u32(head + 0x21c);
            }
        }
        let max_width: f32 = e.global(0x0101_6970);
        let glyph_width = e.with_stack(12, |e, dimensions| {
            let manager = typed_call!(crate::scripts::FAMILY, 0x005b_d5b0, crate::scripts::fields::tesscriptfunctions_read_debug_line_array(e)).into_ret().u32();
            typed_call!(crate::dispatch::FAMILY, 0x00a1_b020, crate::dispatch::text_layout::manager_calculate_string_dimensions(e, crate::word_as(manager), crate::word_as(dimensions), crate::word_as(title), crate::word_as(font), crate::word_as(max_width), crate::word_as(0_u32)));
            e.mem.f32(dimensions.addr())
        });
        // 0077ae1d..0077ae2f, 0077af09..0077af1b: FILD, FLD float, FLD1, FADDP, FMUL float, FSUBP,
        // FMUL float, `_ftol2`; each step rounds with the running thread's control word.
        let factor = justification_factor.to_bits();
        let scaled = x87_mul(
            x87_add(x87_load32(factor), 1.0),
            x87_m32(glyph_width.to_bits()),
        );
        let target_x = x87_mul(x87_sub(f64::from(available_width), scaled), x87_m32(factor));
        let mut left = typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, target_x)).into_ret().i32();
        let hud = current_hud(e);
        let pool = e.mem.u32(hud + 0x60);
        let mut tiles = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pool + 4));
        if tiles != 0 {
            compass_take_tile(e, Ptr::new(pool), &mut tiles);
        }
        let mut index = 0_u32;
        loop {
            let letter = e.mem.u8(title.addr() + index);
            if letter == 0 {
                break;
            }
            let current_index = index;
            index = index.wrapping_add(1);
            if tiles == 0 {
                continue;
            }
            let hud = current_hud(e);
            let pool = e.mem.u32(hud + 0x60);
            let glyph_tile = compass_take_tile(e, Ptr::new(pool), &mut tiles);
            e.with_stack(2, |e, character| {
                e.mem.set_u8(character.addr(), letter);
                e.mem.set_u8(character.addr() + 1, 0);
                if current_index as i32 == wrap + 1 {
                    left = typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, target_x)).into_ret().i32();
                }
                hud_trait(e, glyph_tile, 0xfb9, font);
                typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(glyph_tile), crate::word_as(0xfc4_u32), crate::word_as(character), crate::word_as(1_u32)));
                hud_trait(e, glyph_tile, 0xfa3, 1);
                hud_trait(e, glyph_tile, 0xfa9, 0);
                hud_trait(e, glyph_tile, 0xfa1, crate::crt::unsigned(left));
                let scale = typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(glyph_tile), crate::word_as(0xfba_u32))).into_ret().f32();
                let tile_font = typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(glyph_tile), crate::word_as(0xfb9_u32))).into_ret().f64();
                let tile_font = typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, tile_font)).into_ret().i32();
                let glyph_width = e.with_stack(12, |e, dimensions| {
                    let manager = typed_call!(crate::scripts::FAMILY, 0x005b_d5b0, crate::scripts::fields::tesscriptfunctions_read_debug_line_array(e)).into_ret().u32();
                    typed_call!(crate::dispatch::FAMILY, 0x00a1_b020, crate::dispatch::text_layout::manager_calculate_string_dimensions(e, crate::word_as(manager), crate::word_as(dimensions), crate::word_as(character), crate::word_as(tile_font), crate::word_as(scale), crate::word_as(0_u32)));
                    let width = e.mem.f32(dimensions.addr());
                    if current_index as i32 > wrap {
                        let y = (x87_step(f64::from(e.mem.f32(dimensions.addr() + 4))) + e.global::<f64>(0x0102_0998)).single();
                        hud_set_float(e, glyph_tile, 0xfa2, y);
                    } else {
                        hud_trait(e, glyph_tile, 0xfa2, 0);
                    }
                    width
                });
                let pause_setting = typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(0x011d_2688_u32))).into_ret().u32();
                let pause = seconds_to_ms(e, e.mem.u32(pause_setting));
                now = now.wrapping_add(fistp_i64_low(pause));
                typed_call!(crate::interface::FAMILY, 0x0071_5c60, crate::interface::interface_manager::fn_00715c60(e, crate::word_as(glyph_tile), crate::word_as(0x1004_u32), crate::word_as(now)));
                let duration_setting = typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(0x011d_4d14_u32))).into_ret().u32();
                // 0077b0a5..0077b0b3 and, below, 0077b0fc..0077b10d: FMUL double, FADD double,
                // then FSTP float and FSTP double.
                let end = to_float(x87_add(
                    seconds_to_ms(e, e.mem.u32(duration_setting)),
                    f64::from(now),
                ));
                hud_set_float(e, glyph_tile, 0x1005, end);
                let duration_setting = typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(0x011d_4d14_u32))).into_ret().u32();
                let reported_end = x87_add(
                    seconds_to_ms(e, e.mem.u32(duration_setting)),
                    f64::from(now),
                );
                let text = typed_call!(crate::dispatch::FAMILY, 0x00a0_11f0, crate::dispatch::tile::get_string(e, crate::word_as(glyph_tile), crate::word_as(0xfc4_u32))).addr();
                typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0107_3624_u32, text, reported_end);
                e.inline_helper().call(0x0077_4800, &engine_core::args![Ptr::<()>::new(glyph_tile), 0u32]);
                let width = typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, f64::from(glyph_width))).into_ret().i32();
                left = left.wrapping_add(width);
                let x = typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(glyph_tile), crate::word_as(0xfa1_u32))).into_ret().f64();
                let right = (x87_step(x) + f64::from(glyph_width)).value();
                if f64::from(text_width) < right {
                    text_width = typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, right)).into_ret().i32();
                }
            });
        }
        let head = quest_queue_head(e);
        typed_call!(crate::draw_f::FAMILY, 0x0040_1030, crate::draw_f::memory::operator_delete(e, crate::word_as(head)));
        let queue: Ptr = Ptr::new(e.mem.u32(0x011d_96bc));
        typed_call!(crate::dispatch::FAMILY, 0x0077_b2e0, crate::dispatch::forward::hudmainmenu_forward(e, crate::word_as(queue)));
        let hud = current_hud(e);
        let tile_list = e.mem.u32(hud + 0x60);
        typed_call!(crate::interface::FAMILY, 0x0077_c170, crate::interface::hud_main_menu::hud_main_menu_handle_cinematic_fade(e, crate::word_as(this), crate::word_as(tile_list)));
    });
}

fn reminder_advance(e: &mut Engine, pool: u32, cursor: &mut u32, address: u32) -> u32 {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), *cursor);
        let element = e.call(address, &args![pool + 4, slot]).u32();
        *cursor = e.mem.u32(slot.addr());
        element
    })
}

fn reminder_fade(e: &mut Engine, tile: u32, trait_id: u32, start: f32, end: f32, seconds: f32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7c60,
        crate::dispatch::tile_graph::add_fade_control(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(start),
            crate::word_as(end),
            crate::word_as(seconds),
            crate::word_as(0_u32)
        )
    );
}

fn reminder_setting(e: &mut Engine, address: u32) -> f32 {
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(address))
    )
    .into_ret()
    .u32();
    e.mem.f32(setting)
}

fn reminder_global_trait_value(e: &mut Engine, tile: u32, trait_address: u32) -> f64 {
    let trait_id = e.mem.u32(trait_address);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(trait_id))
    )
    .into_ret()
    .f64()
}

// Typed from 0077b430, read against fnv_decomp
/// `HUDMainMenu::HandleReminderFade`.
pub fn hud_main_menu_handle_reminder_fade(e: &mut Engine, this: Ptr<HUDMainMenu>, tile: Ptr) {
    let screen_width = typed_call!(
        crate::interface::FAMILY,
        0x0071_5d40,
        crate::interface::interface_manager::interface_manager_get_screen_width(e)
    )
    .into_ret()
    .f64();
    let screen_width = x87_to_int(e, screen_width);
    let mut placed = false;
    if !e.inline_helper().call(0x0077_3650, &args![this]).bool() {
        let mut queue = this.addr() + 0x258;
        let hud = current_hud(e);
        let pool = e.mem.u32(hud + 0x5c);
        let mut marker_tiles = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pool + 4));
        for _ in 0..31 {
            let hud = current_hud(e);
            let pool = e.mem.u32(hud + 0x5c);
            reminder_advance(e, pool, &mut marker_tiles, 0x0057_cbe0);
        }
        let hud = current_hud(e);
        let pool = e.mem.u32(hud + 0x5c);
        let mut icon_tiles = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, pool + 4));
        while queue != 0
            && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, queue))
            && marker_tiles != 0
        {
            let objectives_showing = e.inline_helper().call(0x0077_3650, &args![this]).bool();
            let reminder_visible = if objectives_showing {
                let trait_id = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1860,
                    crate::dispatch::text_traits::lookup(e, crate::word_as(0x0107_37b4_u32))
                )
                .into_ret()
                .u32();
                let hud = current_hud(e);
                let pool = e.mem.u32(hud + 0x5c);
                let slot = typed_call!(
                    crate::interface::FAMILY,
                    0x0073_ac90,
                    crate::interface::interface_ranges::fn_0073ac90(e, crate::word_as(pool + 4))
                )
                .into_ret()
                .u32();
                let tile = e.mem.u32(slot);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1230,
                    crate::dispatch::tile::is_true(
                        e,
                        crate::word_as(tile),
                        crate::word_as(trait_id)
                    )
                )
                .into_ret()
                .bool()
            } else {
                false
            };
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, queue));
            let record = e.mem.u32(slot);
            let is_reminder = e.mem.u8(record + 0x105) != 0;
            if objectives_showing && reminder_visible != is_reminder {
                queue = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, queue));
                continue;
            }
            e.mem.set_u8(this.addr() + 0x261, 1);
            placed = true;
            let hud = current_hud(e);
            let pool = e.mem.u32(hud + 0x5c);
            let marker_slot = reminder_advance(e, pool, &mut marker_tiles, 0x0068_3520);
            let marker_tile = e.mem.u32(marker_slot);
            let hud = current_hud(e);
            let pool = e.mem.u32(hud + 0x5c);
            let icon_slot = reminder_advance(e, pool, &mut icon_tiles, 0x0068_3520);
            let icon_tile = e.mem.u32(icon_slot);
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, queue));
            let record = e.mem.u32(slot);
            if e.mem.u8(record + 0x104) == 0 {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, queue));
                let text = e.mem.u32(slot);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1350,
                    crate::dispatch::tile::set_string(
                        e,
                        crate::word_as(marker_tile),
                        crate::word_as(0xfc4_u32),
                        crate::word_as(text),
                        crate::word_as(1_u32)
                    )
                );
                hud_trait(e, marker_tile, 0x1007, 0);
                let trait_id = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1860,
                    crate::dispatch::text_traits::lookup(e, crate::word_as(0x0107_37b4_u32))
                )
                .into_ret()
                .u32();
                hud_trait(e, marker_tile, trait_id, u32::from(is_reminder));
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1350,
                    crate::dispatch::tile::set_string(
                        e,
                        crate::word_as(icon_tile),
                        crate::word_as(0xfcc_u32),
                        crate::word_as(0x0107_374c_u32),
                        crate::word_as(1_u32)
                    )
                );
            } else {
                e.with_stack(0x104, |e, buffer| {
                    let prefix = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3df0,
                        crate::game_update::readers::setting_string(
                            e,
                            crate::word_as(0x011d_1d60_u32)
                        )
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d30,
                        crate::crt::game_wrappers::strcpy_s(
                            e,
                            crate::word_as(buffer),
                            crate::word_as(0x104_u32),
                            crate::word_as(prefix)
                        )
                    );
                    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, queue));
                    let text = e.mem.u32(slot);
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d50,
                        crate::crt::game_wrappers::strcat_s(
                            e,
                            crate::word_as(buffer),
                            crate::word_as(0x104_u32),
                            crate::word_as(text)
                        )
                    );
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_1350,
                        crate::dispatch::tile::set_string(
                            e,
                            crate::word_as(marker_tile),
                            crate::word_as(0xfc4_u32),
                            crate::word_as(buffer),
                            crate::word_as(1_u32)
                        )
                    );
                });
                let trait_id = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1860,
                    crate::dispatch::text_traits::lookup(e, crate::word_as(0x0107_37b4_u32))
                )
                .into_ret()
                .u32();
                hud_trait(e, marker_tile, trait_id, u32::from(is_reminder));
                hud_trait(e, marker_tile, 0x1007, 1);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1350,
                    crate::dispatch::tile::set_string(
                        e,
                        crate::word_as(icon_tile),
                        crate::word_as(0xfcc_u32),
                        crate::word_as(0x0107_377c_u32),
                        crate::word_as(1_u32)
                    )
                );
            }
            let icon_x = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(marker_tile),
                    crate::word_as(0xfa1_u32)
                )
            )
            .into_ret()
            .f64();
            let icon_x = (x87_step(icon_x) - e.global::<f64>(0x0102_fc70)).single();
            hud_set_float(e, icon_tile, 0xfa1, icon_x);
            hud_trait(e, icon_tile, 0xfa3, 1);
            hud_trait(e, marker_tile, 0xfb9, 7);
            hud_trait(e, marker_tile, 0xfa3, 1);
            hud_trait(e, marker_tile, 0xfa9, 0);
            hud_trait(
                e,
                marker_tile,
                0xfba,
                crate::crt::unsigned(screen_width / 3),
            );
            e.with_stack(0x104, |e, name| {
                e.call(0x0040_6d00, &args![name, 0x104_u32, 0x0107_3744_u32, 0_u32]);
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0070_7e10,
                    crate::interface::interface_cpp_p2::fn_00707e10(
                        e,
                        crate::word_as(marker_tile),
                        crate::word_as(name)
                    )
                );
            });
            e.inline_helper().call(
                0x0077_4800,
                &engine_core::args![Ptr::<()>::new(marker_tile), 0u32],
            );
            e.with_stack(12, |e, temporary| {
                let audio = typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_3a70,
                    crate::game_update::readers::audio(e)
                )
                .into_ret()
                .u32();
                let handle = e
                    .call(
                        0x00ad_7550,
                        &args![audio, temporary, 0x0107_3734_u32, 0x121_u32],
                    )
                    .u32();
                typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8830,
                    crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0_u32))
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
                );
            });
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, queue));
            typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(queue),
                    crate::word_as(slot)
                )
            );
        }
    }
    if placed {
        let hud = current_hud(e);
        let pool = e.mem.u32(hud + 0x5c);
        let mut marker_tiles = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pool + 4));
        let hud = current_hud(e);
        let pool = e.mem.u32(hud + 0x5c);
        let mut icon_tiles = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, pool + 4));
        for _ in 0..31 {
            let hud = current_hud(e);
            let pool = e.mem.u32(hud + 0x5c);
            reminder_advance(e, pool, &mut icon_tiles, 0x0068_3520);
        }
        let mut cumulative_height = 0_i32;
        for _ in 0..32 {
            if marker_tiles == 0 {
                break;
            }
            let marker_slot = reminder_advance(e, tile.addr(), &mut marker_tiles, 0x0057_cbe0);
            let marker_tile = e.mem.u32(marker_slot);
            let icon_slot = reminder_advance(e, tile.addr(), &mut icon_tiles, 0x0057_cbe0);
            let icon_tile = e.mem.u32(icon_slot);
            if marker_tile == 0
                || !typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1230,
                    crate::dispatch::tile::is_true(
                        e,
                        crate::word_as(marker_tile),
                        crate::word_as(0xfa3_u32)
                    )
                )
                .into_ret()
                .bool()
            {
                continue;
            }
            hud_trait(e, marker_tile, 0xfa2, cumulative_height as u32);
            hud_trait(
                e,
                icon_tile,
                0xfa2,
                cumulative_height.wrapping_add(3) as u32,
            );
            let scale = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(marker_tile),
                    crate::word_as(0xfba_u32)
                )
            )
            .into_ret()
            .f32();
            let font = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(marker_tile),
                    crate::word_as(0xfb9_u32)
                )
            )
            .into_ret()
            .f64();
            let font = x87_to_int(e, font);
            let text = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11f0,
                crate::dispatch::tile::get_string(
                    e,
                    crate::word_as(marker_tile),
                    crate::word_as(0xfc4_u32)
                )
            )
            .addr();
            let height = e.with_stack(12, |e, dimensions| {
                let manager = typed_call!(
                    crate::scripts::FAMILY,
                    0x005b_d5b0,
                    crate::scripts::fields::tesscriptfunctions_read_debug_line_array(e)
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a1_b020,
                    crate::dispatch::text_layout::manager_calculate_string_dimensions(
                        e,
                        crate::word_as(manager),
                        crate::word_as(dimensions),
                        crate::word_as(text),
                        crate::word_as(font),
                        crate::word_as(scale),
                        crate::word_as(0_u32)
                    )
                );
                e.mem.f32(dimensions.addr() + 4)
            });
            cumulative_height = cumulative_height.wrapping_add(x87_to_int(e, f64::from(height)));
        }
    }
    if e.mem.u32(0x011d_9e74) & 1 == 0 {
        let flags = e.mem.u32(0x011d_9e74);
        e.mem.set_u32(0x011d_9e74, flags | 1);
        let wait_complete = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(0x0107_3724_u32),
                crate::word_as(-1_i32)
            )
        )
        .into_ret()
        .u32();
        e.mem.set_u32(0x011d_9e70, wait_complete);
    }
    let mut marker_tiles = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, tile.addr() + 4)
    );
    let mut icon_tiles = typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, tile.addr() + 4)
    );
    for _ in 0..31 {
        let hud = current_hud(e);
        let pool = e.mem.u32(hud + 0x5c);
        reminder_advance(e, pool, &mut icon_tiles, 0x0068_3520);
    }
    let mut markers = [0_u32; 4];
    let mut icons = [0_u32; 4];
    let mut count = 0_usize;
    for _ in 0..32 {
        if marker_tiles == 0 || count >= 4 {
            break;
        }
        let marker_slot = reminder_advance(e, tile.addr(), &mut marker_tiles, 0x0057_cbe0);
        let marker = e.mem.u32(marker_slot);
        let icon_slot = reminder_advance(e, tile.addr(), &mut icon_tiles, 0x0057_cbe0);
        let icon = e.mem.u32(icon_slot);
        if !typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(marker), crate::word_as(0xfa3_u32))
        )
        .into_ret()
        .bool()
        {
            continue;
        }
        // 0077bbcd / 0077bbd1: markers[count] (still 0 here) against the icon before it,
        // icons[count - 1]; the loop ends only at a slot whose previous icon is 0.
        if count > 0 && markers[count] == icons[count - 1] {
            break;
        }
        markers[count] = marker;
        icons[count] = icon;
        count += 1;
    }
    if count == 0 {
        return;
    }
    let wait_trait = e.mem.u32(0x011d_9e70);
    let wait = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(markers[0]), crate::word_as(wait_trait))
    )
    .into_ret()
    .f64();
    let zero = e.global::<f64>(0x0101_2060);
    let one = e.global::<f64>(0x0101_2070);
    if wait == zero {
        let wait_trait = e.mem.u32(0x011d_9e70);
        hud_trait(e, markers[0], wait_trait, 0);
        let half_second = e.global::<f32>(0x0101_6248);
        let alpha = e.global::<f32>(0x011d_979c);
        reminder_fade(e, markers[0], 0xfa9, 0.0, alpha, half_second);
        let seconds = (x87_step(f64::from(reminder_setting(e, 0x011d_4cc0)))
            * e.global::<f64>(0x0102_1928))
        .single();
        let wait_trait = e.mem.u32(0x011d_9e70);
        reminder_fade(e, markers[0], wait_trait, 0.0, 1.0, seconds);
        let alpha = e.global::<f32>(0x011d_979c);
        let half_second = e.global::<f32>(0x0101_6248);
        reminder_fade(e, icons[0], 0xfa9, 0.0, alpha, half_second);
        if markers[1] != 0 {
            let seconds = reminder_setting(e, 0x011d_4cc0);
            let wait_trait = e.mem.u32(0x011d_9e70);
            reminder_fade(e, markers[1], wait_trait, 0.0, 1.0, seconds);
            if markers[2] != 0 {
                let seconds = (x87_step(f64::from(reminder_setting(e, 0x011d_4cc0)))
                    * e.global::<f64>(0x0101_1590))
                .single();
                let wait_trait = e.mem.u32(0x011d_9e70);
                reminder_fade(e, markers[2], wait_trait, 0.0, 1.0, seconds);
            }
        }
    } else if reminder_global_trait_value(e, markers[0], 0x011d_9e70) == one {
        if e.mem.u32(0x011d_9e74) & 2 == 0 {
            let flags = e.mem.u32(0x011d_9e74);
            e.mem.set_u32(0x011d_9e74, flags | 2);
            let hold = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0940,
                crate::dispatch::tile_graph::add_user_trait(
                    e,
                    crate::word_as(0x0107_3718_u32),
                    crate::word_as(-1_i32)
                )
            )
            .into_ret()
            .u32();
            e.mem.set_u32(0x011d_9e6c, hold);
        }
        let hold_trait = e.mem.u32(0x011d_9e6c);
        let hold = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(markers[0]),
                crate::word_as(hold_trait)
            )
        )
        .into_ret()
        .f64();
        if hold == zero {
            let hold_trait = e.mem.u32(0x011d_9e6c);
            hud_trait(e, markers[0], hold_trait, 0);
            let seconds = reminder_setting(e, 0x011d_3b68);
            let hold_trait = e.mem.u32(0x011d_9e6c);
            reminder_fade(e, markers[0], hold_trait, 0.0, 1.0, seconds);
        } else if reminder_global_trait_value(e, markers[0], 0x011d_9e6c) == one {
            let seconds = reminder_setting(e, 0x011d_2b5c);
            let alpha = e.global::<f32>(0x011d_979c);
            reminder_fade(e, markers[0], 0xfa9, alpha, 0.0, seconds);
            let wait_trait = e.mem.u32(0x011d_9e70);
            hud_trait(e, markers[0], wait_trait, 2);
            let seconds = reminder_setting(e, 0x011d_2b5c);
            let alpha = e.global::<f32>(0x011d_979c);
            reminder_fade(e, icons[0], 0xfa9, alpha, 0.0, seconds);
        }
    } else if typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7fc0,
        crate::dispatch::tile_graph::get_fade_finished(
            e,
            crate::word_as(markers[0]),
            crate::word_as(0xfa9_u32)
        )
    )
    .into_ret()
    .bool()
        && typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(markers[0]),
                crate::word_as(0xfa9_u32)
            )
        )
        .into_ret()
        .f64()
            == zero
    {
        if markers[1] != 0 {
            let second_y = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(markers[1]),
                    crate::word_as(0xfa2_u32)
                )
            )
            .into_ret()
            .f64();
            let first_y = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(markers[0]),
                    crate::word_as(0xfa2_u32)
                )
            )
            .into_ret()
            .f64();
            let shift = x87_to_int(e, (x87_step(second_y) - first_y).value());
            let mut cursor = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, tile.addr() + 4)
            );
            if cursor != 0 {
                reminder_advance(e, tile.addr(), &mut cursor, 0x0057_cbe0);
            }
            while cursor != 0 {
                let slot = reminder_advance(e, tile.addr(), &mut cursor, 0x0057_cbe0);
                let target = e.mem.u32(slot);
                let seconds = reminder_setting(e, 0x011d_2724);
                let end_y = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11b0,
                    crate::dispatch::tile::get_float(
                        e,
                        crate::word_as(target),
                        crate::word_as(0xfa2_u32)
                    )
                )
                .into_ret()
                .f64();
                let end_y = (x87_step(end_y) - f64::from(shift)).single();
                let start_y = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11b0,
                    crate::dispatch::tile::get_float(
                        e,
                        crate::word_as(target),
                        crate::word_as(0xfa2_u32)
                    )
                )
                .into_ret()
                .f32();
                reminder_fade(e, target, 0xfa2, start_y, end_y, seconds);
            }
        }
        if markers[3] != 0 {
            let wait_trait = e.mem.u32(0x011d_9e70);
            hud_trait(e, markers[3], wait_trait, 1);
        }
        hud_trait(e, markers[0], 0xfa3, 0);
        hud_trait(e, icons[0], 0xfa3, 0);
        let wait_trait = e.mem.u32(0x011d_9e70);
        hud_trait(e, markers[0], wait_trait, 0);
        markers[0] = 0;
    }
    for index in 1..=2 {
        if markers[index] == 0 {
            continue;
        }
        let wait_trait = e.mem.u32(0x011d_9e70);
        if typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(markers[index]),
                crate::word_as(wait_trait)
            )
        )
        .into_ret()
        .f64()
            != one
        {
            continue;
        }
        if typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(markers[index]),
                crate::word_as(0xfa9_u32)
            )
        )
        .into_ret()
        .f64()
            != zero
        {
            continue;
        }
        let seconds = reminder_setting(e, 0x011d_2c94);
        let alpha = e.global::<f32>(0x011d_979c);
        reminder_fade(e, markers[index], 0xfa9, 0.0, alpha, seconds);
        let seconds = reminder_setting(e, 0x011d_2c94);
        let alpha = e.global::<f32>(0x011d_979c);
        reminder_fade(e, icons[index], 0xfa9, 0.0, alpha, seconds);
    }
}

// Typed from 0077c170
/// `HUDMainMenu::HandleCinematicFade`.
pub fn hud_main_menu_handle_cinematic_fade(e: &mut Engine, _this: Ptr<HUDMainMenu>, tile: Ptr) {
    let cinematic = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfb6_u32))
    )
    .into_ret()
    .f64();
    if cinematic.partial_cmp(&e.global::<f64>(0x0101_2060)) != Some(std::cmp::Ordering::Greater) {
        return;
    }
    let hud = current_hud(e);
    let pool = e.mem.u32(hud + 0x5c);
    let mut cursor = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pool + 4));
    while cursor != 0 {
        let hud = current_hud(e);
        let pool = e.mem.u32(hud + 0x5c);
        let slot = reminder_advance(e, pool, &mut cursor, 0x0057_cbe0);
        let marker = e.mem.u32(slot);
        if marker != 0 {
            hud_set_float(e, marker, 0xfa9, 0.0);
            let wait_complete = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(0x0107_3724_u32))
            )
            .into_ret()
            .u32();
            hud_trait(e, marker, wait_complete, 0);
        }
    }
    let mut cursor = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, tile.addr() + 4)
    );
    while cursor != 0 {
        let slot = reminder_advance(e, tile.addr(), &mut cursor, 0x0057_cbe0);
        let current = e.mem.u32(slot);
        if current != 0 {
            let start = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(current),
                    crate::word_as(0x1004_u32)
                )
            )
            .into_ret()
            .f64();
            if start > e.global::<f64>(0x0101_2060) {
                let now = typed_call!(
                    crate::scene::FAMILY,
                    0x0082_5c00,
                    crate::scene::frame::word_at_14(e, crate::word_as(0x011f_6394_u32))
                )
                .into_ret()
                .u32();
                let start = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11b0,
                    crate::dispatch::tile::get_float(
                        e,
                        crate::word_as(current),
                        crate::word_as(0x1004_u32)
                    )
                )
                .into_ret()
                .f64();
                if start < f64::from(now) {
                    let text = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_11f0,
                        crate::dispatch::tile::get_string(
                            e,
                            crate::word_as(current),
                            crate::word_as(0xfc4_u32)
                        )
                    )
                    .addr();
                    engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0070_7e10,
                        crate::interface::interface_cpp_p2::fn_00707e10(
                            e,
                            crate::word_as(current),
                            crate::word_as(text)
                        )
                    );
                    let seconds = reminder_setting(e, 0x011d_2238);
                    let setting = reminder_setting(e, 0x011d_9774);
                    let alpha =
                        (x87_step(f64::from(setting)) * e.global::<f64>(0x0101_e568)).single();
                    reminder_fade(e, current, 0xfa9, 0.0, alpha, seconds);
                    hud_trait(e, current, 0x1004, 0);
                    continue;
                }
            }
        }
        if current != 0 {
            let end = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(current),
                    crate::word_as(0x1005_u32)
                )
            )
            .into_ret()
            .f64();
            if end > e.global::<f64>(0x0101_2060) {
                let now = typed_call!(
                    crate::scene::FAMILY,
                    0x0082_5c00,
                    crate::scene::frame::word_at_14(e, crate::word_as(0x011f_6394_u32))
                )
                .into_ret()
                .u32();
                let end = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11b0,
                    crate::dispatch::tile::get_float(
                        e,
                        crate::word_as(current),
                        crate::word_as(0x1005_u32)
                    )
                )
                .into_ret()
                .f64();
                if end < f64::from(now) {
                    let alpha = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_11b0,
                        crate::dispatch::tile::get_float(
                            e,
                            crate::word_as(current),
                            crate::word_as(0xfa9_u32)
                        )
                    )
                    .into_ret()
                    .f64();
                    let start_alpha = if alpha > e.global::<f64>(0x0107_37c0) {
                        to_float(alpha)
                    } else {
                        e.global::<f32>(0x0105_478c)
                    };
                    let seconds = reminder_setting(e, 0x011d_4f30);
                    reminder_fade(e, current, 0xfa9, start_alpha, 0.0, seconds);
                    hud_trait(e, current, 0x1005, 0);
                    continue;
                }
            }
        }
        if current != 0
            && typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_7f30,
                crate::dispatch::tile_graph::get_fade_end_for(
                    e,
                    crate::word_as(current),
                    crate::word_as(0xfa9_u32)
                )
            )
            .into_ret()
            .f64()
                == e.global::<f64>(0x0101_2060)
            && typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(current),
                    crate::word_as(0xfa9_u32)
                )
            )
            .into_ret()
            .f64()
                == e.global::<f64>(0x0101_2060)
            && typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(current),
                    crate::word_as(0x1005_u32)
                )
            )
            .into_ret()
            .f64()
                == e.global::<f64>(0x0101_2060)
        {
            hud_trait(e, current, 0xfa3, 0);
        }
    }
}

/// The level-up's two level texts (`0077d24b` to `0077d2b1`): the level (`011d9e7c`) into tile
/// +0xe8 and the next level (`011d9e78`) into tile +0xec, each printed with `"%d"` into a buffer
/// and set as the tile's string.
fn xp_print_levels(e: &mut Engine, this: Ptr<HUDMainMenu>) {
    let size = 3;
    e.with_stack(size.max(4), |e, buffer| {
        let level = e.mem.u32(0x011d_9e7c);
        e.call(0x0040_6d00, &args![buffer, size, 0x0102_0774_u32, level]);
        let tile = xp_tile(e, this, 0xe8);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile),
                crate::word_as(0xfc4_u32),
                crate::word_as(buffer),
                crate::word_as(1_u32)
            )
        );
        let next = e.mem.u32(0x011d_9e78);
        e.call(0x0040_6d00, &args![buffer, size, 0x0102_0774_u32, next]);
        let tile = xp_tile(e, this, 0xec);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile),
                crate::word_as(0xfc4_u32),
                crate::word_as(buffer),
                crate::word_as(1_u32)
            )
        );
    });
}

fn xp_tile(e: &Engine, this: Ptr<HUDMainMenu>, offset: u32) -> u32 {
    e.mem.u32(this.addr() + offset)
}

fn xp_player_experience(e: &mut Engine) -> f64 {
    let player = e.mem.u32(0x011d_ea3c);
    e.vcall(player + 0xa4, 0xc, &args![0x18_u32]).f64()
}

fn xp_start_gain(e: &mut Engine, this: Ptr<HUDMainMenu>, total: i32, in_combat: bool) {
    e.with_stack(24, |e, sound_handle| {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, crate::word_as(sound_handle))
        );
        e.with_stack(12, |e, temporary| {
            let audio = typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            )
            .into_ret()
            .u32();
            let sound = e
                .call(
                    0x00ad_7550,
                    &args![audio, temporary, 0x0107_37e0_u32, 0x121_u32],
                )
                .u32();
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8900,
                crate::extra_data::access::sound_handle_copy(
                    e,
                    crate::word_as(sound_handle),
                    crate::word_as(sound)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
            );
        });
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(sound_handle), crate::word_as(0_u32))
        );
        let current_xp = xp_player_experience(e);
        let current_xp = x87_to_int(e, current_xp);
        let player = e.mem.u32(0x011d_ea3c);
        let level = typed_call!(
            crate::ai::FAMILY,
            0x0087_f9f0,
            crate::ai::actor_core_values::base_calculated_level(e, crate::word_as(player))
        )
        .into_ret()
        .u32()
            & 0xffff;
        e.mem.set_u32(0x011d_9e7c, level);
        e.mem.set_u32(0x011d_9e78, level.wrapping_add(1));
        let required_current = typed_call!(
            crate::forms::FAMILY,
            0x0064_8b50,
            crate::forms::actor_forms::game_play_formulas_get_required_experience_points(
                e,
                crate::word_as(level)
            )
        )
        .into_ret()
        .i32();
        let next_level = e.mem.u32(0x011d_9e78);
        let required_next = typed_call!(
            crate::forms::FAMILY,
            0x0064_8b50,
            crate::forms::actor_forms::game_play_formulas_get_required_experience_points(
                e,
                crate::word_as(next_level)
            )
        )
        .into_ret()
        .i32();
        if required_next < current_xp && in_combat {
            let tile = xp_tile(e, this, 0xe4);
            let max_trait = e.mem.u32(0x011d_9e80);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(tile),
                    crate::word_as(max_trait)
                )
            );
        }
        let target = if required_current == required_next {
            required_current as f32
        } else {
            let current_xp = (x87_step(xp_player_experience(e)) - f64::from(total)).single();
            let tile = xp_tile(e, this, 0xe4);
            let max_trait = e.mem.u32(0x011d_9e80);
            let max = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(tile),
                    crate::word_as(max_trait)
                )
            )
            .into_ret()
            .f32();
            let tile = xp_tile(e, this, 0xe4);
            let min_trait = e.mem.u32(0x011d_9e84);
            let min = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(tile),
                    crate::word_as(min_trait)
                )
            )
            .into_ret()
            .f32();
            typed_call!(
                crate::scene::FAMILY,
                0x004b_3ab0,
                crate::scene::maths::lerp(
                    e,
                    crate::word_as(min),
                    crate::word_as(max),
                    crate::word_as(required_current as f32),
                    crate::word_as(required_next as f32),
                    crate::word_as(current_xp)
                )
            )
            .into_ret()
            .f32()
        };
        let tile = xp_tile(e, this, 0xe4);
        let max_trait = e.mem.u32(0x011d_9e80);
        let max = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(max_trait))
        )
        .into_ret()
        .f32();
        let tile = xp_tile(e, this, 0xe4);
        let min_trait = e.mem.u32(0x011d_9e84);
        let min = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(min_trait))
        )
        .into_ret()
        .f32();
        let clamped = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(e, crate::word_as(target), crate::word_as(min))
        )
        .into_ret()
        .f32();
        let rounded = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(e, crate::word_as(clamped), crate::word_as(max))
        )
        .into_ret()
        .f32();
        let tile = xp_tile(e, this, 0xe4);
        hud_set_float(e, tile, 0xfa1, rounded);
        for offset in [0xd8, 0xdc, 0xe0] {
            let tile = xp_tile(e, this, offset);
            hud_trait(e, tile, 0xfa3, 1);
        }
        let text = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(0x011d_3bd4_u32))
        )
        .into_ret()
        .u32();
        let tile = xp_tile(e, this, 0xe0);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile),
                crate::word_as(0xfc4_u32),
                crate::word_as(text),
                crate::word_as(1_u32)
            )
        );
        for offset in [0xe4, 0xe8, 0xec] {
            let tile = xp_tile(e, this, offset);
            hud_trait(e, tile, 0xfa3, 1);
        }
        for offset in [0xd8, 0xdc, 0xe0, 0xe4, 0xe8, 0xec] {
            let tile = xp_tile(e, this, offset);
            hud_set_float(e, tile, 0xfa9, 0.0);
        }
        e.with_stack(16, |e, buffer| {
            for (offset, format, value_address) in [
                (0xdc, 0x0107_34b0_u32, None),
                (0xe8, 0x0102_0774_u32, Some(0x011d_9e7c)),
                (0xec, 0x0102_0774_u32, Some(0x011d_9e78)),
            ] {
                let value = value_address.map_or(total as u32, |address| e.mem.u32(address));
                e.call(0x0040_6d00, &args![buffer, 16_u32, format, value]);
                let tile = xp_tile(e, this, offset);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1350,
                    crate::dispatch::tile::set_string(
                        e,
                        crate::word_as(tile),
                        crate::word_as(0xfc4_u32),
                        crate::word_as(buffer),
                        crate::word_as(1_u32)
                    )
                );
            }
        });
        for offset in [0xd8, 0xdc, 0xe0, 0xe4, 0xe8, 0xec] {
            let alpha = e.global::<f32>(0x011d_979c);
            let seconds = e.global::<f32>(0x0101_62c0);
            let tile = xp_tile(e, this, offset);
            reminder_fade(e, tile, 0xfa9, 0.0, alpha, seconds);
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(sound_handle))
        );
    });
}

fn xp_animate_current(
    e: &mut Engine,
    this: Ptr<HUDMainMenu>,
    fade_finished: bool,
    alpha_positive: bool,
    ready_to_level: bool,
    in_combat: bool,
) {
    let bar = xp_tile(e, this, 0xe4);
    let _fade_end = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7f30,
        crate::dispatch::tile_graph::get_fade_end_for(
            e,
            crate::word_as(bar),
            crate::word_as(0xfa1_u32)
        )
    )
    .into_ret()
    .f32();
    let bar = xp_tile(e, this, 0xe4);
    let min_trait = e.mem.u32(0x011d_9e84);
    let mut min = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(bar), crate::word_as(min_trait))
    )
    .into_ret()
    .f32();
    let bar = xp_tile(e, this, 0xe4);
    let max_trait = e.mem.u32(0x011d_9e80);
    let max = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(bar), crate::word_as(max_trait))
    )
    .into_ret()
    .f32();
    let bar = xp_tile(e, this, 0xe4);
    let position_finished = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7fc0,
        crate::dispatch::tile_graph::get_fade_finished(
            e,
            crate::word_as(bar),
            crate::word_as(0xfa1_u32)
        )
    )
    .into_ret()
    .bool();
    let bar = xp_tile(e, this, 0xe4);
    let position_active = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(bar), crate::word_as(0x100f_u32))
    )
    .into_ret()
    .bool();
    if !position_active && fade_finished && alpha_positive {
        let current_xp = xp_player_experience(e);
        let current_xp = x87_to_int(e, current_xp);
        if e.mem.u32(0x011d_9e7c) == e.mem.u32(0x011d_9e78) {
            let next = e.mem.u32(0x011d_9e78);
            e.mem.set_u32(0x011d_9e78, next.wrapping_add(1));
        }
        let level = e.mem.u32(0x011d_9e7c);
        let required_current = typed_call!(
            crate::forms::FAMILY,
            0x0064_8b50,
            crate::forms::actor_forms::game_play_formulas_get_required_experience_points(
                e,
                crate::word_as(level)
            )
        )
        .into_ret()
        .i32();
        let next = e.mem.u32(0x011d_9e78);
        let required_next = typed_call!(
            crate::forms::FAMILY,
            0x0064_8b50,
            crate::forms::actor_forms::game_play_formulas_get_required_experience_points(
                e,
                crate::word_as(next)
            )
        )
        .into_ret()
        .i32();
        let bar = xp_tile(e, this, 0xe4);
        hud_trait(e, bar, 0x100f, 1);
        if required_next < current_xp {
            let bar = xp_tile(e, this, 0xe4);
            let position = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(e, crate::word_as(bar), crate::word_as(0xfa1_u32))
            )
            .into_ret()
            .f64();
            if f64::from(max) < position {
                let bar = xp_tile(e, this, 0xe4);
                hud_set_float(e, bar, 0xfa1, max);
            }
            let bar = xp_tile(e, this, 0xe4);
            let start = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(e, crate::word_as(bar), crate::word_as(0xfa1_u32))
            )
            .into_ret()
            .f32();
            let bar = xp_tile(e, this, 0xe4);
            reminder_fade(e, bar, 0xfa1, start, max, 1.0);
        } else {
            let seconds = e.global::<f32>(0x0101_62c0);
            let clamped = typed_call!(
                crate::forms::FAMILY,
                0x0064_7b70,
                crate::forms::methods::object_get_3(
                    e,
                    crate::word_as(current_xp),
                    crate::word_as(required_current)
                )
            )
            .into_ret()
            .i32();
            let clamped = typed_call!(
                crate::forms::FAMILY,
                0x004a_8f20,
                crate::forms::methods::object_get_2(
                    e,
                    crate::word_as(clamped),
                    crate::word_as(required_next)
                )
            )
            .into_ret()
            .i32();
            let target = typed_call!(
                crate::scene::FAMILY,
                0x004b_3ab0,
                crate::scene::maths::lerp(
                    e,
                    crate::word_as(min),
                    crate::word_as(max),
                    crate::word_as(required_current as f32),
                    crate::word_as(required_next as f32),
                    crate::word_as(clamped as f32)
                )
            )
            .into_ret()
            .f32();
            let bar = xp_tile(e, this, 0xe4);
            let start = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(e, crate::word_as(bar), crate::word_as(0xfa1_u32))
            )
            .into_ret()
            .f32();
            let bar = xp_tile(e, this, 0xe4);
            reminder_fade(e, bar, 0xfa1, start, target, seconds);
        }
    } else if !fade_finished || alpha_positive {
        if !position_finished && fade_finished && alpha_positive {
            let current_xp = xp_player_experience(e);
            let current_xp = x87_to_int(e, current_xp);
            let level = e.mem.u32(0x011d_9e7c);
            typed_call!(
                crate::forms::FAMILY,
                0x0064_8b50,
                crate::forms::actor_forms::game_play_formulas_get_required_experience_points(
                    e,
                    crate::word_as(level)
                )
            );
            let next = e.mem.u32(0x011d_9e78);
            let mut required_next = typed_call!(
                crate::forms::FAMILY,
                0x0064_8b50,
                crate::forms::actor_forms::game_play_formulas_get_required_experience_points(
                    e,
                    crate::word_as(next)
                )
            )
            .into_ret()
            .i32();
            if ready_to_level {
                let bar = xp_tile(e, this, 0xe4);
                let position = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11b0,
                    crate::dispatch::tile::get_float(
                        e,
                        crate::word_as(bar),
                        crate::word_as(0xfa1_u32)
                    )
                )
                .into_ret()
                .f64();
                if f64::from(max) == position {
                    let player = e.mem.u32(0x011d_ea3c);
                    if !typed_call!(
                        crate::scripts::FAMILY,
                        0x005c_7870,
                        crate::scripts::fields::tesscriptfunctions_read_u8_at_75c(
                            e,
                            crate::word_as(player)
                        )
                    )
                    .into_ret()
                    .bool()
                        && !in_combat
                    {
                        typed_call!(crate::interface::FAMILY, 0x0071_7280, crate::interface::interface_manager_p2::interface_manager_play_menu_sound(e, crate::word_as(0x15_u32)));
                    }
                }
            }
            if required_next < current_xp {
                let setting = typed_call!(
                    crate::multibound::FAMILY,
                    0x0043_d4d0,
                    crate::multibound::getters::setting_value(e, crate::word_as(0x011d_0c60_u32))
                )
                .into_ret()
                .u32();
                if (e.mem.u32(0x011d_9e78) as i32) < e.mem.i32(setting) && !in_combat {
                    let level = e.mem.u32(0x011d_9e7c);
                    e.mem.set_u32(0x011d_9e7c, level.wrapping_add(1));
                    let next = e.mem.u32(0x011d_9e78);
                    e.mem.set_u32(0x011d_9e78, next.wrapping_add(1));
                    let required_current = required_next;
                    let next = e.mem.u32(0x011d_9e78);
                    required_next = typed_call!(crate::forms::FAMILY, 0x0064_8b50, crate::forms::actor_forms::game_play_formulas_get_required_experience_points(e, crate::word_as(next))).into_ret().i32();
                    let bar = xp_tile(e, this, 0xe4);
                    hud_set_float(e, bar, 0xfa1, min);
                    xp_print_levels(e, this);
                    if required_next < current_xp {
                        if max < min {
                            min = max;
                        }
                        let bar = xp_tile(e, this, 0xe4);
                        reminder_fade(e, bar, 0xfa1, min, max, 1.0);
                    } else {
                        let seconds = e.global::<f32>(0x0101_62c0);
                        let target = typed_call!(
                            crate::scene::FAMILY,
                            0x004b_3ab0,
                            crate::scene::maths::lerp(
                                e,
                                crate::word_as(min),
                                crate::word_as(max),
                                crate::word_as(required_current as f32),
                                crate::word_as(required_next as f32),
                                crate::word_as(current_xp as f32)
                            )
                        )
                        .into_ret()
                        .f32();
                        let bar = xp_tile(e, this, 0xe4);
                        reminder_fade(e, bar, 0xfa1, min, target, seconds);
                    }
                }
            }
        } else {
            let bar = xp_tile(e, this, 0xe4);
            if typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_7fc0,
                crate::dispatch::tile_graph::get_fade_finished(
                    e,
                    crate::word_as(bar),
                    crate::word_as(0xfa1_u32)
                )
            )
            .into_ret()
            .bool()
            {
                let bar = xp_tile(e, this, 0xe4);
                if typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1230,
                    crate::dispatch::tile::is_true(
                        e,
                        crate::word_as(bar),
                        crate::word_as(0x100f_u32)
                    )
                )
                .into_ret()
                .bool()
                {
                    let meter = xp_tile(e, this, 0xd8);
                    if typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_7fc0,
                        crate::dispatch::tile_graph::get_fade_finished(
                            e,
                            crate::word_as(meter),
                            crate::word_as(0xfa9_u32)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        let meter = xp_tile(e, this, 0xd8);
                        if typed_call!(
                            crate::dispatch::FAMILY,
                            0x00a0_11b0,
                            crate::dispatch::tile::get_float(
                                e,
                                crate::word_as(meter),
                                crate::word_as(0xfa9_u32)
                            )
                        )
                        .into_ret()
                        .f64()
                            > e.global::<f64>(0x0101_2060)
                        {
                            let bar = xp_tile(e, this, 0xe4);
                            hud_trait(e, bar, 0x100f, 0);
                            for offset in [0xd8, 0xdc, 0xe0, 0xe4, 0xe8, 0xec] {
                                let seconds = e.global::<f32>(0x0101_62c0);
                                let tile = xp_tile(e, this, offset);
                                let start = typed_call!(
                                    crate::dispatch::FAMILY,
                                    0x00a0_11b0,
                                    crate::dispatch::tile::get_float(
                                        e,
                                        crate::word_as(tile),
                                        crate::word_as(0xfa9_u32)
                                    )
                                )
                                .into_ret()
                                .f32();
                                let tile = xp_tile(e, this, offset);
                                reminder_fade(e, tile, 0xfa9, start, 0.0, seconds);
                            }
                        }
                    }
                }
            }
        }
    } else {
        for offset in [0xd8, 0xdc, 0xe0, 0xe4, 0xe8, 0xec] {
            let tile = hud_field(e, offset);
            hud_trait(e, tile, 0xfa3, 0);
        }
        if e.mem.u32(0x011a_010c) & 8 != 0 && e.mem.u8(this.addr() + 0x204) == 0 {
            e.mem.set_u8(this.addr() + 0x204, 1);
            let popup = xp_tile(e, this, 0xf0);
            hud_trait(e, popup, 0x100e, 0);
        }
    }
}

// Typed from 0077c4e0
/// `HUDMainMenu::UpdateXPMeter`: controls XP meter visibility, level-up prompts, and queued XP gain
/// animations.
pub fn hud_main_menu_update_xp_meter(e: &mut Engine, this: Ptr<HUDMainMenu>) {
    if e.mem.u32(0x011d_9e88) & 1 == 0 {
        let flags = e.mem.u32(0x011d_9e88);
        e.mem.set_u32(0x011d_9e88, flags | 1);
        let trait_id = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(0x0107_37fc_u32),
                crate::word_as(-1_i32)
            )
        )
        .into_ret()
        .u32();
        e.mem.set_u32(0x011d_9e84, trait_id);
    }
    if e.mem.u32(0x011d_9e88) & 2 == 0 {
        let flags = e.mem.u32(0x011d_9e88);
        e.mem.set_u32(0x011d_9e88, flags | 2);
        let trait_id = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(0x0107_37f4_u32),
                crate::word_as(-1_i32)
            )
        )
        .into_ret()
        .u32();
        e.mem.set_u32(0x011d_9e80, trait_id);
    }
    let player = e.mem.u32(0x011d_ea3c);
    let in_combat = typed_call!(
        crate::ai::FAMILY,
        0x0095_3c20,
        crate::ai::methods::player_character_get_number_actors_in_combat(e, crate::word_as(player))
    )
    .into_ret()
    .i32()
        > 0;
    let player = e.mem.u32(0x011d_ea3c);
    let progression = typed_call!(
        crate::forms::FAMILY,
        0x0046_4e10,
        crate::forms::fields::tesdatahandler_member_address_at_878(e, crate::word_as(player))
    )
    .addr();
    let ready_to_level = typed_call!(
        crate::ai::FAMILY,
        0x008d_51f0,
        crate::ai::methods::character_progression_q_ready_to_level_up(
            e,
            crate::word_as(progression)
        )
    )
    .into_ret()
    .bool();
    let menu_allowed = !engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2360,
        crate::interface::interface_cpp::interface_is_in_menu_mode(e)
    ) || engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_23c0,
        crate::interface::interface_cpp::interface_get_top_menu_id(e)
    ) == 0x3f0
        || engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_23c0,
            crate::interface::interface_cpp::interface_get_top_menu_id(e)
        ) == 0x41f
        || engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_23c0,
            crate::interface::interface_cpp::interface_get_top_menu_id(e)
        ) == 0x421
        || engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_23c0,
            crate::interface::interface_cpp::interface_get_top_menu_id(e)
        ) == 0x3f1;
    let visible = menu_allowed
        && typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, 0x011f_2250_u32)
        )
        .into_ret()
        .i32()
            != 4
        && !typed_call!(
            crate::interface::FAMILY,
            0x0070_1740,
            crate::interface::hotkeys_wheel::hotkeys_wheel_get_visible(
                e,
                crate::word_as(this.addr() + 0x1c8)
            )
        )
        .into_ret()
        .bool();
    if !visible {
        for offset in [0xd8, 0xdc, 0xe0, 0xe4, 0xe8, 0xec] {
            let tile = hud_field(e, offset);
            hud_trait(e, tile, 0xfa3, 0);
        }
        let tile = hud_field(e, 0xd8);
        hud_set_float(e, tile, 0xfa9, 0.0);
        let tile = hud_field(e, 0xd8);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7dc0,
            crate::dispatch::tile_graph::remove_fade_control(
                e,
                crate::word_as(tile),
                crate::word_as(0xfa9_u32)
            )
        );
        let flags = e.mem.u32(0x011a_010c);
        e.mem.set_u32(0x011a_010c, flags | 1);
        e.mem.set_u8(this.addr() + 0x204, 0);
        return;
    }
    if e.global::<f32>(0x011d_979c) == 0.0 {
        e.mem.set_u8(this.addr() + 0x204, 1);
        return;
    }
    let meter = e.mem.u32(this.addr() + 0xd8);
    let meter_alpha = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(meter), crate::word_as(0xfa9_u32))
    )
    .into_ret()
    .f32();
    let mut alpha_positive = f64::from(meter_alpha) > e.global::<f64>(0x0101_2060);
    let meter = e.mem.u32(this.addr() + 0xd8);
    let fade_finished = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7fc0,
        crate::dispatch::tile_graph::get_fade_finished(
            e,
            crate::word_as(meter),
            crate::word_as(0xfa9_u32)
        )
    )
    .into_ret()
    .bool();
    if e.mem.u32(0x011a_010c) & 1 == 0 {
        let defer_level_up = e.mem.u32(0x011a_010c) & 2 == 0
            || e.mem.u32(0x011a_010c) & 8 != 0
            || alpha_positive
            || !fade_finished
            || {
                let player = e.mem.u32(0x011d_ea3c);
                typed_call!(
                    crate::scripts::FAMILY,
                    0x005c_7870,
                    crate::scripts::fields::tesscriptfunctions_read_u8_at_75c(
                        e,
                        crate::word_as(player)
                    )
                )
                .into_ret()
                .bool()
            };
        if defer_level_up {
            if e.mem.u32(0x011a_010c) & 4 != 0 {
                let hidden = e.mem.u32(0x011a_010c) & 8 != 0;
                // 0077d933 / 0077d94f: both reads take ECX = [this+0xf0], the popup tile.
                let popup = e.mem.u32(this.addr() + 0xf0);
                let finished = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_7fc0,
                    crate::dispatch::tile_graph::get_fade_finished(
                        e,
                        crate::word_as(popup),
                        crate::word_as(0xfa9_u32)
                    )
                )
                .into_ret()
                .bool();
                let popup = e.mem.u32(this.addr() + 0xf0);
                let zero_alpha = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11b0,
                    crate::dispatch::tile::get_float(
                        e,
                        crate::word_as(popup),
                        crate::word_as(0xfa9_u32)
                    )
                )
                .into_ret()
                .f64()
                    == e.global::<f64>(0x0101_2060);
                if !hidden {
                    if !in_combat {
                        if !alpha_positive {
                            e.mem.set_u32(0x011a_010c, 2);
                        }
                    } else {
                        let flags = e.mem.u32(0x011a_010c);
                        e.mem.set_u32(0x011a_010c, flags | 1);
                    }
                } else if e.mem.u8(this.addr() + 0x204) == 0 && finished && zero_alpha {
                    e.mem.set_u8(this.addr() + 0x204, 1);
                    e.mem.set_u32(0x011a_010c, 8);
                    let popup = e.mem.u32(this.addr() + 0xf0);
                    hud_trait(e, popup, 0x100e, 0);
                }
            }
        } else {
            let popup = e.mem.u32(this.addr() + 0xf0);
            let finished = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_7fc0,
                crate::dispatch::tile_graph::get_fade_finished(
                    e,
                    crate::word_as(popup),
                    crate::word_as(0xfa9_u32)
                )
            )
            .into_ret()
            .bool();
            let popup = e.mem.u32(this.addr() + 0xf0);
            let zero_alpha = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(popup),
                    crate::word_as(0xfa9_u32)
                )
            )
            .into_ret()
            .f64()
                == e.global::<f64>(0x0101_2060);
            let can_start = finished
                && zero_alpha
                && {
                    let popup = e.mem.u32(this.addr() + 0xf0);
                    !typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_1230,
                        crate::dispatch::tile::is_true(
                            e,
                            crate::word_as(popup),
                            crate::word_as(0x100e_u32)
                        )
                    )
                    .into_ret()
                    .bool()
                }
                && {
                    let player = e.mem.u32(0x011d_ea3c);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0095_3c20,
                        crate::ai::methods::player_character_get_number_actors_in_combat(
                            e,
                            crate::word_as(player)
                        )
                    )
                    .into_ret()
                    .i32()
                        == 0
                };
            if can_start {
                e.with_stack(12, |e, temporary| {
                    let audio = typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_3a70,
                        crate::game_update::readers::audio(e)
                    )
                    .into_ret()
                    .u32();
                    let handle = e
                        .call(
                            0x00ad_7550,
                            &args![audio, temporary, 0x0107_37d0_u32, 0x121_u32],
                        )
                        .u32();
                    typed_call!(
                        crate::bs_audio::FAMILY,
                        0x00ad_8830,
                        crate::bs_audio::handle::play(
                            e,
                            crate::word_as(handle),
                            crate::word_as(0_u32)
                        )
                    );
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0048_3710,
                        crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
                    );
                });
                let popup = e.mem.u32(this.addr() + 0xf0);
                hud_set_float(e, popup, 0xfa9, 0.0);
                let alpha = e.global::<f32>(0x011d_979c);
                let duration = e.global::<f32>(0x0101_6248);
                let popup = e.mem.u32(this.addr() + 0xf0);
                reminder_fade(e, popup, 0xfa9, 0.0, alpha, duration);
                let text = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3df0,
                    crate::game_update::readers::setting_string(e, crate::word_as(0x011d_4324_u32))
                )
                .into_ret()
                .u32();
                let popup = e.mem.u32(this.addr() + 0xf0);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1350,
                    crate::dispatch::tile::set_string(
                        e,
                        crate::word_as(popup),
                        crate::word_as(0xfc4_u32),
                        crate::word_as(text),
                        crate::word_as(1_u32)
                    )
                );
                let popup = e.mem.u32(this.addr() + 0xf0);
                hud_trait(e, popup, 0xfa3, 1);
                let now = typed_call!(
                    crate::scene::FAMILY,
                    0x0082_5c00,
                    crate::scene::frame::word_at_14(e, crate::word_as(0x011f_6394_u32))
                )
                .into_ret()
                .u32();
                let popup = e.mem.u32(this.addr() + 0xf0);
                typed_call!(
                    crate::interface::FAMILY,
                    0x0071_5c60,
                    crate::interface::interface_manager::fn_00715c60(
                        e,
                        crate::word_as(popup),
                        crate::word_as(0x100d_u32),
                        crate::word_as(now)
                    )
                );
                let popup = e.mem.u32(this.addr() + 0xf0);
                hud_trait(e, popup, 0x100e, 1);
            } else {
                let now = typed_call!(
                    crate::scene::FAMILY,
                    0x0082_5c00,
                    crate::scene::frame::word_at_14(e, crate::word_as(0x011f_6394_u32))
                )
                .into_ret()
                .u32();
                let popup = e.mem.u32(this.addr() + 0xf0);
                let started = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11b0,
                    crate::dispatch::tile::get_float(
                        e,
                        crate::word_as(popup),
                        crate::word_as(0x100d_u32)
                    )
                )
                .into_ret()
                .f64();
                if (x87_step(f64::from(now)) - started).value() > e.global::<f64>(0x0107_37c8)
                    && !zero_alpha
                    && finished
                {
                    let now = typed_call!(
                        crate::scene::FAMILY,
                        0x0082_5c00,
                        crate::scene::frame::word_at_14(e, crate::word_as(0x011f_6394_u32))
                    )
                    .into_ret()
                    .u32();
                    let popup = e.mem.u32(this.addr() + 0xf0);
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0071_5c60,
                        crate::interface::interface_manager::fn_00715c60(
                            e,
                            crate::word_as(popup),
                            crate::word_as(0x100d_u32),
                            crate::word_as(now.wrapping_add(2000))
                        )
                    );
                    let alpha = e.global::<f32>(0x011d_979c);
                    let duration = e.global::<f32>(0x0101_6248);
                    let popup = e.mem.u32(this.addr() + 0xf0);
                    reminder_fade(e, popup, 0xfa9, alpha, 0.0, duration);
                } else if e.mem.u8(this.addr() + 0x204) == 0 && finished && zero_alpha {
                    e.mem.set_u8(this.addr() + 0x204, 1);
                    e.mem.set_u32(0x011a_010c, 8);
                    let popup = e.mem.u32(this.addr() + 0xf0);
                    hud_trait(e, popup, 0x100e, 0);
                }
            }
        }
        return;
    }
    if !alpha_positive
        && fade_finished
        && !typed_call!(
            leaf::FAMILY,
            0x0082_56d0,
            leaf::both_words_zero(e, this.addr() + 0x264)
        )
    {
        let mut cursor = this.addr() + 0x264;
        let mut total = 0_i32;
        while cursor != 0
            && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, cursor))
        {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, cursor));
            let record = e.mem.u32(slot);
            total = total.wrapping_add(e.mem.i32(record + 8));
            cursor = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cursor));
        }
        loop {
            let slot = typed_call!(
                leaf::FAMILY,
                0x0068_15c0,
                leaf::same_word(e, this.addr() + 0x264)
            );
            if e.mem.u32(slot) == 0 {
                break;
            }
            let slot = typed_call!(
                leaf::FAMILY,
                0x0068_15c0,
                leaf::same_word(e, this.addr() + 0x264)
            );
            let record = e.mem.u32(slot);
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(record))
            );
            typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(this.addr() + 0x264))
            );
        }
        if total > 0 && e.mem.u8(this.addr() + 0x204) == 0 {
            xp_start_gain(e, this, total, in_combat);
            alpha_positive = true;
        }
    } else {
        xp_animate_current(
            e,
            this,
            fade_finished,
            alpha_positive,
            ready_to_level,
            in_combat,
        );
    }
    if ready_to_level {
        if !in_combat && !alpha_positive && e.mem.u32(0x011a_010c) & 8 == 0 {
            e.mem.set_u32(0x011a_010c, 2);
        } else {
            let flags = e.mem.u32(0x011a_010c);
            e.mem.set_u32(0x011a_010c, flags | 4);
        }
    }
}

fn hotkey_wheel(_e: &Engine, this: Ptr<HUDMainMenu>) -> u32 {
    this.addr() + 0x1c8
}

fn hotkey_time(e: &mut Engine) -> u32 {
    typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(0x011f_6394_u32))
    )
    .into_ret()
    .u32()
}

fn hotkey_timeout_elapsed(e: &mut Engine, setting_address: u32) -> bool {
    let elapsed = hotkey_time(e).wrapping_sub(e.mem.u32(0x011d_9e8c));
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting_address))
    )
    .into_ret()
    .u32();
    seconds_to_ms(e, e.mem.u32(setting)) < f64::from(elapsed)
}

fn hotkey_pressed(e: &mut Engine, index: i32, mode: u32) -> bool {
    let input = e.mem.u32(0x011d_ea0c);
    // 0077def9 / 0077e15e: `00877720` takes no stack word (plain RET); the pushed
    // control and mode are the two words of `00a24660` (RET 8).
    let key = typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(input))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::game_update::FAMILY,
        0x00a2_4660,
        crate::game_update::controls::control_state(
            e,
            crate::word_as(key),
            crate::word_as(index + 0x11),
            crate::word_as(mode)
        )
    )
    .into_ret()
    .bool()
}

fn hotkey_show_icon(e: &mut Engine, this: Ptr<HUDMainMenu>, icon: u32) {
    if icon == 0 {
        let trait_id = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(0x0107_3814_u32))
        )
        .into_ret()
        .u32();
        let tile = xp_tile(e, this, 0xc8);
        hud_trait(e, tile, trait_id, 0);
    } else {
        let trait_id = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(0x0107_3804_u32))
        )
        .into_ret()
        .u32();
        let tile = xp_tile(e, this, 0xc8);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile),
                crate::word_as(trait_id),
                crate::word_as(icon),
                crate::word_as(1_u32)
            )
        );
        let trait_id = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(0x0107_3814_u32))
        )
        .into_ret()
        .u32();
        let tile = xp_tile(e, this, 0xc8);
        hud_trait(e, tile, trait_id, 1);
    }
}

fn hotkey_item_name(e: &mut Engine, item: u32, buffer: Ptr) {
    if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item))
        .into_ret()
        .i32()
        < 2
    {
        let name = typed_call!(
            crate::forms::FAMILY,
            0x004b_e2d0,
            crate::forms::operations::item_change_get_full_name(e, crate::word_as(item))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(buffer),
                crate::word_as(0x104_u32),
                crate::word_as(name)
            )
        );
    } else {
        let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item));
        let name = typed_call!(
            crate::forms::FAMILY,
            0x004b_e2d0,
            crate::forms::operations::item_change_get_full_name(e, crate::word_as(item))
        )
        .into_ret()
        .u32();
        e.call(
            0x0040_6d00,
            &args![buffer, 0x104_u32, 0x0106_eb00_u32, name, count],
        );
    }
}

// Typed from 0077da60
/// `HUDMainMenu::UpdateHotkeysWheel`.
pub fn hud_main_menu_update_hotkeys_wheel(e: &mut Engine, this: Ptr<HUDMainMenu>) {
    let interface = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::interface_manager_singleton(e)
    )
    .into_ret()
    .u32();
    let menu_blocked = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_23a0,
        crate::interface::interface_cpp::fn_007023a0(e, crate::word_as(interface))
    );
    let player = e.mem.u32(0x011d_ea3c);
    let player_blocked = if menu_blocked {
        false
    } else {
        e.vcall(player, 0x22c, &args![0_u32]).bool()
    };
    let input_blocked = if menu_blocked || player_blocked {
        false
    } else {
        let player = e.mem.u32(0x011d_ea3c);
        typed_call!(
            crate::game_update::FAMILY,
            0x005a_03f0,
            crate::game_update::readers::controls_disabled(
                e,
                crate::word_as(player),
                crate::word_as(4_u32)
            )
        )
        .into_ret()
        .bool()
    };
    if menu_blocked || player_blocked || input_blocked {
        e.mem.set_u32(0x011d_9e8c, 0);
        let wheel = hotkey_wheel(e, this);
        typed_call!(
            crate::interface::FAMILY,
            0x0070_1760,
            crate::interface::hotkeys_wheel::hotkeys_wheel_set_visible(
                e,
                crate::word_as(wheel),
                crate::word_as(0_u32)
            )
        );
        let label = xp_tile(e, this, 0xcc);
        hud_trait(e, label, 0xfa3, 0);
        return;
    }
    if !typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .bool()
    {
        let wheel = hotkey_wheel(e, this);
        let mut index = 0;
        while index
            < typed_call!(
                crate::pathing::FAMILY,
                0x006e_4ba0,
                crate::pathing::covered_move::get_type_4ba0(e, crate::word_as(wheel))
            )
            .into_ret()
            .i32()
        {
            if hotkey_pressed(e, index, 1) {
                if index == 1 {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0061_cc40,
                        crate::forms::records::set_tes_response_p_next(
                            e,
                            crate::word_as(wheel),
                            crate::word_as(index)
                        )
                    );
                } else {
                    let player = e.mem.u32(0x011d_ea3c);
                    let inventory = typed_call!(
                        crate::forms::FAMILY,
                        0x004b_f220,
                        crate::forms::component_queries::inventory_changes_get_inventory_changes(
                            e,
                            crate::word_as(player)
                        )
                    )
                    .into_ret()
                    .u32();
                    let now = hotkey_time(e);
                    e.mem.set_u32(0x011d_9e8c, now);
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0070_1bd0,
                        crate::interface::hotkeys_wheel::hotkeys_wheel_move_highlight(
                            e,
                            crate::word_as(wheel),
                            crate::word_as(index)
                        )
                    );
                    let item = if inventory == 0 {
                        0
                    } else {
                        engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x004b_f4b0,
                            crate::forms::inventory_changes::fn_004bf4b0(
                                e,
                                crate::word_as(inventory),
                                crate::word_as(index)
                            )
                        )
                    };
                    let mut icon = 0;
                    if item == 0 {
                        let label = xp_tile(e, this, 0xcc);
                        typed_call!(
                            crate::dispatch::FAMILY,
                            0x00a0_1350,
                            crate::dispatch::tile::set_string(
                                e,
                                crate::word_as(label),
                                crate::word_as(0xfc4_u32),
                                crate::word_as(0x0102_0770_u32),
                                crate::word_as(1_u32)
                            )
                        );
                    } else {
                        icon = typed_call!(
                            crate::forms::FAMILY,
                            0x004b_e200,
                            crate::forms::component_queries::item_change_get_icon_one(
                                e,
                                crate::word_as(item),
                                crate::word_as(0_u32)
                            )
                        )
                        .into_ret()
                        .u32();
                        e.with_stack(0x104, |e, buffer| {
                            hotkey_item_name(e, item, buffer);
                            let label = xp_tile(e, this, 0xcc);
                            typed_call!(
                                crate::dispatch::FAMILY,
                                0x00a0_1350,
                                crate::dispatch::tile::set_string(
                                    e,
                                    crate::word_as(label),
                                    crate::word_as(0xfc4_u32),
                                    crate::word_as(buffer),
                                    crate::word_as(1_u32)
                                )
                            );
                        });
                    }
                    hotkey_show_icon(e, this, icon);
                    if item != 0 {
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0044_59e0,
                            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                                e,
                                crate::word_as(item),
                                crate::word_as(1_u32)
                            )
                        );
                    }
                }
            } else if hotkey_pressed(e, index, 0) {
                if !typed_call!(
                    crate::interface::FAMILY,
                    0x0070_1740,
                    crate::interface::hotkeys_wheel::hotkeys_wheel_get_visible(
                        e,
                        crate::word_as(wheel)
                    )
                )
                .into_ret()
                .bool()
                    && e.mem.i32(0x011d_9e8c) > 0
                    && hotkey_timeout_elapsed(e, 0x011d_2d84)
                    && index != 1
                {
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0070_1760,
                        crate::interface::hotkeys_wheel::hotkeys_wheel_set_visible(
                            e,
                            crate::word_as(wheel),
                            crate::word_as(1_u32)
                        )
                    );
                    let label = xp_tile(e, this, 0xcc);
                    hud_trait(e, label, 0xfa3, 1);
                    for offset in [0xd8, 0xdc, 0xe0, 0xe4, 0xe8, 0xec] {
                        let tile = xp_tile(e, this, offset);
                        hud_trait(e, tile, 0xfa3, 0);
                    }
                }
                if typed_call!(
                    crate::interface::FAMILY,
                    0x0070_1740,
                    crate::interface::hotkeys_wheel::hotkeys_wheel_get_visible(
                        e,
                        crate::word_as(wheel)
                    )
                )
                .into_ret()
                .bool()
                {
                    let now = hotkey_time(e);
                    e.mem.set_u32(0x011d_9e8c, now);
                }
            } else if hotkey_pressed(e, index, 2) {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0070_1e80,
                    crate::interface::hotkeys_wheel::fn_00701e80(e, crate::word_as(wheel))
                );
                if !typed_call!(
                    crate::interface::FAMILY,
                    0x0070_1740,
                    crate::interface::hotkeys_wheel::hotkeys_wheel_get_visible(
                        e,
                        crate::word_as(wheel)
                    )
                )
                .into_ret()
                .bool()
                {
                    e.mem.set_u32(0x011d_9e8c, 0);
                }
            }
            index += 1;
        }
        if typed_call!(
            crate::interface::FAMILY,
            0x0070_1740,
            crate::interface::hotkeys_wheel::hotkeys_wheel_get_visible(e, crate::word_as(wheel))
        )
        .into_ret()
        .bool()
            && e.mem.i32(0x011d_9e8c) > 0
            && hotkey_timeout_elapsed(e, 0x011d_279c)
        {
            let label = xp_tile(e, this, 0xcc);
            hud_trait(e, label, 0xfa3, 0);
            typed_call!(
                crate::interface::FAMILY,
                0x0070_1760,
                crate::interface::hotkeys_wheel::hotkeys_wheel_set_visible(
                    e,
                    crate::word_as(wheel),
                    crate::word_as(0_u32)
                )
            );
            e.mem.set_u32(0x011d_9e8c, 0);
        }
        return;
    }
    let wheel = hotkey_wheel(e, this);
    let highlighted = typed_call!(
        crate::interface::FAMILY,
        0x0070_1bd0,
        crate::interface::hotkeys_wheel::hotkeys_wheel_move_highlight(
            e,
            crate::word_as(wheel),
            crate::word_as(-1_i32)
        )
    )
    .into_ret()
    .i32();
    if e.mem.u8(0x011d_9e90) == 0 && highlighted >= 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_17b0,
            crate::interface::hotkeys_wheel::hotkeys_wheel_update_hotkey_list(
                e,
                crate::word_as(wheel)
            )
        );
        e.mem.set_u8(0x011d_9e90, 1);
        let now = hotkey_time(e);
        e.mem.set_u32(0x011d_9e8c, now);
    }
    if e.mem.u8(0x011d_9e90) == 0 {
        return;
    }
    if highlighted < 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_1e80,
            crate::interface::hotkeys_wheel::fn_00701e80(e, crate::word_as(wheel))
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0070_1760,
            crate::interface::hotkeys_wheel::hotkeys_wheel_set_visible(
                e,
                crate::word_as(wheel),
                crate::word_as(0_u32)
            )
        );
        let label = xp_tile(e, this, 0xcc);
        hud_trait(e, label, 0xfa3, 0);
        e.mem.set_u32(0x011d_9e8c, 0);
        e.mem.set_u8(0x011d_9e90, 0);
        e.mem.set_u32(0x011a_0124, u32::MAX);
        return;
    }
    if e.mem.i32(0x011d_9e8c) > 0
        && hotkey_timeout_elapsed(e, 0x011d_2d84)
        && !typed_call!(
            crate::interface::FAMILY,
            0x0070_1740,
            crate::interface::hotkeys_wheel::hotkeys_wheel_get_visible(e, crate::word_as(wheel))
        )
        .into_ret()
        .bool()
    {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_1760,
            crate::interface::hotkeys_wheel::hotkeys_wheel_set_visible(
                e,
                crate::word_as(wheel),
                crate::word_as(1_u32)
            )
        );
        for offset in [0xd8, 0xdc, 0xe0, 0xe4, 0xe8, 0xec] {
            let tile = xp_tile(e, this, offset);
            hud_trait(e, tile, 0xfa3, 0);
        }
    }
    if typed_call!(
        crate::interface::FAMILY,
        0x0070_1740,
        crate::interface::hotkeys_wheel::hotkeys_wheel_get_visible(e, crate::word_as(wheel))
    )
    .into_ret()
    .bool()
        && highlighted != e.mem.i32(0x011a_0124)
    {
        let player = e.mem.u32(0x011d_ea3c);
        let inventory = typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(player)
            )
        )
        .into_ret()
        .u32();
        let item = if inventory == 0 {
            0
        } else {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_f4b0,
                crate::forms::inventory_changes::fn_004bf4b0(
                    e,
                    crate::word_as(inventory),
                    crate::word_as(highlighted)
                )
            )
        };
        let mut icon = 0;
        if item == 0 {
            let label = xp_tile(e, this, 0xcc);
            hud_trait(e, label, 0xfa3, 0);
        } else {
            icon = typed_call!(
                crate::forms::FAMILY,
                0x004b_e200,
                crate::forms::component_queries::item_change_get_icon_one(
                    e,
                    crate::word_as(item),
                    crate::word_as(0_u32)
                )
            )
            .into_ret()
            .u32();
            e.with_stack(0x104, |e, buffer| {
                hotkey_item_name(e, item, buffer);
                let label = xp_tile(e, this, 0xcc);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1350,
                    crate::dispatch::tile::set_string(
                        e,
                        crate::word_as(label),
                        crate::word_as(0xfc4_u32),
                        crate::word_as(buffer),
                        crate::word_as(1_u32)
                    )
                );
            });
            let label = xp_tile(e, this, 0xcc);
            hud_trait(e, label, 0xfa3, 1);
        }
        hotkey_show_icon(e, this, icon);
        e.mem.set_u32(0x011a_0124, highlighted as u32);
        if item != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_59e0,
                crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                    e,
                    crate::word_as(item),
                    crate::word_as(1_u32)
                )
            );
        }
    }
}

// Typed from 0077e430
/// Clears the HUD message queue, then sets opacity for the visible subset of indexed HUD tiles.
pub fn fn_0077e430(e: &mut Engine, opacity: f32) {
    let hud = current_hud(e);
    if hud == 0 {
        return;
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0077_5920,
        crate::interface::lanes::hudmainmenu_invoke_offset(e, crate::word_as(hud))
    );
    for index in 1..0x3b_u32 {
        if matches!(index, 0x0f..=0x14 | 0x18..=0x1b | 0x2c | 0x32 | 0x34..=0x3a) {
            continue;
        }
        let alpha = (x87_step(f64::from(opacity)) * e.global::<f64>(0x0101_e568)).single();
        let hud = current_hud(e);
        let tile = e.mem.u32(hud + index * 4 + 0x28);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(tile),
                crate::word_as(0xfa9_u32),
                crate::word_as(alpha),
                crate::word_as(1_u32)
            )
        );
    }
}

// Typed from 0077e750
/// Scans the process lists' references for placed grenade projectiles (form type 0x3e) and drives
/// the grenade indicator tiles.
pub fn fn_0077e750(e: &mut Engine, this: Ptr<HUDMainMenu>) {
    let indicators = e.mem.u32(this.addr() + 0x14c);
    let mut cursor = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, indicators + 4)
    );
    let references = typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, 0x011e_0e80_u32)
    )
    .into_ret()
    .u32();
    let mut index = typed_call!(
        crate::process::FAMILY,
        0x005d_e0f0,
        crate::process::array::level_head(e, crate::word_as(references), crate::word_as(0_u32))
    )
    .into_ret()
    .u32();
    loop {
        let references = typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, 0x011e_0e80_u32)
        )
        .into_ret()
        .u32();
        let count = typed_call!(
            crate::process::FAMILY,
            0x005b_e5c0,
            crate::process::array::level_tail(e, crate::word_as(references), crate::word_as(0_u32))
        )
        .into_ret()
        .u32();
        if index >= count {
            break;
        }
        let references = typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, 0x011e_0e80_u32)
        )
        .into_ret()
        .u32();
        let grenade = typed_call!(
            crate::dispatch::FAMILY,
            0x0096_8670,
            crate::dispatch::refs::array_item(e, crate::word_as(references), crate::word_as(index))
        )
        .into_ret()
        .u32();
        if grenade != 0
            && !typed_call!(
                leaf::FAMILY,
                0x0057_6d30,
                leaf::form_flag_200000(e, grenade)
            )
            && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, grenade))
            && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, grenade))
            && typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(grenade))
            )
            .into_ret()
            .u32()
                == 0x3e
            && e.vcall(grenade, 0x224, &args![]).bool()
            && !typed_call!(
                crate::interface::FAMILY,
                0x0077_eac0,
                crate::interface::methods::hudmainmenu_test_global(e, crate::word_as(grenade))
            )
            .into_ret()
            .bool()
        {
            let process = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(grenade))
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::forms::FAMILY,
                0x004f_d3c0,
                crate::forms::fields::read_u32_at_84(e, crate::word_as(process))
            )
            .into_ret()
            .u32()
                != 0
            {
                let process = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_81e0,
                    crate::extra_data::access::save_form(e, crate::word_as(grenade))
                )
                .into_ret()
                .u32();
                let vertical = typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_cd80,
                    crate::game_update::tes_settings::world_space_water_height(
                        e,
                        crate::word_as(process)
                    )
                )
                .into_ret()
                .f64();
                if vertical == e.global::<f64>(0x0101_2060) {
                    let player = e.mem.u32(0x011d_ea3c);
                    let player_position = e.vcall(player, 0x1f4, &args![]).u32();
                    let distance = e.with_stack(12, |e, vector| {
                        let grenade_position = e.vcall(grenade, 0x1f4, &args![]).u32();
                        let normal = typed_call!(
                            crate::pathing::FAMILY,
                            0x0043_9ef0,
                            crate::pathing::point::subtract(
                                e,
                                crate::word_as(grenade_position),
                                crate::word_as(vector),
                                crate::word_as(player_position)
                            )
                        )
                        .addr();
                        typed_call!(
                            crate::pathing::FAMILY,
                            0x0045_7990,
                            crate::pathing::point::length(e, crate::word_as(normal))
                        )
                        .into_ret()
                        .f64()
                    });
                    let setting = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3e20,
                        crate::game_update::readers::setting_float(
                            e,
                            crate::word_as(0x011d_45dc_u32)
                        )
                    )
                    .into_ret()
                    .u32();
                    if distance < f64::from(e.mem.f32(setting)) && cursor != 0 {
                        let indicators = e.mem.u32(this.addr() + 0x14c);
                        let slot = reminder_advance(e, indicators, &mut cursor, 0x0057_cbe0);
                        let tile = e.mem.u32(slot);
                        if typed_call!(
                            crate::dispatch::FAMILY,
                            0x00a0_7fc0,
                            crate::dispatch::tile_graph::get_fade_finished(
                                e,
                                crate::word_as(tile),
                                crate::word_as(0xfa9_u32)
                            )
                        )
                        .into_ret()
                        .bool()
                            && typed_call!(
                                crate::dispatch::FAMILY,
                                0x00a0_11b0,
                                crate::dispatch::tile::get_float(
                                    e,
                                    crate::word_as(tile),
                                    crate::word_as(0xfa9_u32)
                                )
                            )
                            .into_ret()
                            .f64()
                                == e.global::<f64>(0x0101_2060)
                        {
                            let seconds = e.global::<f32>(0x0101_6248);
                            let setting = typed_call!(
                                crate::game_update::FAMILY,
                                0x0040_3e20,
                                crate::game_update::readers::setting_float(
                                    e,
                                    crate::word_as(0x011d_9774_u32)
                                )
                            )
                            .into_ret()
                            .u32();
                            let end = (x87_step(f64::from(e.mem.f32(setting)))
                                * e.global::<f64>(0x0101_e568))
                            .single();
                            reminder_fade(e, tile, 0xfa9, 0.0, end, seconds);
                        }
                        let player = e.mem.u32(0x011d_ea3c);
                        let player_position = e.vcall(player, 0x1f4, &args![]).u32();
                        let target_angle = e.with_stack(12, |e, vector| {
                            let grenade_position = e.vcall(grenade, 0x1f4, &args![]).u32();
                            let normal = typed_call!(
                                crate::pathing::FAMILY,
                                0x0043_9ef0,
                                crate::pathing::point::subtract(
                                    e,
                                    crate::word_as(grenade_position),
                                    crate::word_as(vector),
                                    crate::word_as(player_position)
                                )
                            )
                            .addr();
                            typed_call!(
                                crate::forms::FAMILY,
                                0x004b_13c0,
                                crate::forms::operations::get_z_angle_from_vector(
                                    e,
                                    crate::word_as(normal)
                                )
                            )
                            .into_ret()
                            .f32()
                        });
                        let player_angle = e.with_stack(12, |e, vector| {
                            let face = typed_call!(
                                crate::game_update::FAMILY,
                                0x0045_c670,
                                crate::game_update::readers::world_root(e)
                            )
                            .into_ret()
                            .u32();
                            let animation = typed_call!(
                                crate::multibound::FAMILY,
                                0x0066_29f0,
                                crate::multibound::getters::multibound_of(e, crate::word_as(face))
                            )
                            .into_ret()
                            .u32();
                            let direction = typed_call!(
                                crate::draw::FAMILY,
                                0x0045_bba0,
                                crate::draw::packet::rotation_column_0(
                                    e,
                                    crate::word_as(animation),
                                    crate::word_as(vector)
                                )
                            )
                            .into_ret()
                            .u32();
                            typed_call!(
                                crate::forms::FAMILY,
                                0x004b_13c0,
                                crate::forms::operations::get_z_angle_from_vector(
                                    e,
                                    crate::word_as(direction)
                                )
                            )
                            .into_ret()
                            .f32()
                        });
                        let difference = player_angle - target_angle;
                        let controller = typed_call!(
                            crate::scene::FAMILY,
                            0x0056_c7f0,
                            crate::scene::helpers::held_at_2c(e, crate::word_as(tile))
                        )
                        .into_ret()
                        .u32();
                        typed_call!(
                            crate::sky::FAMILY,
                            0x0064_04b0,
                            crate::sky::runs::extra_data_floats(
                                e,
                                crate::word_as(controller),
                                crate::word_as(difference),
                                crate::word_as(0.0_f32),
                                crate::word_as(1.0_f32),
                                crate::word_as(0.0_f32)
                            )
                        );
                        e.with_stack(12, |e, vector| {
                            typed_call!(
                                crate::game_update::FAMILY,
                                0x0043_d410,
                                crate::game_update::frame::update_data_new(
                                    e,
                                    crate::word_as(vector),
                                    crate::word_as(0.0_f32),
                                    crate::word_as(1_u32),
                                    crate::word_as(0_u32)
                                )
                            );
                            let controller = typed_call!(
                                crate::scene::FAMILY,
                                0x0056_c7f0,
                                crate::scene::helpers::held_at_2c(e, crate::word_as(tile))
                            )
                            .into_ret()
                            .u32();
                            typed_call!(
                                crate::scene::FAMILY,
                                0x00a5_9c60,
                                crate::scene::walk::update(
                                    e,
                                    crate::word_as(controller),
                                    crate::word_as(vector)
                                )
                            );
                        });
                    }
                }
            }
        }
        index = index.wrapping_add(1);
    }
    while cursor != 0 {
        let indicators = e.mem.u32(this.addr() + 0x14c);
        let slot = reminder_advance(e, indicators, &mut cursor, 0x0057_cbe0);
        let tile = e.mem.u32(slot);
        if typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7fc0,
            crate::dispatch::tile_graph::get_fade_finished(
                e,
                crate::word_as(tile),
                crate::word_as(0xfa9_u32)
            )
        )
        .into_ret()
        .bool()
            && typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(tile),
                    crate::word_as(0xfa9_u32)
                )
            )
            .into_ret()
            .f64()
                > e.global::<f64>(0x0101_2060)
        {
            let seconds = e.global::<f32>(0x0101_6248);
            let start = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(tile),
                    crate::word_as(0xfa9_u32)
                )
            )
            .into_ret()
            .f32();
            reminder_fade(e, tile, 0xfa9, start, 0.0, seconds);
        }
    }
}

// Typed from 0077eaf0, read against fnv_decomp
/// `HUDMainMenu::ShowCrippledGuy`.
#[allow(clippy::neg_cmp_op_on_partial_ord)]
pub fn hud_main_menu_show_crippled_guy(e: &mut Engine, this: Ptr<HUDMainMenu>) {
    let mut face = 0_i32;
    let player = e.mem.u32(0x011d_ea3c);
    let mut node = e.vcall(player + 0x94, 8, &args![]).u32();
    while node != 0 {
        let entry = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(entry) == 0 {
            break;
        }
        let entry = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let record = e.mem.u32(entry);
        if typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(record))
        )
        .into_ret()
        .i32()
            == 10
        {
            face = 10;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    if face == 0 {
        let player = e.mem.u32(0x011d_ea3c);
        let max = e.vcall(player + 0xa4, 0x20, &args![0x10_u32]).f32();
        let player = e.mem.u32(0x011d_ea3c);
        let current = e.vcall(player + 0xa4, 0xc, &args![0x10_u32]).f64();
        let difference = (x87_step(f64::from(max)) - current).single();
        // 0077ebe0..0077ebec: FLD float, FDIV float, FMUL double; both round with the running
        // thread's control word.
        let ratio = x87_div(x87_load32(difference.to_bits()), x87_m32(max.to_bits()));
        let scaled = x87_mul(ratio, e.global::<f64>(0x0102_0998));
        face = x87_to_int(e, scaled).clamp(0, 4);
    }
    e.with_stack(0x104, |e, buffer| {
        e.call(
            0x0040_6d00,
            &args![buffer, 0x104_u32, 0x0107_3868_u32, face],
        );
        let tile = e.mem.u32(this.addr() + 0xf8);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile),
                crate::word_as(0xfcc_u32),
                crate::word_as(buffer),
                crate::word_as(1_u32)
            )
        );
        let seconds = e.global::<f32>(0x0101_712c);
        let alpha = e.global::<f32>(0x011d_979c);
        let tile = e.mem.u32(this.addr() + 0xf8);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7c60,
            crate::dispatch::tile_graph::add_fade_control(
                e,
                crate::word_as(tile),
                crate::word_as(0xfa9_u32),
                crate::word_as(0.0_f32),
                crate::word_as(alpha),
                crate::word_as(seconds),
                crate::word_as(4_u32)
            )
        );
        for index in 0x19..0x1f_u32 {
            let player = e.mem.u32(0x011d_ea3c);
            let value = e.vcall(player + 0xa4, 0xc, &args![index]).f64();
            let ratio = (x87_step(value) / e.global::<f64>(0x0101_7a40)).single();
            // 0077ed12 TEST AH,0x41 / JNZ: 01073830 for less, equal or unordered.
            let format = if !(ratio > 0.0) {
                0x0107_3830_u32
            } else {
                0x0107_3850_u32
            };
            let limb = e.mem.u32(0x011a_00c4 + index * 4);
            e.call(0x0040_6d00, &args![buffer, 0x104_u32, format, limb]);
            let tile_offset = 0x28 + (index + 0x1c) * 4;
            let tile = e.mem.u32(this.addr() + tile_offset);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1350,
                crate::dispatch::tile::set_string(
                    e,
                    crate::word_as(tile),
                    crate::word_as(0xfcc_u32),
                    crate::word_as(buffer),
                    crate::word_as(1_u32)
                )
            );
            let broken = ratio == 0.0;
            let tile = e.mem.u32(this.addr() + tile_offset);
            hud_trait(e, tile, 0xff4, if broken { 2 } else { 1 });
            let seconds = e.global::<f32>(0x0101_712c);
            let alpha = e.global::<f32>(0x011d_979c);
            let tile = e.mem.u32(this.addr() + tile_offset);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_7c60,
                crate::dispatch::tile_graph::add_fade_control(
                    e,
                    crate::word_as(tile),
                    crate::word_as(0xfa9_u32),
                    crate::word_as(0.0_f32),
                    crate::word_as(alpha),
                    crate::word_as(seconds),
                    crate::word_as(if broken { 3_u32 } else { 4_u32 })
                )
            );
        }
    });
}

// Typed from 0077ee50
/// `HUDMainMenu::Create3DCamera`.
pub fn hud_main_menu_create_3d_camera(e: &mut Engine, _this: Ptr<HUDMainMenu>) -> Ptr {
    let allocation = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0x114_u32))
    )
    .into_ret()
    .u32();
    let camera = if allocation == 0 {
        0
    } else {
        typed_call!(
            crate::culling::FAMILY,
            0x00a7_12f0,
            crate::culling::camera::camera_new(e, crate::word_as(allocation))
        )
        .addr()
    };
    e.with_stack(16, |e, transform| {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(transform),
                crate::word_as(0.0_f32),
                crate::word_as(1.0_f32),
                crate::word_as(1.0_f32),
                crate::word_as(0.0_f32)
            )
        );
        if e.mem.u8(0x011f_9426) != 0 {
            for offset in [0, 4, 8, 12] {
                let value = e.mem.u32(0x011a_d840 + offset);
                e.mem.set_u32(transform.addr() + offset, value);
            }
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0071_2e60,
            crate::scene::frame::set_viewport(e, crate::word_as(camera), crate::word_as(transform))
        );
    });
    e.with_stack(0x1c, |e, frustum| {
        typed_call!(
            crate::culling::FAMILY,
            0x00a7_1b70,
            crate::culling::camera::frustum_new(e, crate::word_as(frustum), crate::word_as(0_u32))
        );
        let view = typed_call!(
            crate::game_update::FAMILY,
            0x0045_c670,
            crate::game_update::readers::world_root(e)
        )
        .into_ret()
        .u32();
        let view_angle = e.vcall(view, 0x100, &args![]).f32();
        e.mem.set_f32(frustum.addr() + 0x14, view_angle);
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(0x0120_3144_u32))
        )
        .into_ret()
        .u32();
        let ratio = e.mem.f32(setting);
        e.mem.set_f32(frustum.addr() + 0x10, ratio);
        let factor = to_float(f64::from(view_angle) / f64::from(ratio));
        typed_call!(
            crate::forms::FAMILY,
            0x0050_7700,
            crate::forms::unplaced_a_004::set_float_fc(
                e,
                crate::word_as(camera),
                crate::word_as(factor)
            )
        );
        let height = if e.mem.u8(0x011f_9426) != 0 {
            e.mem.i32(0x011f_9434)
        } else {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_c200,
                crate::cell_refs::fields::renderer_read_render_height(e)
            )
            .into_ret()
            .i32()
        };
        let width = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c1f0,
            crate::cell_refs::fields::renderer_read_render_width(e)
        )
        .into_ret()
        .i32();
        let aspect = to_float(f64::from(height) / f64::from(width));
        let scale = e.global::<f32>(0x0101_6264);
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(0x0120_3150_u32))
        )
        .into_ret()
        .u32();
        let angle = (x87_step(f64::from(e.mem.f32(setting)))
            * e.global::<f64>(0x0102_3128)
            * e.global::<f64>(0x0107_0c80))
        .single();
        let left = (-x87_step(
            typed_call!(
                crate::forms::FAMILY,
                0x0057_dd70,
                crate::forms::fallout_shared::sqrt_estimate(e, crate::word_as(angle))
            )
            .into_ret()
            .f64(),
        ) * f64::from(scale))
        .single();
        let right = (x87_step(
            typed_call!(
                crate::forms::FAMILY,
                0x0057_dd70,
                crate::forms::fallout_shared::sqrt_estimate(e, crate::word_as(angle))
            )
            .into_ret()
            .f64(),
        ) * f64::from(scale))
        .single();
        let top = (-x87_step(
            typed_call!(
                crate::forms::FAMILY,
                0x0057_dd70,
                crate::forms::fallout_shared::sqrt_estimate(e, crate::word_as(angle))
            )
            .into_ret()
            .f64(),
        ) * f64::from(aspect)
            * f64::from(scale))
        .single();
        let bottom = (x87_step(
            typed_call!(
                crate::forms::FAMILY,
                0x0057_dd70,
                crate::forms::fallout_shared::sqrt_estimate(e, crate::word_as(angle))
            )
            .into_ret()
            .f64(),
        ) * f64::from(aspect)
            * f64::from(scale))
        .single();
        e.mem.set_f32(frustum.addr(), left);
        e.mem.set_f32(frustum.addr() + 4, right);
        e.mem.set_f32(frustum.addr() + 8, bottom);
        e.mem.set_f32(frustum.addr() + 12, top);
        e.mem.set_u8(frustum.addr() + 0x18, 0);
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_faf0,
            crate::culling::camera::set_view_frustum(
                e,
                crate::word_as(camera),
                crate::word_as(frustum)
            )
        );
    });
    e.with_stack(12, |e, target| {
        let target = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, target, 0.0_f32, 0.0_f32, 1.0_f32)
        );
        e.with_stack(12, |e, origin| {
            let origin = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, origin, 0.0_f32, 0.0_f32, 1.0_f32)
            );
            typed_call!(
                crate::nimain::FAMILY,
                0x00a7_01b0,
                crate::nimain::camera::look_at_world_point(
                    e,
                    crate::word_as(camera),
                    crate::word_as(origin),
                    crate::word_as(target)
                )
            );
        });
    });
    typed_call!(
        crate::interface::FAMILY,
        0x0073_3fd0,
        crate::interface::blackjack_menu::fn_00733fd0(
            e,
            crate::word_as(camera),
            crate::word_as(1.0_f32)
        )
    );
    e.with_stack(12, |e, vector| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(vector),
                crate::word_as(0.0_f32),
                crate::word_as(0_u32),
                crate::word_as(0_u32)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(camera), crate::word_as(vector))
        );
    });
    Ptr::new(camera)
}

// Typed from 0077f0d0
/// Renders the HUD's 3D scene when its scene node exists and the HUD is allowed to show it, with an
/// accumulator that is set for the draw and cleared afterward.
pub fn fn_0077f0d0(e: &mut Engine) {
    let scene_node = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, 0x011d_9770_u32)
    );
    if scene_node == 0 {
        return;
    }
    let hud = current_hud(e);
    if hud != 0 && e.mem.u8(hud + 0x1fc) == 0 {
        return;
    }
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::Menu, draw_after_tests);
}

/// [`fn_0077f0d0`]'s draw, after its tests.
fn draw_after_tests(e: &mut Engine) {
    let renderer = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, crate::word_as(1_u32))
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0045_3470,
        crate::dispatch::scene::esize_of_children(e, crate::word_as(renderer))
    )
    .into_ret()
    .u32()
        == 0
    {
        let renderer = typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, crate::word_as(1_u32))
        )
        .into_ret()
        .u32();
        let scene_node = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, 0x011d_9770_u32)
        );
        e.vcall(renderer, 0xdc, &args![scene_node, 1_u32]);
    }
    // 0077f164: `0043c4b0` takes no word (plain RET, a global); the pushed 0 and 4 are
    // the two words of `007148c0` (RET 8).
    let scene = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::interface::FAMILY,
        0x0071_48c0,
        crate::interface::methods::interfacemanager_invoke_object_is_kind(
            e,
            crate::word_as(scene),
            crate::word_as(0_u32),
            crate::word_as(4_u32)
        )
    );
    let face = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    )
    .into_ret()
    .u32();
    let dialogue = typed_call!(
        crate::ai::FAMILY,
        0x008d_80e0,
        crate::ai::operations::dialogue_package_get_target_of_conversation(e, crate::word_as(face))
    )
    .addr();
    typed_call!(
        crate::culling::FAMILY,
        0x00c4_f270,
        crate::culling::bscullingprocess::fn_00c4f270(
            e,
            crate::word_as(dialogue),
            crate::word_as(1_u32)
        )
    );
    let target = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, 0x011d_975c_u32)
    );
    let exposure = e.global::<f32>(0x011a_0140);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_9d50,
        crate::interface::interface_cpp_p3::fn_00709d50(
            e,
            crate::word_as(target),
            crate::word_as(exposure)
        )
    );
    let interface = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::interface_manager_singleton(e)
    )
    .into_ret()
    .u32();
    let token = typed_call!(
        crate::interface::FAMILY,
        0x007f_d640,
        crate::interface::operations::ni_pointer_get_offset(e, crate::word_as(interface))
    )
    .into_ret()
    .u32();
    e.with_stack(4, |e, accumulator_slot| {
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(accumulator_slot),
                crate::word_as(token)
            )
        );
        let active = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, accumulator_slot));
        typed_call!(
            crate::scene::FAMILY,
            0x004a_0fd0,
            crate::scene::frame::set_accumulator(
                e,
                crate::word_as(dialogue),
                crate::word_as(active)
            )
        );
        let scene = if target == 0 {
            typed_call!(
                crate::multibound::FAMILY,
                0x0066_29f0,
                crate::multibound::getters::multibound_of(e, crate::word_as(face))
            )
            .into_ret()
            .u32()
        } else {
            target
        };
        let renderer = typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, crate::word_as(1_u32))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::shader::FAMILY,
            0x00b6_bee0,
            crate::shader::shader_util::accumulate_scene(
                e,
                crate::word_as(scene),
                crate::word_as(renderer),
                crate::word_as(dialogue)
            )
        );
        let token = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, accumulator_slot));
        engine_core::typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(scene), crate::word_as(token)); words scene, token ; unused 0_u32);
        typed_call!(
            crate::scene::FAMILY,
            0x004a_0fd0,
            crate::scene::frame::set_accumulator(
                e,
                crate::word_as(dialogue),
                crate::word_as(0_u32)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(accumulator_slot),
                crate::word_as(0_u32)
            )
        );
        typed_call!(
            crate::culling::FAMILY,
            0x00c4_f2d0,
            crate::culling::bscullingprocess::fn_00c4f2d0(e, crate::word_as(dialogue))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(accumulator_slot))
        );
    });
}

// Typed from 0077f500
/// `HUDMainMenu::KillQuestName`.
pub fn hud_main_menu_kill_quest_name(e: &mut Engine, _this: Ptr<HUDMainMenu>) {
    let hud = current_hud(e);
    let pool = e.mem.u32(hud + 0x60);
    let mut cursor = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pool + 4));
    while cursor != 0 {
        let hud = current_hud(e);
        let pool = e.mem.u32(hud + 0x60);
        let slot = reminder_advance(e, pool, &mut cursor, 0x0057_cbe0);
        let tile = e.mem.u32(slot);
        if tile != 0 {
            hud_trait(e, tile, 0xfa3, 0);
        }
    }
    let hud = current_hud(e);
    if e.mem.u32(hud + 0x1c4) != 5 {
        loop {
            let queue = e.mem.u32(0x011d_96bc);
            if typed_call!(
                crate::interface::FAMILY,
                0x0077_b2a0,
                crate::interface::components::hudmainmenu_get_record(
                    e,
                    crate::word_as(Ptr::<()>::new(queue))
                )
            )
            .into_ret()
            .ptr::<()>()
            .is_null()
            {
                break;
            }
            let queue = e.mem.u32(0x011d_96bc);
            let record: Ptr = typed_call!(
                crate::interface::FAMILY,
                0x0077_b2a0,
                crate::interface::components::hudmainmenu_get_record(
                    e,
                    crate::word_as(Ptr::<()>::new(queue))
                )
            )
            .into_ret()
            .ptr();
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(record))
            );
            let queue = e.mem.u32(0x011d_96bc);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0077_b2e0,
                crate::dispatch::forward::hudmainmenu_forward(
                    e,
                    crate::word_as(Ptr::<()>::new(queue))
                )
            );
        }
        let queue = e.mem.u32(0x011d_96bc);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0077_f5c0,
            crate::dispatch::forward::hudmainmenu_forward_2(
                e,
                crate::word_as(Ptr::<()>::new(queue))
            )
        );
    }
}

// Typed from 0077f5e0
/// `HUDMainMenu::KillQuestObjectives`.
pub fn hud_main_menu_kill_quest_objectives(e: &mut Engine, _unused_this: Ptr<HUDMainMenu>) {
    let hud = current_hud(e);
    let list = e.mem.u32(hud + 0x5c).wrapping_add(4);
    let mut cursor = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list));
    while cursor != 0 {
        let slot = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), cursor);
            let hud = current_hud(e);
            let list = e.mem.u32(hud + 0x5c).wrapping_add(4);
            let element = typed_call!(
                crate::magic::FAMILY,
                0x0068_3520,
                crate::magic::methods::bstempeffectdebris_get_step(
                    e,
                    crate::word_as(list),
                    crate::word_as(slot)
                )
            )
            .into_ret()
            .u32();
            cursor = e.mem.u32(slot.addr());
            element
        });
        let tile = e.mem.u32(slot);
        if tile != 0 {
            hud_trait(e, tile, 0xfa3, 0);
            hud_set_float(e, tile, 0xfa9, 0.0);
            let trait_id = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(0x0107_3724_u32))
            )
            .into_ret()
            .u32();
            hud_set_float(e, tile, trait_id, 0.0);
            let trait_id = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(0x0107_3718_u32))
            )
            .into_ret()
            .u32();
            hud_set_float(e, tile, trait_id, 0.0);
        }
    }

    let hud = current_hud(e);
    if e.mem.i32(hud + 0x1c4) != 5 {
        let mut queue = hud + 0x258;
        while queue != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, queue))
        {
            let record_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, queue));
            let record = e.mem.u32(record_slot);
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(record))
            );
            queue = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, queue));
        }
        let hud = current_hud(e);
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(hud + 0x258))
        );
    }
}

// Typed from 0077f700
/// Applies one frame of HUD shake using a random angle's sine and cosine, lazily caching the base
/// positions of two traits.
pub fn fn_0077f700(e: &mut Engine, this: Ptr<HUDMainMenu>) {
    if e.mem.u32(0x011d_9e9c) & 1 == 0 {
        let flags = e.mem.u32(0x011d_9e9c) | 1;
        e.mem.set_u32(0x011d_9e9c, flags);
        let tile = e.mem.u32(this.addr() + 4);
        let base = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfa1_u32))
        )
        .into_ret()
        .f32();
        e.mem.set_f32(0x011d_9e98, base);
    }
    if e.mem.u32(0x011d_9e9c) & 2 == 0 {
        let flags = e.mem.u32(0x011d_9e9c) | 2;
        e.mem.set_u32(0x011d_9e9c, flags);
        let tile = e.mem.u32(this.addr() + 4);
        let base = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfa2_u32))
        )
        .into_ret()
        .f32();
        e.mem.set_f32(0x011d_9e94, base);
    }

    let mut x = 0.0_f32;
    let mut y = 0.0_f32;
    let shake = e.mem.f32(this.addr() + 0x274);
    let zero: f64 = e.global(0x0101_2060);
    if f64::from(shake) > zero {
        e.mem.set_u8(0x011d_9e91, 1);
        let (random_x, random_y) = e.with_stack(8, |e, output| {
            let angle = typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_4240,
                crate::cell_refs::operations::query_elapsed_time_owner(e)
            )
            .into_ret()
            .f32();
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_69a0,
                crate::extra_data::records::sincos(
                    e,
                    crate::word_as(angle),
                    crate::word_as(output.addr()),
                    crate::word_as(output.addr().wrapping_add(4))
                )
            );
            (
                e.mem.f32(output.addr()),
                e.mem.f32(output.addr().wrapping_add(4)),
            )
        });
        x = random_x;
        y = random_y;
        let shake = e.mem.f32(this.addr() + 0x274);
        x = to_float(f64::from(x) * f64::from(shake));
        let shake = e.mem.f32(this.addr() + 0x274);
        y = to_float(f64::from(y) * f64::from(shake));
    }

    if e.mem.u8(0x011d_9e91) != 0 {
        let tile = e.mem.u32(this.addr() + 4);
        let value = to_float(f64::from(e.mem.f32(0x011d_9e98)) + f64::from(x));
        hud_set_float(e, tile, 0xfa1, value);
        let tile = e.mem.u32(this.addr() + 4);
        let value = to_float(f64::from(e.mem.f32(0x011d_9e94)) + f64::from(y));
        hud_set_float(e, tile, 0xfa2, value);
    }
    let shake = e.mem.f32(this.addr() + 0x274);
    let zero: f64 = e.global(0x0101_2060);
    if f64::from(shake) == zero {
        e.mem.set_u8(0x011d_9e91, 0);
    }
    e.mem.set_f32(this.addr() + 0x274, 0.0);
}

/// The low-condition label's alpha step a frame (`0x77268F`, `0x7726AC`): the exe's `alpha / 255 x
/// 10` (`FMUL [0x1020758]`).
fn condition_flash_step(e: &Engine, alpha: f32) -> f64 {
    let maximum: f64 = e.global(0x0101_e568);
    {
        let scale: f64 = e.global(0x0102_0758);
        (x87_step(f64::from(alpha)) / maximum * scale).value()
    }
}

/// The condition arrows (+0x180) on a weapon change (`0x7725D0`): the exe shows them
/// (`visible` 1).
fn condition_arrows_on_weapon_change(e: &mut Engine, arrows: u32) {
    hud_trait(e, arrows, 0xfa3, 1);
}

/// The projectile's weapon at `0x776EE2` (`SetInfoForRef`'s name of a projectile): the exe's
/// `00476c90` (`sourceWeap`, +0xF8).
fn crosshair_projectile_weapon(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(
        crate::scene::FAMILY,
        0x0047_6c90,
        crate::scene::frame::word_at_f8(e, crate::word_as(reference))
    )
    .into_ret()
    .u32()
}

/// The dropped projectile's item at `0x777D55`: the exe's `009d9f00` (+0x144).
fn rock_it_projectile_item(e: &mut Engine, dropped: u32, _display_mask: &mut u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f00,
        crate::dispatch::lifecycle::get_field_144(e, crate::word_as(dropped))
    )
    .into_ret()
    .u32()
}

impl CornerMessage {
    /// The exe's text buffer.
    const EXE_TEXT: u32 = 0x104;

    /// The layout at G10's seam `site` (one per function: `0x7753B8`, `0x7714DA`, `0x7757B1`):
    /// the exe's unless JIP's fixes are in and the seam answers the text buffer's size (words:
    /// the exe's 0x104). One load while JIP's fixes are not in.
    ///
    /// One layout for a record's whole life: JIP registers G10's handler before it sets `FIXES`
    /// (`game_patches::put_fixes_in`) and an engine made for a thread copies the handlers, so
    /// with `FIXES` set every seam answers; a seam with no answer then is a broken invariant
    /// (checked in debug builds), and the exe's layout is the fallback.
    fn at(e: &mut Engine, site: u32) -> Self {
        let text = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
            let answer = e.site(site, &[Self::EXE_TEXT]);
            debug_assert!(
                answer.is_some(),
                "{site:08x}: JIP's fixes are in but G10's seam has no handler"
            );
            answer.unwrap_or(Self::EXE_TEXT)
        } else {
            Self::EXE_TEXT
        };
        CornerMessage { text }
    }

    fn icon(self) -> u32 {
        self.text
    }

    fn sound(self) -> u32 {
        self.text + 0x104
    }

    fn time(self) -> u32 {
        self.text + 0x208
    }

    fn size(self) -> u32 {
        self.text + 0x20c
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0076_be30, fn_0076be30(Ptr<HUDMainMenu>)),
        entry!(0x0077_0070, fn_00770070(Ptr<HUDMainMenu>) -> bool),
        entry!(
            0x0077_01e0,
            hud_main_menu_update_enemy_health(Ptr<HUDMainMenu>, Ptr)
        ),
        entry!(0x0077_1700, hud_main_menu_set_menu_mode(i32)),
        entry!(0x0077_21c0, fn_007721c0(Ptr<HUDMainMenu>)),
        entry!(0x0077_2840, hud_main_menu_heading_between_locations(Ptr, Ptr) -> f64),
        entry!(0x0077_3190, hud_main_menu_set_enemy_actor(Ptr)),
        entry!(0x0077_32d0, hud_main_menu_update_sneak(Ptr<HUDMainMenu>)),
        entry!(
            0x0077_39f0,
            hud_main_menu_update_status_mode_ui(Ptr<HUDMainMenu>, bool)
        ),
        entry!(0x0077_3e90, fn_00773e90(Ptr<HUDMainMenu>, Ptr, f32, bool)),
        entry!(
            0x0077_4090,
            hud_main_menu_update_radiation_meter(Ptr<HUDMainMenu>)
        ),
        entry!(
            0x0077_48b0,
            hud_main_menu_update_meter(Ptr, f32, i32, i32, i32)
        ),
        entry!(
            0x0077_4b00,
            hud_main_menu_update_meter_ov2(Ptr, Ptr, f32, f32, i32, i32)
        ),
        entry!(
            0x0077_4fd0,
            hud_main_menu_show_subtitle(
                Ptr<HUDMainMenu>,
                Ptr,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                Ptr,
                u8,
            ) -> bool
        ),
        entry!(0x0077_5230, fn_00775230(Ptr<HUDMainMenu>) -> Ptr),
        entry!(
            0x0077_5380,
            fn_00775380(Ptr<HUDMainMenu>, Ptr, u32, Ptr, Ptr, f32, u8) -> bool
        ),
        entry!(0x0077_56e0, hud_main_menu_hide_message(Ptr<HUDMainMenu>)),
        entry!(0x0077_5a00, hud_main_menu_set_info_for_ref(Ptr, u32, u8) -> bool),
        entry!(0x0077_8930, fn_00778930(Ptr) -> i32),
        entry!(
            0x0077_8990,
            hud_main_menu_display_water_radiation(i32, u32, u32)
        ),
        entry!(
            0x0077_a650,
            hud_main_menu_update_quest_text(Ptr<HUDMainMenu>)
        ),
        entry!(
            0x0077_b430,
            hud_main_menu_handle_reminder_fade(Ptr<HUDMainMenu>, Ptr)
        ),
        entry!(
            0x0077_c170,
            hud_main_menu_handle_cinematic_fade(Ptr<HUDMainMenu>, Ptr)
        ),
        entry!(0x0077_c4e0, hud_main_menu_update_xp_meter(Ptr<HUDMainMenu>)),
        entry!(
            0x0077_da60,
            hud_main_menu_update_hotkeys_wheel(Ptr<HUDMainMenu>)
        ),
        entry!(0x0077_e430, fn_0077e430(f32)),
        entry!(0x0077_e750, fn_0077e750(Ptr<HUDMainMenu>)),
        entry!(
            0x0077_eaf0,
            hud_main_menu_show_crippled_guy(Ptr<HUDMainMenu>)
        ),
        entry!(
            0x0077_ee50,
            hud_main_menu_create_3d_camera(Ptr<HUDMainMenu>) -> Ptr
        ),
        entry!(0x0077_f0d0, fn_0077f0d0()),
        entry!(0x0077_f500, hud_main_menu_kill_quest_name(Ptr<HUDMainMenu>)),
        entry!(
            0x0077_f5e0,
            hud_main_menu_kill_quest_objectives(Ptr<HUDMainMenu>)
        ),
        entry!(0x0077_f700, fn_0077f700(Ptr<HUDMainMenu>)),
    ]
}
