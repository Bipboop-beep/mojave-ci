use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `CombatWorldStateArray` (Xbox PDB), 0x5C bytes: twenty `int`
    /// values by world state, then three "specified variables".
    pub struct CombatWorldStateArray: 0x5c {
        /// `iValues` (Xbox PDB): the first of 20 words.
        0x00 iValues: u32,
        /// `iSpecifiedVariables` (Xbox PDB): the first of 3 words.
        0x50 iSpecifiedVariables: u32,
    }
}

/// `CombatWorldStateArray::IsTrue`'s table of world-state kinds (8 bytes
/// per state; the byte at +0 says whether the state's value is a bit mask).
const STATE_IS_MASK_TABLE: u32 = 0x011a_55b4;
/// The array's value getter (`005bd5c0`, thiscall(state): the word at
/// `this + state * 4`).
const GET_VALUE: u32 = 0x005b_d5c0;

// Typed from 009aad20
/// Sets a specified variable (thiscall(`variable`, `value`), `RET 8`):
/// the word at `this + variable * 4 + 0x3FFF8` (32-bit wrap), so the
/// variables 0xFFFF0016 .. 0xFFFF0018 the update passes land on
/// `iSpecifiedVariables[0..3]` (+0x50 .. +0x58).
pub fn fn_009aad20(e: &mut Engine, this: Ptr<CombatWorldStateArray>, variable: u32, value: u32) {
    let address = this
        .addr()
        .wrapping_add(variable.wrapping_mul(4))
        .wrapping_add(0x3fff8);
    e.mem.set_u32(address, value);
}

// Typed from 009aadc0
/// `CombatWorldStateArray::IsTrue` (Xbox PDB; thiscall(`state`, `value`),
/// `RET 8`): for a state whose table byte (`011a55b4 + state * 8`) is set,
/// whether bit `value` (mod 32, `SHL` by `CL`) of its value (`005bd5c0`) is
/// set; otherwise whether its value equals `value`.
pub fn combat_world_state_array_is_true(
    e: &mut Engine,
    this: Ptr<CombatWorldStateArray>,
    state: u32,
    value: u32,
) -> bool {
    let kind = e
        .mem
        .u8(state.wrapping_mul(8).wrapping_add(STATE_IS_MASK_TABLE));
    if kind != 0 {
        let current = typed_call!(
            crate::scripts::FAMILY,
            0x005b_d5c0,
            crate::scripts::components::tesscriptfunctions_get_stride(
                e,
                crate::word_as(this),
                crate::word_as(state)
            )
        )
        .into_ret()
        .u32();
        current & (1u32 << (value & 0x1f)) != 0
    } else {
        let current = typed_call!(
            crate::scripts::FAMILY,
            0x005b_d5c0,
            crate::scripts::components::tesscriptfunctions_get_stride(
                e,
                crate::word_as(this),
                crate::word_as(state)
            )
        )
        .into_ret()
        .u32();
        current == value
    }
}

/// `0.1` (`double`, the `float` 0.1 widened): the height scale of the
/// cover-distance check.
const COVER_HEIGHT_SCALE: u32 = 0x0101_ffa0;
/// `1024.0` (`double`): the squared distance under which the cover state
/// bit is set.
const COVER_DISTANCE_SQUARED: u32 = 0x0101_ecb8;
/// `589824.0` (`double`, 768 squared): the squared distance to the target
/// under which the movement check runs.
const TARGET_DISTANCE_SQUARED: u32 = 0x0108_cb08;
/// `100.0` (`double`): health fraction to percent.
const PERCENT: u32 = 0x0101_7a40;
/// The setting whose `float` the threat score is compared with (state 0xE).
const THREAT_SETTING: u32 = 0x011c_fbcc;
/// The setting whose `float` the time since the target was last detected
/// is compared with (state 3).
const DETECTION_TIME_SETTING: u32 = 0x011c_e528;
/// The integer setting the health percentage is compared with.
const HEALTH_PERCENT_SETTING: u32 = 0x011c_e0b4;
/// `"COMBAT: Unsupported target ref type %i in world state update"`.
const UNSUPPORTED_TARGET_MESSAGE: u32 = 0x0108_e9cc;
/// A `float` setting's value address (`00403e20`, thiscall).
const SETTING_VALUE: u32 = 0x0040_3e20;
/// An integer setting's value address (`0043d4d0`, thiscall).
const INT_SETTING_VALUE: u32 = 0x0043_d4d0;
/// `TESObjectREFR::GetWorldLocation` (`00575650`, thiscall(out)): fills a
/// 16-byte world location and returns its address.
const GET_WORLD_LOCATION: u32 = 0x0057_5650;
/// The procedure's state test `[+8] == 1` (`0097e310`, thiscall, byte).
const PROCEDURE_STATE_IS_1: u32 = 0x0097_e310;

/// Sets bit `bit` (mod 32) of `flags`.
fn with_bit(flags: u32, bit: u32) -> u32 {
    flags | 1u32 << (bit & 0x1f)
}

// Typed from 009aa4e0
/// `CombatWorldStateArray::Update` (Xbox PDB; thiscall(`controller`), `RET
/// 4`): clears the array (`009aa4b0`), checks the controller's weapon
/// (`CombatController::CheckCurrentWeapon`), then fills the world states
/// from the controller (PC offsets; Xbox PDB names 0x10 higher):
/// `combat_state` (+0x9C, `00586150`), the attacker (+0xBC, `0097ae90`),
/// the target (+0xC0, `004030b0`), the combat group (+0x80, `004fb070`)
/// and the action and movement procedures (+0x84 `004fd3c0`, +0x88
/// `004fd3e0`).
///
/// State 1 is a bit set (state 2 its complement): bit (cover location +4)
/// for a cover location (`0097b050`) whose `009373f0` byte is clear, when
/// the movement procedure is not of type 7 (virtual +0x34) and the cover
/// positions (`CombatUtilities::CalculateCoverPositions`) lie within a
/// squared distance of 1024 of the attacker (height scaled by 0.1), or
/// when it is of type 7 and not in state 1 (`0097e310`); bits 0x11 + i for
/// the combat items (`0097cfc0(i)`, i < 5) whose first word is the index
/// of an action procedure of type 8 not in state 1 (`0044edb0`); bit 2
/// when the target is within a squared distance of 589824, `0097fd40`
/// answers false and `CombatState::CheckMovement(target location, 1, 0)`
/// true; bits 0x80, 0x100, 0x200 and 0x10000 always, one cleared by the
/// location target (`007058c0`, when its byte +1 is clear) of type 0 .. 3
/// (another type is reported through `005b5e40`); 0x1000 for flee state 2
/// (`00662a80`); 0x400 for a movement procedure of type 9 in neither state
/// 1 nor 2 (`00666f00`).
///
/// Then: 0xE whether the threat score (`00644790`) exceeds the setting at
/// `011cfbcc`; 8 whether the state's +0x78 word is set; without a target
/// 3 = 1, else 4 (`0097ee90`), 5 (`00998980` and not
/// `bTargetSpaceDifferent`), 6 (`bTargetBlocked`), 7
/// (`bTargetSpaceDifferent`), 3 (the time since the last detection,
/// `0097fae0`/`00435e00`, exceeds the setting at `011ce528`) and 9
/// (`cTargetFlushed`); 0xB and specified variable 2 the combat weapon type
/// (6 without a weapon, 7 when the weapon is not the state's weapon of
/// that type), 0xA the same unless the attacker's process (`008d8520`)
/// virtual +0x454 answers false (then 7); 0xC `iHasCombatWeapon`;
/// specified variable 0 the first combat item index + 0x11; 0xD
/// `iHasCombatItem`; specified variable 1 the first usable combat item
/// (`0097d110(i)`, i < 2) whose timer (`009aad60`, `008d7f80`) is ready
/// and that applies (item 0: health percent below the integer setting at
/// `011ce0b4`; item 1 always), + 0x11; 0xF `009a1380`; 0x13 the combat
/// group's `0098a310(attacker)` when its +0x28 word is set; 0x12 the
/// combat permissions (`00516bf0`) with 0x10000 (`0097ef30` on the group),
/// 0x20000 (the controller's byte +0xD5, `009a0240`) and 0x40000 unless
/// the target's base object's +0x30 component answers true (virtual
/// +0x14).
pub fn combat_world_state_array_update(
    e: &mut Engine,
    this: Ptr<CombatWorldStateArray>,
    controller: u32,
) {
    // The function's frame: locals at `ebp - x` as the exe keeps them.
    e.with_stack(0xd8, |e, frame| {
        let ebp = frame.addr() + 0xd8;
        let attacker_location = ebp - 0x40;
        let target_location = ebp - 0x18;
        let cover_point = ebp - 0x6c;
        let offset = ebp - 0x60;

        typed_call!(crate::ai::FAMILY, 0x009a_a4b0, crate::ai::lifecycle::invoke_fill_bytes(e, crate::word_as(this)));
        typed_call!(crate::ai::FAMILY, 0x0097_f470, crate::ai::methods::combat_controller_check_current_weapon(e, crate::word_as(controller)));
        let state = typed_call!(crate::cell_refs::FAMILY, 0x0058_6150, crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(controller))).addr();
        let attacker = typed_call!(crate::ai::FAMILY, 0x0097_ae90, crate::ai::fields::combatactions_read_u32_at_bc(e, crate::word_as(controller))).into_ret().u32();
        let target = typed_call!(crate::magic::FAMILY, 0x0040_30b0, crate::magic::alchemy_item::addiction_item(e, crate::word_as(controller))).into_ret().u32();
        typed_call!(crate::cell_refs::FAMILY, 0x0057_5650, crate::cell_refs::operations::tes_object_refr_get_world_location(e, crate::word_as(attacker), crate::word_as(attacker_location)));
        typed_call!(crate::forms::FAMILY, 0x0097_ede0, crate::forms::actor_forms::bgsworldlocation_initialize_count(e, crate::word_as(target_location)));
        if target != 0 {
            let location = typed_call!(crate::cell_refs::FAMILY, 0x0057_5650, crate::cell_refs::operations::tes_object_refr_get_world_location(e, crate::word_as(target), crate::word_as(ebp - 0x94))).addr();
            for word in 0..4 {
                let value = e.mem.u32(location.wrapping_add(4 * word));
                e.mem.set_u32(target_location + 4 * word, value);
            }
        }
        let group = typed_call!(crate::forms::FAMILY, 0x004f_b070, crate::forms::bgs_explosion::word_at_80(e, crate::word_as(controller))).into_ret().u32();
        let mut flags = 0u32;
        let action = typed_call!(crate::forms::FAMILY, 0x004f_d3c0, crate::forms::fields::read_u32_at_84(e, crate::word_as(controller))).into_ret().u32();
        let movement = typed_call!(crate::multibound::FAMILY, 0x004f_d3e0, crate::multibound::getters::world_space(e, crate::word_as(controller))).into_ret().u32();
        let cover = typed_call!(crate::ai::FAMILY, 0x0097_b050, crate::ai::fields::combatactions_read_u32_at_e4(e, crate::word_as(state))).into_ret().u32();
        if cover != 0 && !typed_call!(crate::ai::FAMILY, 0x0093_73f0, crate::ai::movement::byte_at_0(e, crate::word_as(cover))).into_ret().bool() {
            if movement != 0 && e.vcall(movement, 0x34, &args![]).u32() == 7 {
                if !typed_call!(crate::ai::FAMILY, 0x0097_e310, crate::ai::methods::combatcontroller_get_step(e, crate::word_as(movement))).into_ret().bool() {
                    flags = with_bit(flags, e.mem.u32(cover.wrapping_add(4)));
                }
            } else {
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, cover_point));
                typed_call!(crate::ai::FAMILY, 0x009a_9370, crate::ai::combat_utilities::sectors::combat_utilities_calculate_cover_positions(e, crate::word_as(controller), crate::word_as(cover), crate::word_as(cover_point), crate::word_as(0u32)));
                let point = typed_call!(
                    leaf::FAMILY,
                    0x0068_15c0,
                    leaf::same_word(e, attacker_location)
                );
                typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(cover_point), crate::word_as(offset), crate::word_as(point)));
                let height = e.mem.u32(offset + 8);
                let scale = e.global::<f64>(COVER_HEIGHT_SCALE);
                let scaled = x87_store32(x87_mul(x87_load32(height), scale));
                e.mem.set_u32(offset + 8, scaled);
                let squared = typed_call!(crate::pathing::FAMILY, 0x004a_7290, crate::pathing::point::length_squared(e, crate::word_as(offset))).into_ret().f64();
                // `FCOMP`/`TEST AH,5`/`JP`: only an ordered "below" sets it.
                if squared < e.global::<f64>(COVER_DISTANCE_SQUARED) {
                    flags = with_bit(flags, e.mem.u32(cover.wrapping_add(4)));
                }
            }
        }
        if action != 0
            && !typed_call!(crate::ai::FAMILY, 0x0097_e310, crate::ai::methods::combatcontroller_get_step(e, crate::word_as(action))).into_ret().bool()
            && e.vcall(action, 0x34, &args![]).u32() == 8
            && typed_call!(crate::facegen::FAMILY, 0x0044_edb0, crate::facegen::keyframe::word_at_10(e, crate::word_as(action))).into_ret().u32() != 0
        {
            for item in 0..5u32 {
                let entry = typed_call!(crate::ai::FAMILY, 0x0097_cfc0, crate::ai::components::combatactions_get_stride_3(e, crate::word_as(state), crate::word_as(item))).into_ret().u32();
                if entry != 0 {
                    let index = typed_call!(crate::facegen::FAMILY, 0x0044_edb0, crate::facegen::keyframe::word_at_10(e, crate::word_as(action))).into_ret().u32();
                    if e.mem.u32(entry) == index {
                        flags = with_bit(flags, item + 0x11);
                    }
                }
            }
        }
        if target != 0 {
            let squared = e
                .call(0x0052_7a40, &args![target_location, attacker_location])
                .f64();
            if squared < e.global::<f64>(TARGET_DISTANCE_SQUARED)
                && !typed_call!(crate::dispatch::FAMILY, 0x0097_fd40, crate::dispatch::forward::combatcontroller_forward(e, crate::word_as(state))).into_ret().bool()
                && typed_call!(crate::ai::FAMILY, 0x009a_02a0, crate::ai::combat_behavior::combat_state_check_movement(e, crate::word_as(state), crate::word_as(target_location), crate::word_as(1u32), crate::word_as(0u32))).into_ret().bool()
            {
                flags |= 2;
            }
        }
        flags |= 0x80;
        flags |= 0x100;
        flags |= 0x200;
        flags |= 0x10000;
        let location_target = e.call(0x0070_58c0, &args![state]).u32();
        if location_target != 0 && e.mem.u8(location_target.wrapping_add(1)) == 0 {
            // The exe's jump table (`009aacf0`) for types 0 .. 3.
            match e.mem.u8(location_target) {
                0 => flags &= 0xffff_ff7f,
                1 => flags &= 0xffff_feff,
                2 => flags &= 0xffff_fdff,
                3 => flags &= 0xfffe_ffff,
                kind => {
                    e.call(
                        0x005b_5e40,
                        &args![UNSUPPORTED_TARGET_MESSAGE, u32::from(kind)],
                    );
                }
            }
        }
        if typed_call!(crate::facegen::FAMILY, 0x0066_2a80, crate::facegen::ninode::get_apply_rot_to_parent(e, crate::word_as(state))).into_ret().u8() == 2 {
            flags |= 0x1000;
        }
        if movement != 0
            && e.vcall(movement, 0x34, &args![]).u32() == 9
            && !typed_call!(crate::ai::FAMILY, 0x0097_e310, crate::ai::methods::combatcontroller_get_step(e, crate::word_as(movement))).into_ret().bool()
            && !typed_call!(crate::scene::FAMILY, 0x0066_6f00, crate::scene::tree_model::is_instance(e, crate::word_as(movement))).into_ret().bool()
        {
            flags |= 0x400;
        }
        typed_call!(crate::ai::FAMILY, 0x009a_ad00, crate::ai::components::combatworldstate_set_stride(e, crate::word_as(this), crate::word_as(1u32), crate::word_as(flags)));
        typed_call!(crate::ai::FAMILY, 0x009a_ad00, crate::ai::components::combatworldstate_set_stride(e, crate::word_as(this), crate::word_as(2u32), crate::word_as(!flags)));

        let threat = typed_call!(crate::forms::FAMILY, 0x0064_4790, crate::forms::fields::combatformulas_read_f32_at_80(e, crate::word_as(state))).into_ret().f64();
        let setting = typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(THREAT_SETTING))).into_ret().u32();
        // `FLD` the setting, `FCOMP` the stored `double`, `TEST AH,5`/`JP`.
        let above = x87_m32(e.mem.u32(setting)) < threat;
        typed_call!(crate::ai::FAMILY, 0x009a_ad00, crate::ai::components::combatworldstate_set_stride(e, crate::word_as(this), crate::word_as(0xeu32), crate::word_as(u32::from(above))));
        let word = typed_call!(crate::magic::FAMILY, 0x0040_7820, crate::magic::effect_setting::effect_shader(e, crate::word_as(state))).into_ret().u32();
        typed_call!(crate::ai::FAMILY, 0x009a_ad00, crate::ai::components::combatworldstate_set_stride(e, crate::word_as(this), crate::word_as(8u32), crate::word_as(u32::from(word != 0))));
        if target == 0 {
            typed_call!(crate::ai::FAMILY, 0x009a_ad00, crate::ai::components::combatworldstate_set_stride(e, crate::word_as(this), crate::word_as(3u32), crate::word_as(1u32)));
        } else {
            let value = typed_call!(crate::ai::FAMILY, 0x0097_ee90, crate::ai::run_0097ee60::fn_0097ee90(e, crate::word_as(state))).into_ret().u8();
            typed_call!(crate::ai::FAMILY, 0x009a_ad00, crate::ai::components::combatworldstate_set_stride(e, crate::word_as(this), crate::word_as(4u32), crate::word_as(u32::from(value))));
            let value = typed_call!(crate::ai::FAMILY, 0x0099_8980, crate::ai::combat_procedures::combatstate_test_time_stamp_elapsed(e, crate::word_as(state))).into_ret().bool()
                && !typed_call!(crate::ai::FAMILY, 0x008b_3c10, crate::ai::actor_pathing::waiting_for_path(e, crate::word_as(state))).into_ret().bool();
            typed_call!(crate::ai::FAMILY, 0x009a_ad00, crate::ai::components::combatworldstate_set_stride(e, crate::word_as(this), crate::word_as(5u32), crate::word_as(u32::from(value))));
            let value = typed_call!(crate::ai::FAMILY, 0x008b_3c90, crate::ai::actor_pathing::stop_movement_next_update(e, crate::word_as(state))).into_ret().u8();
            typed_call!(crate::ai::FAMILY, 0x009a_ad00, crate::ai::components::combatworldstate_set_stride(e, crate::word_as(this), crate::word_as(6u32), crate::word_as(u32::from(value))));
            let value = typed_call!(crate::ai::FAMILY, 0x008b_3c10, crate::ai::actor_pathing::waiting_for_path(e, crate::word_as(state))).into_ret().u8();
            typed_call!(crate::ai::FAMILY, 0x009a_ad00, crate::ai::components::combatworldstate_set_stride(e, crate::word_as(this), crate::word_as(7u32), crate::word_as(u32::from(value))));
            let stamp = typed_call!(crate::ai::FAMILY, 0x0097_fae0, crate::ai::lifecycle::combatcontroller_initialize_field_94(e, crate::word_as(state), crate::word_as(ebp - 0x98))).addr();
            let elapsed = typed_call!(crate::cell_refs::FAMILY, 0x0043_5e00, crate::cell_refs::reference_updates::extradataobjects_query(e, crate::word_as(stamp))).into_ret().f64();
            let setting = typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(DETECTION_TIME_SETTING))).into_ret().u32();
            let above = x87_m32(e.mem.u32(setting)) < elapsed;
            typed_call!(crate::ai::FAMILY, 0x009a_ad00, crate::ai::components::combatworldstate_set_stride(e, crate::word_as(this), crate::word_as(3u32), crate::word_as(u32::from(above))));
            let flushed = typed_call!(crate::ai::FAMILY, 0x009a_ad40, crate::ai::fields::combatworldstate_read_u8_at_73(e, crate::word_as(Ptr::<()>::new(state)))).into_ret().bool();
            typed_call!(crate::ai::FAMILY, 0x009a_ad00, crate::ai::components::combatworldstate_set_stride(e, crate::word_as(this), crate::word_as(9u32), crate::word_as(u32::from(flushed))));
        }
        let weapon = typed_call!(crate::ai::FAMILY, 0x008a_1710, crate::ai::actor_update::current_weapon(e, crate::word_as(attacker))).into_ret().u32();
        let kind = if weapon != 0 {
            typed_call!(crate::forms::FAMILY, 0x0052_2c80, crate::forms::component_queries::tes_object_weap_get_combat_weapon_type(e, crate::word_as(weapon))).into_ret().u32()
        } else {
            6
        };
        let mut weapon_type = kind;
        if weapon != 0 && weapon != typed_call!(crate::ai::FAMILY, 0x0097_c150, crate::ai::components::combatactions_get_stride_2(e, crate::word_as(state), crate::word_as(kind))).into_ret().u32() {
            weapon_type = 7;
        }
        typed_call!(crate::ai::FAMILY, 0x009a_ad00, crate::ai::components::combatworldstate_set_stride(e, crate::word_as(this), crate::word_as(0xbu32), crate::word_as(weapon_type)));
        typed_call!(crate::ai::FAMILY, 0x009a_ad20, crate::ai::combatworldstate::fn_009aad20(e, crate::word_as(this), crate::word_as(0xffff_0018), crate::word_as(weapon_type)));
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, attacker));
        let value = if e.vcall(process, 0x454, &args![]).bool() {
            weapon_type
        } else {
            7
        };
        typed_call!(crate::ai::FAMILY, 0x009a_ad00, crate::ai::components::combatworldstate_set_stride(e, crate::word_as(this), crate::word_as(10u32), crate::word_as(value)));
        let value = typed_call!(crate::ai::FAMILY, 0x009e_32d0, crate::ai::fields::detailedactorpathhandler_read_u32_at_38(e, crate::word_as(state))).into_ret().u32();
        typed_call!(crate::ai::FAMILY, 0x009a_ad00, crate::ai::components::combatworldstate_set_stride(e, crate::word_as(this), crate::word_as(0xcu32), crate::word_as(value)));
        for item in 0..5u32 {
            if typed_call!(crate::ai::FAMILY, 0x0097_cfc0, crate::ai::components::combatactions_get_stride_3(e, crate::word_as(state), crate::word_as(item))).into_ret().u32() != 0 {
                typed_call!(crate::ai::FAMILY, 0x009a_ad20, crate::ai::combatworldstate::fn_009aad20(e, crate::word_as(this), crate::word_as(0xffff_0016), crate::word_as(item + 0x11)));
                break;
            }
        }
        let value = typed_call!(crate::ai::FAMILY, 0x008d_8160, crate::ai::records::middle_high_process_get_desired_target(e, crate::word_as(state))).addr();
        typed_call!(crate::ai::FAMILY, 0x009a_ad00, crate::ai::components::combatworldstate_set_stride(e, crate::word_as(this), crate::word_as(0xdu32), crate::word_as(value)));
        for item in 0..2u32 {
            if typed_call!(crate::ai::FAMILY, 0x0097_d110, crate::ai::components::combatactions_get_stride_4(e, crate::word_as(state), crate::word_as(item))).into_ret().u32() == 0 {
                continue;
            }
            let timer = typed_call!(crate::ai::FAMILY, 0x009a_ad60, crate::ai::methods::combatworldstate_get_stride(e, crate::word_as(Ptr::<()>::new(state)), crate::word_as(item))).into_ret().u32();
            if !typed_call!(crate::ai::FAMILY, 0x008d_7f80, crate::ai::process_actions::highprocess_test_clock(e, crate::word_as(timer))).into_ret().bool() {
                continue;
            }
            let mut applies = false;
            match item + 0x11 {
                0x11 => {
                    let health = typed_call!(crate::ai::FAMILY, 0x0089_3590, crate::ai::actor_p3::actor_get_health_percentage(e, crate::word_as(attacker))).into_ret().f64();
                    let percent = x87_mul(health, e.global::<f64>(PERCENT));
                    let setting = typed_call!(crate::multibound::FAMILY, 0x0043_d4d0, crate::multibound::getters::setting_value(e, crate::word_as(HEALTH_PERCENT_SETTING))).into_ret().u32();
                    let limit = f64::from(e.mem.i32(setting));
                    // `FILD`, `FCOMP` the stored `double`, `TEST AH,0x41`:
                    // only an ordered "above" applies.
                    if limit > percent {
                        applies = true;
                    }
                }
                0x12 => applies = true,
                _ => {}
            }
            if applies {
                typed_call!(crate::ai::FAMILY, 0x009a_ad20, crate::ai::combatworldstate::fn_009aad20(e, crate::word_as(this), crate::word_as(0xffff_0017), crate::word_as(item + 0x11)));
                break;
            }
        }
        let value = typed_call!(crate::ai::FAMILY, 0x009a_1380, crate::ai::combat_behavior::combatstate_test_c_current_confidence(e, crate::word_as(state))).into_ret().u8();
        typed_call!(crate::ai::FAMILY, 0x009a_ad00, crate::ai::components::combatworldstate_set_stride(e, crate::word_as(this), crate::word_as(0xfu32), crate::word_as(u32::from(value))));
        if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, group)) != 0 {
            let value = typed_call!(crate::ai::FAMILY, 0x0098_a310, crate::ai::operations::combatgroup_query_i_group_strategy_assignment(e, crate::word_as(group), crate::word_as(attacker))).into_ret().u32();
            typed_call!(crate::ai::FAMILY, 0x009a_ad00, crate::ai::components::combatworldstate_set_stride(e, crate::word_as(this), crate::word_as(0x13u32), crate::word_as(value)));
        }
        let mut permissions = typed_call!(crate::forms::FAMILY, 0x0051_6bf0, crate::forms::fields::tesobjectcont_read_u32_at_90(e, crate::word_as(state))).into_ret().u32();
        if typed_call!(crate::ai::FAMILY, 0x0097_ef30, crate::ai::methods::get_offset_3(e, crate::word_as(group))).into_ret().bool() {
            permissions |= 0x10000;
        }
        if typed_call!(crate::facegen::FAMILY, 0x009a_0240, crate::facegen::ninode::get_fixed_normals(e, crate::word_as(controller))).into_ret().bool() {
            permissions |= 0x20000;
        }
        let keeps = target != 0 && {
            let base = typed_call!(crate::extra_data::FAMILY, 0x0041_81e0, crate::extra_data::access::save_form(e, crate::word_as(target))).into_ret().u32();
            e.vcall(base.wrapping_add(0x30), 0x14, &args![]).bool()
        };
        if !keeps {
            permissions |= 0x40000;
        }
        typed_call!(crate::ai::FAMILY, 0x009a_ad00, crate::ai::components::combatworldstate_set_stride(e, crate::word_as(this), crate::word_as(0x12u32), crate::word_as(permissions)));
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x009a_a4e0,
            combat_world_state_array_update(Ptr<CombatWorldStateArray>, u32)
        ),
        entry!(
            0x009a_ad20,
            fn_009aad20(Ptr<CombatWorldStateArray>, u32, u32)
        ),
        entry!(
            0x009a_adc0,
            combat_world_state_array_is_true(Ptr<CombatWorldStateArray>, u32, u32) -> bool
        ),
    ]
}
