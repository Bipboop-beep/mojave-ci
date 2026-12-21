use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The player character pointer.
const PLAYER_POINTER: u32 = 0x011d_ea3c;
/// `0087f9f0` (`thiscall` on the player): the player's level (`AX`).
const PLAYER_LEVEL: u32 = 0x0087_f9f0;
/// `GamePlayFormulas::GetRequiredExperiencePoints` (engine map), `cdecl`:
/// level.
const REQUIRED_EXPERIENCE: u32 = 0x0064_8b50;

/// `004181e0` (`thiscall`): the reference's base object.
const GET_BASE_OBJECT: u32 = 0x0041_81e0;
/// `0047dfe0` (`thiscall` on the base object's +0x30 component, one word:
/// a level; no Xbox PDB name).
const BASE_DATA_SET_LEVEL_0047DFE0: u32 = 0x0047_dfe0;
/// `00464e10` (`thiscall` on the player; no Xbox PDB name): the object
/// whose `00559450` word is the progression data.
const PLAYER_PROGRESSION_00464E10: u32 = 0x0046_4e10;
/// `StatsMenu::UpdatePlayerName` and `StatsMenu::UpdatePlayerTitle`
/// (engine map; no stack words).
const UPDATE_PLAYER_NAME: u32 = 0x007d_f4e0;
const UPDATE_PLAYER_TITLE: u32 = 0x007d_f5d0;

// Typed from 008d5300
/// `CharacterProgression::ForceLevel` (Xbox PDB; `RET 4`): nothing when
/// `level` is the player's level (the 16-bit level zero-extended, compared
/// with all 32 bits). Otherwise, with the progression data (the
/// `00559450` word of `00464e10(player)`): the player's experience (actor
/// value 0x18, value owner +0xA4, slot +8) is moved to the experience
/// `level - 1` needs (`00648b50`) through the player's slot +0x3A8 (the
/// difference, with the data's byte +8 set for the call), the data's byte
/// +0 is cleared and its +4 becomes the experience `level + 1` needs; the
/// level's low 16 bits go to `0047dfe0` on the base object's +0x30
/// component, then [`fn_008d5270`] and `StatsMenu::UpdatePlayerName` /
/// `UpdatePlayerTitle`.
pub fn character_progression_force_level(e: &mut Engine, this: Ptr, level: u32) {
    let player = e.global::<u32>(PLAYER_POINTER);
    let current_level = typed_call!(
        crate::ai::FAMILY,
        0x0087_f9f0,
        crate::ai::actor_core_values::base_calculated_level(e, crate::word_as(player))
    )
    .into_ret()
    .u16();
    if level == u32::from(current_level) {
        return;
    }
    let player = e.global::<u32>(PLAYER_POINTER);
    let holder = typed_call!(
        crate::forms::FAMILY,
        0x0046_4e10,
        crate::forms::fields::tesdatahandler_member_address_at_878(e, crate::word_as(player))
    )
    .addr();
    let data = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
    let player = e.global::<u32>(PLAYER_POINTER);
    let experience = e.vcall(player.wrapping_add(0xa4), 8, &args![0x18u32]).u32();
    // JIP LN NVSE's "Fix SetLevel XP" (step 3.9-GE, PLAN-3.9 G23) at `0x8D535F` passes the
    // level itself (`push eax` for `sub eax, 1; push eax`): the seam answers the level to ask.
    // One load while the patches are off.
    let asked = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(0x008d_535f, &[level])
    } else {
        None
    };
    let asked = asked.unwrap_or(level.wrapping_sub(1));
    let required = typed_call!(
        crate::forms::FAMILY,
        0x0064_8b50,
        crate::forms::actor_forms::game_play_formulas_get_required_experience_points(
            e,
            crate::word_as(asked)
        )
    )
    .into_ret()
    .u32();
    let difference = required.wrapping_sub(experience);
    e.mem.set_u8(data.wrapping_add(8), 1);
    let player = e.global::<u32>(PLAYER_POINTER);
    e.vcall(player, 0x3a8, &args![0x18u32, difference, 0u32]);
    e.mem.set_u8(data.wrapping_add(8), 0);
    e.mem.set_u8(data, 0);
    let next = typed_call!(
        crate::forms::FAMILY,
        0x0064_8b50,
        crate::forms::actor_forms::game_play_formulas_get_required_experience_points(
            e,
            crate::word_as(level.wrapping_add(1))
        )
    )
    .into_ret()
    .u32();
    e.mem.set_u32(data.wrapping_add(4), next);
    let player = e.global::<u32>(PLAYER_POINTER);
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(player))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::forms::FAMILY,
        0x0047_dfe0,
        crate::forms::actor_base_data::set_level(
            e,
            crate::word_as(base.wrapping_add(0x30)),
            crate::word_as(level & 0xffff)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x008d_5270,
        crate::ai::methods::falloutcharacterprogression_update_player_level(
            e,
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_f4e0,
        crate::interface::stats_menu::stats_menu_update_player_name(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_f5d0,
        crate::interface::stats_menu::stats_menu_update_player_title(e)
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x008d_5300,
        character_progression_force_level(Ptr, u32)
    )]
}
