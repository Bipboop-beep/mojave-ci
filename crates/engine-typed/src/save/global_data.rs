//! `BGSSaveLoadGlobalData` (`fallout_misc/bgssaveloadglobaldata.rs`): the per-type save, load,
//! init, finish and revert dispatchers of the save's global data, the location data around the
//! player, the globals and effects maps, and the small `NiTMap<TESGlobal *, bool>` they use.
//!
//! Each function keeps the translation's body and call structure: a callee the translation calls
//! plainly is called plainly here too, the rest by address with `e.call`, and the leaf family's
//! short helpers with `typed_call!`. The few float paths follow the translation's x87 helpers,
//! so they round as the exe does.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_m32, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, typed_call, Engine, Ret};

/// `SaveGameWarning` (`00845cc0`, `cdecl`, format and arguments).
const SAVE_GAME_WARNING: u32 = 0x0084_5cc0;
/// "SAVELOAD: Unknown global data type %i in SaveGlobalData()".
const UNKNOWN_TYPE_WARNING: u32 = 0x0107_f5a4;
/// The `TES` singleton pointer.
const TES: u32 = 0x011d_ea10;
/// The player singleton pointer (`PlayerCharacter*`).
const PLAYER: u32 = 0x011d_ea3c;
/// The `TESDataHandler` singleton pointer.
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The `ProcessLists` object (passed by address).
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// The `CombatManager` singleton pointer.
const COMBAT_MANAGER: u32 = 0x011f_1958;
/// The `BGSSaveLoadGame` singleton pointer.
const SAVE_LOAD_GAME: u32 = 0x011d_df38;

/// The data-type save handlers of `0084bcd0`.
const MISC_STATS_SAVE: u32 = 0x004d_5fa0;
// `0078d6b0` (`cdecl`, the buffer; loading-menu unit).
// `TESGlobal`'s value getter (`00526ac0`; result in ST0).

// ---- The load side's handlers ----------------------------------------------
const MISC_STATS_LOAD_GAME: u32 = 0x004d_6020;
const UNKNOWN_LOAD_TYPE: u32 = 0x0107_f5e0;
const UNKNOWN_INIT_TYPE: u32 = 0x0107_f61c;
const UNKNOWN_FINISH_TYPE: u32 = 0x0107_f658;
const UNKNOWN_REVERT_TYPE: u32 = 0x0107_f698;
const MISC_STATS_REVERT: u32 = 0x004d_60c0;
/// `__RTDynamicCast` (`00ec43fb`, `cdecl`: object, offset, source type, target type, by
/// reference) and its type descriptors.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const CAST_SOURCE_TYPE: u32 = 0x0118_3028;
const CAST_GLOBAL_TYPE: u32 = 0x0118_3ad4;
const CAST_IMAGE_SPACE_MODIFIER_TYPE: u32 = 0x0118_62b8;
const CAST_WORLD_SPACE_TYPE: u32 = 0x0118_3fd0;
const CAST_REFERENCE_TYPE: u32 = 0x0118_41cc;
/// The `NiTMapBase<.., TESGlobal *, bool>` and `NiTMap<TESGlobal *, bool>` vtables.
const GLOBAL_MAP_BASE_VTABLE: u32 = 0x0107_f734;
const GLOBAL_MAP_VTABLE: u32 = 0x0107_f714;
const EFFECT_TIME: u32 = 0x011c_3c08;

// Typed from 0084bcd0
/// `BGSSaveLoadGlobalData::SaveGlobalData` (Xbox PDB; `cdecl (type, buffer)`): saves one global
/// data type into the save buffer and answers true; an unknown type is reported and answers
/// false.
pub fn bgs_save_load_global_data_save_global_data(e: &mut Engine, kind: u32, buffer: u32) -> bool {
    match kind {
        0 => {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004d_5fa0,
                crate::forms::miscstats::fn_004d5fa0(e, crate::word_as(buffer))
            );
        }
        1 => engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_c490,
            bgs_save_load_global_data_save_location_data(e, buffer)
        ),
        2 => {
            let tes: u32 = e.global(TES);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_9490,
                crate::cell_refs::tes_p2::tes_save_game_ov2(
                    e,
                    crate::word_as(tes),
                    crate::word_as(buffer)
                )
            );
        }
        3 => engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_cc90,
            bgs_save_load_global_data_save_globals(e, buffer)
        ),
        4 => {
            typed_call!(
                crate::ai::FAMILY,
                0x0097_5840,
                crate::ai::process_lists::processlists_save_game_ov2(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(buffer)
                )
            );
        }
        5 => {
            let manager: u32 = e.global(COMBAT_MANAGER);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0099_32d0,
                crate::ai::combat_decisions::combat_manager_save_game(
                    e,
                    crate::word_as(manager),
                    crate::word_as(buffer)
                )
            );
        }
        6 => {
            typed_call!(
                crate::interface::FAMILY,
                0x0070_66d0,
                crate::interface::interface_cpp_p2::fn_007066d0(e, crate::word_as(buffer))
            );
        }
        7 => engine_core::typed_call!(crate::save::FAMILY, 0x0084_cf30, fn_0084cf30(e, buffer)),
        8 => {
            let sky = typed_call!(
                crate::game_update::FAMILY,
                0x0046_dd00,
                crate::game_update::cell_frame::sky_instance(e)
            );
            engine_core::typed_call!(
                crate::sky::FAMILY,
                0x0063_eb70,
                crate::sky::state::save_to_buffer(e, sky, buffer)
            );
        }
        9 => {
            typed_call!(
                crate::forms::FAMILY,
                0x0066_e6d0,
                crate::forms::actorcause::actor_cause_save_actor_causes_list(
                    e,
                    crate::word_as(buffer)
                )
            );
        }
        10 => {
            typed_call!(
                crate::audio::FAMILY,
                0x0083_66e0,
                crate::audio::radio::fn_008366e0(e, crate::word_as(buffer))
            );
        }
        11 => {
            typed_call!(
                crate::main_unit::FAMILY,
                0x0082_ec40,
                crate::main_unit::methods::fallout_audio_save_game(e, crate::word_as(buffer))
            );
        }
        1000 => {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_34f0,
                crate::dispatch::refs::nothing_2(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(buffer)
                )
            );
        }
        _ => {
            e.call(SAVE_GAME_WARNING, &args![UNKNOWN_TYPE_WARNING, kind]);
            return false;
        }
    }
    true
}

// Typed from 0084c490
/// `BGSSaveLoadGlobalData::SaveLocationData` (Xbox PDB; `cdecl (buffer)`): saves the data
/// handler's word at +0x208, the current worldspace as a form id, the `TES` words at +0x24 and
/// +0x28, the player's worldspace (or `008d6f30`'s form) as a form id and the three words at
/// `00436aa0`'s address, then runs `0078d6b0(buffer)`.
pub fn bgs_save_load_global_data_save_location_data(e: &mut Engine, buffer: u32) {
    e.with_stack(0x1c, |e, locals| {
        let base = locals.addr();
        let handler: u32 = e.global(DATA_HANDLER);
        let word = engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_c580,
            fn_0084c580(e, Ptr::new(handler))
        );
        e.mem.set_u32(base + 8, word);
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(base + 8),
                4u32,
                0u32
            )
        );
        let tes: u32 = e.global(TES);
        let world = typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(tes))
        );
        typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(world), 0u32)
        );
        let tes: u32 = e.global(TES);
        let first = crate::forms::unplaced_a_005::read_word_24(e, tes);
        e.mem.set_u32(base + 0xc, first);
        let tes: u32 = e.global(TES);
        let second = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tes));
        e.mem.set_u32(base + 4, second);
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(base + 0xc),
                4u32,
                0u32
            )
        );
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(base + 4),
                4u32,
                0u32
            )
        );
        let player: u32 = e.global(PLAYER);
        let mut world = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(player)
            )
        );
        if world == 0 {
            let player: u32 = e.global(PLAYER);
            world = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
            );
        }
        typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(world), 0u32)
        );
        let player: u32 = e.global(PLAYER);
        let source = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_6aa0,
            crate::dispatch::refs::position(e, crate::word_as(player))
        )
        .addr();
        for i in 0..3 {
            let value = e.mem.u32(source.wrapping_add(4 * i));
            e.mem.set_u32(base + 0x10 + 4 * i, value);
        }
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(base + 0x10),
                0xcu32,
                0u32
            )
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0078_d6b0,
            crate::interface::framed::loadingmenu_update_process_value(e, crate::word_as(buffer))
        );
    });
}

// Typed from 0084c580
/// The word at +0x208 (`thiscall`; no Xbox PDB name; called on the data handler).
pub fn fn_0084c580(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x208))
}

// Typed from 0084cc90
/// `BGSSaveLoadGlobalData::SaveGlobals` (Xbox PDB; `cdecl (buffer)`): a variable-sized count
/// followed by, for each global of the data handler's list that `00549580` does not skip, its
/// form id and its value as a `float`.
pub fn bgs_save_load_global_data_save_globals(e: &mut Engine, buffer: u32) {
    let handler: u32 = e.global(DATA_HANDLER);
    let mut node = typed_call!(
        crate::forms::FAMILY,
        0x0046_1190,
        crate::forms::unplaced_members::member_e8(e, crate::word_as(handler))
    );
    let mut count = 0u32;
    let start = typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    );
    e.with_stack(4, |e, value| {
        while node != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let global = e.mem.u32(slot);
            if global != 0
                && !typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_9580,
                    crate::cell_refs::fields::tesobjectcell_test_bit_6_at_8(
                        e,
                        crate::word_as(global)
                    )
                )
            {
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_5df0,
                    crate::save::refs::save_form_id(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(global),
                        0u32
                    )
                );
                let v = engine_core::typed_call!(crate::multibound::FAMILY, 0x0052_6ac0, crate::multibound::bsmultiboundcapsule::fn_00526ac0(e,crate::word_as(global)); registers global).f64();
                e.mem.set_u32(value.addr(), x87_store32(v));
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_5e50,
                    crate::save::savegame_buffer::save_bytes(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(value),
                        4u32,
                        0u32
                    )
                );
                count = count.wrapping_add(1);
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    });
    typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count),
            crate::word_as(start)
        )
    );
}

// Typed from 0084cf30
/// Saves global data type 7 (`cdecl (buffer)`; no Xbox PDB name): a variable-sized count followed
/// by, for each entry of `TES`'s `0043b5d0` list whose object exists, lacks bit 0 of +0x18 and has
/// a vtable +0x94 object, that object's `float` at +0xC, the `float` at `011c96fc` less
/// `0047c860` of it, and `00441110` of it as a form id.
pub fn fn_0084cf30(e: &mut Engine, buffer: u32) {
    let mut count = 0u32;
    let start = typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    );
    let tes: u32 = e.global(TES);
    let mut node = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b5d0,
        crate::dispatch::scene::loaded_lock(e, crate::word_as(tes))
    )
    .addr();
    e.with_stack(8, |e, locals| {
        let base = locals.addr();
        while node != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
            if object != 0
                && !engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0084_d050,
                    fn_0084d050(e, Ptr::new(object))
                )
            {
                let inner = e.vcall(object, 0x94, &args![]).u32();
                if inner != 0 {
                    let first = typed_call!(
                        crate::scripts::FAMILY,
                        0x0084_d030,
                        crate::scripts::run::float_at_c(e, crate::word_as(inner))
                    );
                    e.mem.set_u32(base + 4, x87_store32(first));
                    typed_call!(
                        crate::save::FAMILY,
                        0x0086_5e50,
                        crate::save::savegame_buffer::save_bytes(
                            e,
                            crate::word_as(buffer),
                            crate::word_as(base + 4),
                            4u32,
                            0u32
                        )
                    );
                    let now = typed_call!(
                        crate::game_update::FAMILY,
                        0x0052_9990,
                        crate::game_update::image_space::clock(e)
                    );
                    let then = f64::from(typed_call!(
                        crate::forms::FAMILY,
                        0x0047_c860,
                        crate::forms::actor_base_data::karma(e, crate::word_as(inner))
                    ));
                    e.mem.set_u32(base, x87_store32(x87_sub(now, then)));
                    typed_call!(
                        crate::save::FAMILY,
                        0x0086_5e50,
                        crate::save::savegame_buffer::save_bytes(
                            e,
                            crate::word_as(buffer),
                            crate::word_as(base),
                            4u32,
                            0u32
                        )
                    );
                    let form = typed_call!(
                        crate::pathing::FAMILY,
                        0x0044_1110,
                        crate::pathing::location::world_space(e, crate::word_as(inner))
                    );
                    typed_call!(
                        crate::save::FAMILY,
                        0x0086_5df0,
                        crate::save::refs::save_form_id(
                            e,
                            crate::word_as(buffer),
                            crate::word_as(form),
                            0u32
                        )
                    );
                    count = count.wrapping_add(1);
                }
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    });
    typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count),
            crate::word_as(start)
        )
    );
}

// Typed from 0084d050
/// Whether bit 0 of the word at +0x18 is set (`thiscall`; no Xbox PDB name).
pub fn fn_0084d050(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(0x18)) & 1 != 0
}

// Typed from 0084d310
pub fn fn_0084d310(e: &mut Engine, this: Ptr, key: u32, value: u8) {
    let map = this.addr();
    let bucket = e.vcall(map, 4, &args![key]).u32();
    let buckets = e.mem.u32(map.wrapping_add(8));
    let mut node = e.mem.u32(buckets.wrapping_add(bucket.wrapping_mul(4)));
    while node != 0 {
        let node_key = e.mem.u32(node.wrapping_add(4));
        if e.vcall(map, 8, &args![key, node_key]).bool() {
            e.mem.set_u8(node.wrapping_add(8), value);
            return;
        }
        node = e.mem.u32(node);
    }
    let node = e.vcall(map, 0x14, &args![]).u32();
    e.vcall(map, 0xc, &args![node, key, u32::from(value)]);
    let slot = e
        .mem
        .u32(map.wrapping_add(8))
        .wrapping_add(bucket.wrapping_mul(4));
    let head = e.mem.u32(slot);
    e.mem.set_u32(node, head);
    let slot = e
        .mem
        .u32(map.wrapping_add(8))
        .wrapping_add(bucket.wrapping_mul(4));
    e.mem.set_u32(slot, node);
    let count = e.mem.u32(map.wrapping_add(0xc));
    e.mem.set_u32(map.wrapping_add(0xc), count.wrapping_add(1));
}

// Typed from 0084c270
pub fn fn_0084c270(e: &mut Engine, flag: u8) {
    typed_call!(
        crate::save::FAMILY,
        0x0084_c2a0,
        crate::save::global_data::fn_0084c2a0(e, 0u32, 0xcu32, crate::word_as(u32::from(flag)))
    );
    typed_call!(
        crate::save::FAMILY,
        0x0084_c2a0,
        crate::save::global_data::fn_0084c2a0(
            e,
            0x3e8u32,
            0x3e9u32,
            crate::word_as(u32::from(flag))
        )
    );
}

// Typed from 0084be40
/// `BGSSaveLoadGlobalData::LoadGlobalData` (Xbox PDB; `cdecl (type, buffer)`): loads one global
/// data type and answers true; an unknown type is reported and answers false.
pub fn bgs_save_load_global_data_load_global_data(e: &mut Engine, kind: u32, buffer: u32) -> bool {
    match kind {
        0 => {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004d_6020,
                crate::forms::miscstats::misc_stat_manager_load_game(e, crate::word_as(buffer))
            );
        }
        1 => engine_core::typed_call!(crate::save::FAMILY, 0x0084_c5a0, fn_0084c5a0(e, buffer)),
        2 => {
            let tes: u32 = e.global(TES);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_95e0,
                crate::cell_refs::tes_p2::tes_load_game(
                    e,
                    crate::word_as(tes),
                    crate::word_as(buffer)
                )
            );
        }
        3 => engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_cd40,
            bgs_save_load_global_data_load_globals(e, buffer)
        ),
        4 => {
            typed_call!(
                crate::ai::FAMILY,
                0x0097_5930,
                crate::ai::process_lists::processlists_load_game(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(buffer)
                )
            );
        }
        5 => {
            let manager: u32 = e.global(COMBAT_MANAGER);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0099_3440,
                crate::ai::combat_behavior::combat_manager_load_game(
                    e,
                    crate::word_as(manager),
                    crate::word_as(buffer)
                )
            );
        }
        6 => {
            typed_call!(
                crate::interface::FAMILY,
                0x0070_6860,
                crate::interface::interface_cpp_p2::interface_load_game(e, crate::word_as(buffer))
            );
        }
        7 => engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_d070,
            bgs_save_load_global_data_load_effects(e, buffer)
        ),
        8 => {
            let sky = typed_call!(
                crate::game_update::FAMILY,
                0x0046_dd00,
                crate::game_update::cell_frame::sky_instance(e)
            );
            typed_call!(
                crate::sky::FAMILY,
                0x0063_ecb0,
                crate::sky::state::load_sky(e, sky, buffer)
            );
        }
        9 => {
            typed_call!(
                crate::forms::FAMILY,
                0x0066_e750,
                crate::forms::actorcause::actor_cause_load_actor_causes_list(
                    e,
                    crate::word_as(buffer)
                )
            );
        }
        10 => {
            typed_call!(
                crate::audio::FAMILY,
                0x0083_68b0,
                crate::audio::radio::fallout_radio_load_game(e, crate::word_as(buffer))
            );
        }
        11 => {
            typed_call!(
                crate::main_unit::FAMILY,
                0x0082_ec60,
                crate::main_unit::methods::fallout_audio_load_game(e, crate::word_as(buffer))
            );
        }
        1000 => {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_34f0,
                crate::dispatch::refs::nothing_2(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(buffer)
                )
            );
        }
        _ => {
            e.call(SAVE_GAME_WARNING, &args![UNKNOWN_LOAD_TYPE, kind]);
            return false;
        }
    }
    true
}

/// Runs `per_type(type, &buffer)` for each type from `first` below `end` with a
/// `BGSLoadGameBuffer` local (`008646b0`, destroyed by `008646f0`).
fn for_each_type(e: &mut Engine, first: u32, end: u32, per_type: impl Fn(&mut Engine, u32, u32)) {
    e.with_stack(0x10, |e, buffer| {
        typed_call!(
            crate::save::FAMILY,
            0x0086_46b0,
            crate::save::load_game_buffer::construct(e, crate::word_as(buffer))
        );
        let mut kind = first;
        while kind < end {
            per_type(e, kind, buffer.addr());
            kind = kind.wrapping_add(1);
        }
        typed_call!(
            crate::save::FAMILY,
            0x0086_46f0,
            crate::save::load_game_buffer::fn_008646f0(e, crate::word_as(buffer))
        );
    });
}

// Typed from 0084bfb0
/// Initialises the global data types from `first` below `end` (unnamed in the engine map;
/// `cdecl`): `0084c030` on each with a `BGSLoadGameBuffer` local.
pub fn fn_0084bfb0(e: &mut Engine, first: u32, end: u32) {
    for_each_type(e, first, end, |e, kind, buffer| {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_c030,
            fn_0084c030(e, kind, buffer)
        );
    });
}

// Typed from 0084c030
/// Initialises one global data type before a load (`cdecl (type, buffer)`): 4, 5, 9 and 10 run
/// their handler and answer true; 0..=3, 6..=8, 11 and 1000 answer false; other types are
/// reported and answer false.
pub fn fn_0084c030(e: &mut Engine, kind: u32, buffer: u32) -> bool {
    match kind {
        4 => {
            typed_call!(
                crate::ai::FAMILY,
                0x0097_5af0,
                crate::ai::process_lists::fn_00975af0(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(buffer)
                )
            );
            true
        }
        5 => {
            let manager: u32 = e.global(COMBAT_MANAGER);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0099_3600,
                crate::ai::combat_decisions::combat_manager_init_load_game(
                    e,
                    crate::word_as(manager),
                    crate::word_as(buffer)
                )
            );
            true
        }
        9 => {
            typed_call!(
                crate::forms::FAMILY,
                0x0066_e810,
                crate::forms::actorcause::actor_cause_init_load_actor_causes_list(
                    e,
                    crate::word_as(buffer)
                )
            );
            true
        }
        10 => {
            typed_call!(
                crate::audio::FAMILY,
                0x0083_6af0,
                crate::audio::radio::fallout_radio_init_load_game(e, crate::word_as(buffer))
            );
            true
        }
        0..=3 | 6..=8 | 11 | 1000 => false,
        _ => {
            e.call(SAVE_GAME_WARNING, &args![UNKNOWN_INIT_TYPE, kind]);
            false
        }
    }
}

// Typed from 0084c110
/// Finishes loading the global data types from `first` below `end` (unnamed in the engine map;
/// `cdecl`): `0084c190` on each with a `BGSLoadGameBuffer` local.
pub fn fn_0084c110(e: &mut Engine, first: u32, end: u32) {
    for_each_type(e, first, end, |e, kind, buffer| {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_c190,
            fn_0084c190(e, kind, buffer)
        );
    });
}

// Typed from 0084c190
/// Finishes loading one global data type (`cdecl (type, buffer)`): 2, 5, 6 and 10 run their
/// handler and answer true; 0, 1, 3, 4, 7..=9, 11 and 1000 answer false; other types are
/// reported and answer false.
pub fn fn_0084c190(e: &mut Engine, kind: u32, buffer: u32) -> bool {
    match kind {
        2 => {
            let tes: u32 = e.global(TES);
            typed_call!(crate::cell_refs::FAMILY, 0x0045_9750, crate::cell_refs::tes_p2::fn_00459750(e, crate::word_as(tes)); words tes; unused buffer);
            true
        }
        5 => {
            let manager: u32 = e.global(COMBAT_MANAGER);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0099_3790,
                crate::ai::combat_behavior::combatmanager_invoke_group_count(
                    e,
                    crate::word_as(manager),
                    crate::word_as(buffer)
                )
            );
            true
        }
        6 => {
            typed_call!(crate::interface::FAMILY, 0x0070_6a90, crate::interface::interface_cpp_p2::interface_finish_load_game(e); words buffer);
            true
        }
        10 => {
            typed_call!(
                crate::audio::FAMILY,
                0x0083_6e20,
                crate::audio::radio::fallout_radio_finish_load_game(e, crate::word_as(buffer))
            );
            true
        }
        0 | 1 | 3 | 4 | 7..=9 | 11 | 1000 => false,
        _ => {
            e.call(SAVE_GAME_WARNING, &args![UNKNOWN_FINISH_TYPE, kind]);
            false
        }
    }
}

// Typed from 0084c2a0
/// Reverts the global data types from `first` below `end` (unnamed in the engine map; `cdecl`:
/// first, end, a flag byte): `0084c330` on each with a `BGSLoadGameBuffer` local and the flag
/// zero-extended.
pub fn fn_0084c2a0(e: &mut Engine, first: u32, end: u32, flag: u8) {
    for_each_type(e, first, end, |e, kind, buffer| {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_c330,
            fn_0084c330(e, kind, buffer, flag)
        );
    });
}

// Typed from 0084c330
/// Reverts one global data type (`cdecl`: type, buffer, a flag byte): the jump table's handlers
/// answer true; 1, 8 and type 3 without the flag answer false; other types are reported and
/// answer false.
pub fn fn_0084c330(e: &mut Engine, kind: u32, buffer: u32, flag: u8) -> bool {
    match kind {
        0 => {
            engine_core::typed_call!(crate::forms::FAMILY, 0x004d_60c0, crate::forms::run_004d60c0::fn_004d60c0(e); words buffer);
            true
        }
        2 => {
            let tes: u32 = e.global(TES);
            typed_call!(crate::cell_refs::FAMILY, 0x0045_9840, crate::cell_refs::tes_p2::fn_00459840(e, crate::word_as(tes)); words tes; unused buffer);
            true
        }
        3 => {
            if flag != 0 {
                engine_core::typed_call!(crate::save::FAMILY, 0x0084_ced0, fn_0084ced0(e));
                true
            } else {
                false
            }
        }
        4 => {
            typed_call!(
                crate::ai::FAMILY,
                0x0097_5b60,
                crate::ai::process_lists::fn_00975b60(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(buffer)
                )
            );
            true
        }
        5 => {
            let manager: u32 = e.global(COMBAT_MANAGER);
            typed_call!(
                crate::ai::FAMILY,
                0x0099_3800,
                crate::ai::lifecycle::combatmanager_invoke_in_order(
                    e,
                    crate::word_as(manager),
                    crate::word_as(buffer)
                )
            );
            true
        }
        6 => {
            typed_call!(crate::interface::FAMILY, 0x0070_6ae0, crate::interface::interface_cpp_p2::fn_00706ae0(e); words buffer);
            true
        }
        7 => {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_d160,
                bgs_save_load_global_data_revert_effects(e)
            );
            true
        }
        9 => {
            typed_call!(crate::dispatch::FAMILY, 0x0066_e910, crate::dispatch::forward::forward_11(e); words buffer);
            true
        }
        10 => {
            typed_call!(crate::audio::FAMILY, 0x0083_6ef0, crate::audio::radio::fallout_radio_revert(e); words buffer);
            true
        }
        11 => {
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words buffer);
            true
        }
        1000 => {
            typed_call!(
                crate::ai::FAMILY,
                0x0097_5c50,
                crate::ai::process_lists::fn_00975c50(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(buffer)
                )
            );
            true
        }
        1 | 8 => false,
        _ => {
            e.call(SAVE_GAME_WARNING, &args![UNKNOWN_REVERT_TYPE, kind]);
            false
        }
    }
}

/// `0084c5a0`'s remaining callees.
const POSITION_PLAYER: u32 = 0x0093_c200;
const CENTER_ON_CELL: u32 = 0x0093_db60;
const BORDER_OBJECT: u32 = 0x011e_08e0;
const HANDLER_CELL_AT: u32 = 0x0046_1c20;
const STRING_TEXT: u32 = 0x0040_8da0;
const QUEST_DEBUG_FORMAT: u32 = 0x0107_f6e4;
const PATCH_DEBUG_TEXT: u32 = 0x0107_f6d4;
const PLAYER_QUEST_WORD: u32 = 0xe4c;
const START_REFERENCE_SETTING: u32 = 0x011d_e25c;
const DEFAULT_WORLD_SPACE_ID: u32 = 0x000d_a726;
const HANDLER_NEW_CELL: u32 = 0x0046_1330;
const GARBAGE_CLEAR_ALL: u32 = 0x0086_8d70;

/// `PlayerCharacter::PositionPlayer` (or `PositionPlayerExterior`) on the player with the three
/// position words at `position`, the three words at `00430830`'s address of `source`, the cell
/// or world space and `last`.
fn position_player_at(
    e: &mut Engine,
    function: u32,
    source: u32,
    position: [u32; 3],
    place: u32,
    last: u32,
) {
    let other = typed_call!(
        crate::extra_data::FAMILY,
        0x0043_0830,
        crate::extra_data::objects::angles_of(e, crate::word_as(source))
    );
    let r = [
        e.mem.u32(other),
        e.mem.u32(other.wrapping_add(4)),
        e.mem.u32(other.wrapping_add(8)),
    ];
    let player: u32 = e.global(PLAYER);
    e.call(
        function,
        &args![
            player,
            position[0],
            position[1],
            position[2],
            r[0],
            r[1],
            r[2],
            place,
            last
        ],
    );
}

// Typed from 0084c5a0
/// Loads global data type 1, the location (`cdecl (buffer)`): reads the saved location words and
/// either positions the player in a cell or world space, or falls back to the start reference or
/// a default cell; the save-load flag bits 0x20 and 0x40 mark those paths.
pub fn fn_0084c5a0(e: &mut Engine, buffer: u32) {
    e.with_stack(0x80, |e, frame| {
        let ebp = frame.addr() + 0x80;
        let first_word = ebp - 0x18;
        let x_at = ebp - 0x14;
        let y_at = ebp - 0x1c;
        let position = ebp - 0xc;
        let point = ebp - 0x44;
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(first_word),
                4u32
            )
        );
        let id = typed_call!(
            crate::save::FAMILY,
            0x0086_48a0,
            crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
        );
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        let world = e
            .call(
                DYNAMIC_CAST,
                &args![form, 0u32, CAST_SOURCE_TYPE, CAST_WORLD_SPACE_TYPE, 0u32],
            )
            .u32();
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(x_at),
                4u32
            )
        );
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(y_at),
                4u32
            )
        );
        let id = typed_call!(
            crate::save::FAMILY,
            0x0086_48a0,
            crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
        );
        let location = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(position),
                0xcu32
            )
        );
        typed_call!(crate::interface::FAMILY, 0x0078_d770, crate::interface::framed::loadingmenu_update_load_form_id(e, crate::word_as(buffer)));
        let saved_position = |e: &Engine| {
            [
                e.mem.u32(position),
                e.mem.u32(position.wrapping_add(4)),
                e.mem.u32(position.wrapping_add(8)),
            ]
        };
        let mut placed = true;
        if location == 0 {
            placed = false;
        } else if u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(location))
        )) == 0x39
        {
            let player: u32 = e.global(PLAYER);
            if typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
            ) != location
            {
                let player: u32 = e.global(PLAYER);
                let p = saved_position(e);
                position_player_at(e, POSITION_PLAYER, player, p, location, 0);
            }
            if world != 0 {
                let tes: u32 = e.global(TES);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_8200,
                    crate::cell_refs::tes_p2::tes_set_world_space(
                        e,
                        crate::word_as(tes),
                        crate::word_as(world)
                    )
                );
            }
            let tes: u32 = e.global(TES);
            let x = e.mem.u32(x_at);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_37c0,
                crate::dispatch::refs::set_date(e, crate::word_as(tes), crate::word_as(x))
            );
            let tes: u32 = e.global(TES);
            let y = e.mem.u32(y_at);
            typed_call!(
                crate::forms::FAMILY,
                0x0061_cc40,
                crate::forms::records::set_tes_response_p_next(
                    e,
                    crate::word_as(tes),
                    crate::word_as(y)
                )
            );
        } else if u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(location))
        )) == 0x41
        {
            if world != 0 {
                let tes: u32 = e.global(TES);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_8200,
                    crate::cell_refs::tes_p2::tes_set_world_space(
                        e,
                        crate::word_as(tes),
                        crate::word_as(world)
                    )
                );
            }
            let space = location;
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_6260,
                crate::cell_refs::records::tes_world_space_get_has_border_region(
                    e,
                    crate::word_as(space)
                )
            ) {
                let byte_at = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_8d60,
                    crate::game_update::readers::setting_byte(e, crate::word_as(BORDER_OBJECT))
                );
                if e.mem.u8(byte_at) != 0
                    && !typed_call!(crate::cell_refs::FAMILY, 0x0058_8d10, crate::cell_refs::reference_updates::tesworldspace_test_region_point_build_xy(e, crate::word_as(space), crate::word_as(position)))
                {
                    placed = false;
                }
            }
            if placed {
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
                let x = (e.mem.u32(x_at) << 12) as i32;
                e.mem.set_u32(point, x87_store32(f64::from(x)));
                let y = (e.mem.u32(y_at) << 12) as i32;
                e.mem
                    .set_u32(point.wrapping_add(4), x87_store32(f64::from(y)));
                e.mem.set_u32(point.wrapping_add(8), 0);
                let tes: u32 = e.global(TES);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_2580,
                    crate::cell_refs::tes::tes_update_current_grid_cell(
                        e,
                        crate::word_as(tes),
                        crate::word_as(point),
                        0u8
                    )
                );
                let tes: u32 = e.global(TES);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_7d70,
                    crate::cell_refs::tes_p2::fn_00457d70(
                        e,
                        crate::word_as(tes),
                        1u8,
                        crate::word_as(location),
                        0u8
                    )
                );
                let x_bits = x87_quiet_bits(e.mem.u32(position));
                let cell_x = (typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d90,
                    crate::crt::game_wrappers::round_to_int(e, crate::word_as(x_bits))
                ) >> 12) as u32;
                let y_bits = x87_quiet_bits(e.mem.u32(position.wrapping_add(4)));
                let cell_y = (typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d90,
                    crate::crt::game_wrappers::round_to_int(e, crate::word_as(y_bits))
                ) >> 12) as u32;
                let handler: u32 = e.global(DATA_HANDLER);
                let mut cell = e
                    .call(
                        HANDLER_CELL_AT,
                        &args![handler, cell_x, cell_y, space, 0u32],
                    )
                    .u32();
                if cell == 0
                    || typed_call!(
                        crate::multibound::FAMILY,
                        0x0054_5cb0,
                        crate::multibound::getters::cell_3d(e, crate::word_as(cell))
                    ) == 0
                {
                    let player: u32 = e.global(PLAYER);
                    if typed_call!(
                        crate::ai_queries::FAMILY,
                        0x008d_6f30,
                        crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
                    ) != 0
                    {
                        let player: u32 = e.global(PLAYER);
                        let parent = typed_call!(
                            crate::ai_queries::FAMILY,
                            0x008d_6f30,
                            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
                        );
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_ca90, crate::cell_refs::scene_effects::tes_object_cell_remove_reference(e, crate::word_as(parent), crate::word_as(player)));
                    }
                    let tes: u32 = e.global(TES);
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0045_4450,
                        crate::cell_refs::tes::fn_00454450(
                            e,
                            crate::word_as(tes),
                            crate::word_as(point)
                        )
                    );
                    let handler: u32 = e.global(DATA_HANDLER);
                    cell = e
                        .call(
                            HANDLER_CELL_AT,
                            &args![handler, cell_x, cell_y, space, 1u32],
                        )
                        .u32();
                }
                if cell != 0 {
                    let save_load: u32 = e.global(SAVE_LOAD_GAME);
                    engine_core::typed_call!(
                        crate::save::FAMILY,
                        0x0084_cbf0,
                        fn_0084cbf0(e, Ptr::new(save_load), 1)
                    );
                    let player: u32 = e.global(PLAYER);
                    let p = saved_position(e);
                    position_player_at(e, POSITION_PLAYER, player, p, cell, 0);
                    let save_load: u32 = e.global(SAVE_LOAD_GAME);
                    engine_core::typed_call!(
                        crate::save::FAMILY,
                        0x0084_cbf0,
                        fn_0084cbf0(e, Ptr::new(save_load), 0)
                    );
                } else {
                    placed = false;
                }
            }
        } else {
            placed = false;
        }
        if !placed {
            let save_load: u32 = e.global(SAVE_LOAD_GAME);
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_cc40,
                fn_0084cc40(e, Ptr::new(save_load), 1)
            );
            let handler: u32 = e.global(DATA_HANDLER);
            let mut node = typed_call!(
                crate::game_update::FAMILY,
                0x0045_5600,
                crate::game_update::scripts::quest_list(e, crate::word_as(handler))
            );
            while node != 0 {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                if e.mem.u32(slot) == 0 {
                    break;
                }
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let id = typed_call!(
                    leaf::FAMILY,
                    0x0084_e3a0,
                    leaf::word_at_c(e, e.mem.u32(slot))
                );
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let text = e
                    .call(STRING_TEXT, &args![e.mem.u32(slot).wrapping_add(0x30)])
                    .u32();
                fn_0084cbd0(e, QUEST_DEBUG_FORMAT, &[text, id]);
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0048_cee0,
                    crate::forms::component_parts::string_part_length(
                        e,
                        crate::word_as(e.mem.u32(slot).wrapping_add(0x30))
                    )
                ) > 8
                {
                    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                    let text = e
                        .call(STRING_TEXT, &args![e.mem.u32(slot).wrapping_add(0x30)])
                        .u32();
                    if (engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_7750, crate::crt::unplaced_b_g5::strstr(e, crate::word_as(text), crate::word_as(PATCH_DEBUG_TEXT)))).addr() != 0 {
                        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                        let player: u32 = e.global(PLAYER);
                        let quest = e.mem.u32(slot);
                        e.mem.set_u32(player.wrapping_add(PLAYER_QUEST_WORD), quest);
                        break;
                    }
                }
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
            let player: u32 = e.global(PLAYER);
            typed_call!(crate::ai::FAMILY, 0x0095_f530, crate::ai::operations::playercharacter_invoke_uc_controls_disabled(e, crate::word_as(player), 0u8, crate::word_as(0xffu32)); words player, 0u32, 0xffu32);
            let text = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(
                    e,
                    crate::word_as(START_REFERENCE_SETTING)
                )
            );
            let id = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::crt::FAMILY,
                0x00ec_8d08,
                crate::crt::text::strtol(e, crate::word_as(text), 0u32, crate::word_as(0x10u32))
            ))
            .u32();
            let form = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            );
            let reference = e
                .call(
                    DYNAMIC_CAST,
                    &args![form, 0u32, CAST_SOURCE_TYPE, CAST_REFERENCE_TYPE, 0u32],
                )
                .u32();
            if reference != 0 {
                let source = e.vcall(reference, 0x1f4, &args![]).u32();
                let p = [
                    e.mem.u32(source),
                    e.mem.u32(source.wrapping_add(4)),
                    e.mem.u32(source.wrapping_add(8)),
                ];
                let other = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0043_0830,
                    crate::extra_data::objects::angles_of(e, crate::word_as(reference))
                );
                let r = [
                    e.mem.u32(other),
                    e.mem.u32(other.wrapping_add(4)),
                    e.mem.u32(other.wrapping_add(8)),
                ];
                let cell = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
                );
                let space = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5d70, crate::cell_refs::reference_streams::tes_object_refr_get_world_space(e, crate::word_as(reference)));
                placed = true;
                if space != 0 {
                    let player: u32 = e.global(PLAYER);
                    typed_call!(crate::ai::FAMILY, 0x0093_cce0, crate::ai::components::player_character_position_player_exterior(e, crate::word_as(player), crate::word_as(p[0]), crate::word_as(p[1]), crate::word_as(p[2]), crate::word_as(r[0]), crate::word_as(r[1]), crate::word_as(r[2]), crate::word_as(space), true); words player, p[0], p[1], p[2], r[0], r[1], r[2], space, 1u32);
                } else if cell != 0 {
                    let player: u32 = e.global(PLAYER);
                    engine_core::typed_call!(crate::ai::FAMILY, 0x0093_c200, crate::ai::player_character::player_character_position_player(e, crate::word_as(player), crate::word_as(p[0]), crate::word_as(p[1]), crate::word_as(p[2]), crate::word_as(r[0]), crate::word_as(r[1]), crate::word_as(r[2]), crate::word_as(cell), crate::word_as(1u32)));
                } else {
                    placed = false;
                }
            }
            if !placed {
                let form = typed_call!(
                    crate::forms::FAMILY,
                    0x0048_39c0,
                    crate::forms::tesform::form_by_id(e, crate::word_as(DEFAULT_WORLD_SPACE_ID))
                );
                let space = e
                    .call(
                        DYNAMIC_CAST,
                        &args![form, 0u32, CAST_SOURCE_TYPE, CAST_WORLD_SPACE_TYPE, 0u32],
                    )
                    .u32();
                if space != 0 {
                    let minus_18 = (-0x12i32) as u32;
                    let mut cell = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_75a0, crate::cell_refs::world_terrain::get_cell_from_cell_coord(e, crate::word_as(space), crate::word_as(minus_18), crate::word_as(0u32)))).u32();
                    if cell == 0 {
                        cell = typed_call!(crate::cell_refs::FAMILY, 0x0058_5b30, crate::cell_refs::reference_queries::tes_world_space_load_cell(e, crate::word_as(space), crate::word_as(minus_18), crate::word_as(0u32))).addr();
                    }
                    if cell == 0 {
                        cell = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_75a0, crate::cell_refs::world_terrain::get_cell_from_cell_coord(e, crate::word_as(space), crate::word_as(0u32), crate::word_as(0u32)))).u32();
                    }
                    if cell == 0 {
                        cell = typed_call!(crate::cell_refs::FAMILY, 0x0058_5b30, crate::cell_refs::reference_queries::tes_world_space_load_cell(e, crate::word_as(space), crate::word_as(0u32), crate::word_as(0u32))).addr();
                    }
                    if cell == 0 {
                        let handler: u32 = e.global(DATA_HANDLER);
                        cell = e
                            .call(HANDLER_NEW_CELL, &args![handler, 0u32, 0u32, 0u32, space])
                            .u32();
                    }
                    if cell != 0 {
                        let player: u32 = e.global(PLAYER);
                        engine_core::typed_call!(crate::ai::FAMILY, 0x0093_db60, crate::ai::player_character::player_character_center_on_cell(e, crate::word_as(player), crate::word_as(0u32), crate::word_as(cell)));
                    }
                }
            }
        }
        let tes: u32 = e.global(TES);
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_39a0,
            crate::game_update::tes_helpers::reset(e, crate::word_as(tes), 1u8, 0u8)
        );
        e.call(GARBAGE_CLEAR_ALL, &args![0u32]);
        engine_core::typed_call!(
            crate::garbage::FAMILY,
            0x00c4_59d0,
            crate::garbage::deferred::flush(e, false)
        );
    });
}

/// A print (unnamed in the engine map; variadic `cdecl`: a format and its values):
/// `00ecbe60(format, the values' list)`, whose `EAX` it passes on.
pub fn fn_0084cbd0(e: &mut Engine, format: u32, values: &[u32]) -> u32 {
    let size = (4 * crate::crt::small(values.len())).max(4);
    e.with_stack(size, |e, list| {
        for (i, value) in values.iter().enumerate() {
            e.mem
                .set_u32(list.addr() + 4 * crate::crt::small(i), *value);
        }
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_be60,
            crate::crt::misc5::vprintf(e, crate::word_as(format), crate::word_as(list))
        )
    })
}

// Typed from 0084cbd0
/// [`fn_0084cbd0`] in the uniform form: the format, then any number of values.
pub fn print_entry(e: &mut Engine, words: &[u32]) -> Ret {
    assert!(!words.is_empty(), "0084cbd0 needs its format word");
    Ret {
        eax: fn_0084cbd0(e, words[0], &words[1..]),
        ..Ret::default()
    }
}

// Typed from 0084cbf0
/// Sets (`set` non-zero) or clears bit 0x20 of the word at +0x244 (called on the
/// `BGSSaveLoadGame` singleton; `RET 4`).
pub fn fn_0084cbf0(e: &mut Engine, this: Ptr, set: u8) {
    let flags = e.mem.u32(this.addr().wrapping_add(0x244));
    let flags = if set != 0 {
        flags | 0x20
    } else {
        flags & 0xffff_ffdf
    };
    e.mem.set_u32(this.addr().wrapping_add(0x244), flags);
}

// Typed from 0084cc40
/// Sets (`set` non-zero) or clears bit 0x40 of the word at +0x244 (called on the
/// `BGSSaveLoadGame` singleton; `RET 4`).
pub fn fn_0084cc40(e: &mut Engine, this: Ptr, set: u8) {
    let flags = e.mem.u32(this.addr().wrapping_add(0x244));
    let flags = if set != 0 {
        flags | 0x40
    } else {
        flags & 0xffff_ffbf
    };
    e.mem.set_u32(this.addr().wrapping_add(0x244), flags);
}

// Typed from 0084cd40
/// `BGSSaveLoadGlobalData::LoadGlobals` (Xbox PDB; `cdecl (buffer)`): every global of the data
/// handler's list goes into a local map; then for each saved global (a form id, a `float`) the
/// value is set unless `00549580` answers true, and the global leaves the map; the globals left
/// that are not skipped are added to the reconstruct map; the map is destroyed.
pub fn bgs_save_load_global_data_load_globals(e: &mut Engine, buffer: u32) {
    let save_load: u32 = e.global(SAVE_LOAD_GAME);
    let reconstruct = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, save_load));
    e.with_stack(0x48, |e, frame| {
        let ebp = frame.addr() + 0x48;
        let map = ebp - 0x20;
        let value_at = ebp - 0x38;
        let position_at = ebp - 0x10;
        let key_at = ebp - 0x44;
        let byte_at = ebp - 0x3d;
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_d240,
            fn_0084d240(e, Ptr::new(map), 0x25)
        );
        let handler: u32 = e.global(DATA_HANDLER);
        let mut node = typed_call!(
            crate::forms::FAMILY,
            0x0046_1190,
            crate::forms::unplaced_members::member_e8(e, crate::word_as(handler))
        );
        while node != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let global = e.mem.u32(slot);
            if global != 0 {
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0084_d310,
                    fn_0084d310(e, Ptr::new(map), global, 1)
                );
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        let count = typed_call!(
            crate::save::FAMILY,
            0x0086_4a60,
            crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
        );
        let mut index = 0u32;
        while index < count {
            let id = typed_call!(
                crate::save::FAMILY,
                0x0086_48a0,
                crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
            );
            let form = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            );
            let global = e
                .call(
                    DYNAMIC_CAST,
                    &args![form, 0u32, CAST_SOURCE_TYPE, CAST_GLOBAL_TYPE, 0u32],
                )
                .u32();
            e.mem.set_u32(value_at, 0);
            typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(value_at),
                    4u32
                )
            );
            if global != 0 {
                if !typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_9580,
                    crate::cell_refs::fields::tesobjectcell_test_bit_6_at_8(
                        e,
                        crate::word_as(global)
                    )
                ) {
                    let value = x87_quiet_bits(e.mem.u32(value_at));
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0046_dce0,
                        crate::forms::fields::tesdatahandler_write_f32_at_24(
                            e,
                            crate::word_as(global),
                            crate::word_as(value)
                        )
                    );
                }
                typed_call!(
                    crate::ai::FAMILY,
                    0x0040_5430,
                    crate::ai::combat_threat_map::remove_at(
                        e,
                        crate::word_as(map),
                        crate::word_as(global)
                    )
                );
            }
            index = index.wrapping_add(1);
        }
        let position = typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(map))
        );
        e.mem.set_u32(position_at, position);
        while e.mem.u32(position_at) != 0 {
            e.mem.set_u32(key_at, 0);
            e.mem.set_u8(byte_at, 0);
            typed_call!(
                crate::ai::FAMILY,
                0x0096_a400,
                crate::ai::playercharacter_p4::fn_0096a400(
                    e,
                    crate::word_as(map),
                    crate::word_as(position_at),
                    crate::word_as(key_at),
                    crate::word_as(byte_at)
                )
            );
            let global = e.mem.u32(key_at);
            if !typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_9580,
                crate::cell_refs::fields::tesobjectcell_test_bit_6_at_8(e, crate::word_as(global))
            ) {
                let global = e.mem.u32(key_at);
                engine_core::typed_call!(crate::main_unit::FAMILY, 0x0084_3630, crate::main_unit::resource_management::bgs_reconstruct_forms_in_all_files_map_add_form(e, crate::word_as(reconstruct), crate::word_as(global), crate::word_as(0u32)));
            }
        }
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_d3f0,
            fn_0084d3f0(e, Ptr::new(map))
        );
    });
}

// Typed from 0084ced0
/// Reverting global data type 3 (`cdecl`, no words): every global of the data handler's list is
/// added to the reconstruct map (`007af430` of `*011ddf38`) with
/// `BGSReconstructFormsInAllFilesMap::AddForm(global, 0)`.
pub fn fn_0084ced0(e: &mut Engine) {
    let save_load: u32 = e.global(SAVE_LOAD_GAME);
    let reconstruct = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, save_load));
    let handler: u32 = e.global(DATA_HANDLER);
    let mut node = typed_call!(
        crate::forms::FAMILY,
        0x0046_1190,
        crate::forms::unplaced_members::member_e8(e, crate::word_as(handler))
    );
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let global = e.mem.u32(slot);
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_3630,
            crate::main_unit::resource_management::bgs_reconstruct_forms_in_all_files_map_add_form(
                e,
                crate::word_as(reconstruct),
                crate::word_as(global),
                crate::word_as(0u32)
            )
        );
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 0084d070
/// `BGSSaveLoadGlobalData::LoadEffects` (Xbox PDB; `cdecl (buffer)`): for each saved effect, a
/// `float` (0 first), a second `float` (0 unless the buffer's version is at least 14), and a form
/// id cast to a modifier; a found modifier is triggered and a new instance gets
/// `006694c0(*011c3c08 - second)`.
pub fn bgs_save_load_global_data_load_effects(e: &mut Engine, buffer: u32) {
    let count = typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    e.with_stack(0x1c, |e, frame| {
        let ebp = frame.addr() + 0x1c;
        let first_at = ebp - 0xc;
        let second_at = ebp - 0x14;
        let mut index = 0u32;
        while index < count {
            e.mem.set_u32(first_at, 0);
            typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(first_at),
                    4u32
                )
            );
            e.mem.set_u32(second_at, 0);
            let version = e.vcall(buffer, 0, &args![]).u8();
            if version >= 0xe {
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_4980,
                    crate::save::load_game_buffer::load_raw(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(second_at),
                        4u32
                    )
                );
            }
            let id = typed_call!(
                crate::save::FAMILY,
                0x0086_48a0,
                crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
            );
            let form = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            );
            let modifier = e
                .call(
                    DYNAMIC_CAST,
                    &args![
                        form,
                        0u32,
                        CAST_SOURCE_TYPE,
                        CAST_IMAGE_SPACE_MODIFIER_TYPE,
                        0u32
                    ],
                )
                .u32();
            if modifier != 0 {
                let first = x87_quiet_bits(e.mem.u32(first_at));
                let instance = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0052_99a0,
                    crate::cell_refs::scene_effects::form_trigger(
                        e,
                        crate::word_as(modifier),
                        crate::word_as(first),
                        crate::word_as(0u32)
                    )
                ))
                .u32();
                if instance != 0 {
                    let now = x87_load32(e.global::<u32>(EFFECT_TIME));
                    let age = x87_store32(x87_sub(now, x87_m32(e.mem.u32(second_at))));
                    typed_call!(
                        crate::scene::FAMILY,
                        0x0066_94c0,
                        crate::scene::tree_geometry::set_rustle_scale(
                            e,
                            crate::word_as(instance),
                            crate::word_as(x87_quiet_bits(age))
                        )
                    );
                }
            }
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 0084d160
/// `BGSSaveLoadGlobalData::RevertEffects` (Xbox PDB; `cdecl`, no words): the two reverts and the
/// object's; then over `TES`'s list, an entry whose object lacks bit 0 of +0x18 is removed (with a
/// smart pointer) and the walk goes on at the same node, else it gets `0063f790(0.0)` and the
/// walk steps to the next node.
pub fn bgs_save_load_global_data_revert_effects(e: &mut Engine) {
    typed_call!(
        crate::forms::FAMILY,
        0x004e_0870,
        crate::forms::methods::initialize_globals(e)
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004d_efb0,
        crate::scene::unplaced_a_004::splatter_reset(e)
    );
    let object = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_a190,
        crate::cell_refs::tes_p2::fn_0045a190(e)
    );
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c5_0930,
        crate::particles::manager::reset(e, engine_core::Ptr::new(object))
    );
    let tes: u32 = e.global(TES);
    let mut node = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b5d0,
        crate::dispatch::scene::loaded_lock(e, crate::word_as(tes))
    )
    .addr();
    e.with_stack(4, |e, pointer| {
        while node != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
            if object != 0
                && !engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0084_d050,
                    fn_0084d050(e, Ptr::new(object))
                )
            {
                typed_call!(
                    crate::animation::FAMILY,
                    0x0063_3c90,
                    crate::animation::queued::pointer_init(
                        e,
                        crate::word_as(pointer),
                        crate::word_as(object)
                    )
                );
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0063_1620,
                    crate::pathing::obstacle_containers::obstacle_list_remove(
                        e,
                        crate::word_as(node),
                        crate::word_as(pointer)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_cec0,
                    crate::dispatch::refs::release_held(e, crate::word_as(pointer))
                );
                continue;
            }
            if object != 0 {
                typed_call!(
                    crate::sky::FAMILY,
                    0x0063_f790,
                    crate::sky::runs::store_float_at_0c(
                        e,
                        crate::word_as(object),
                        crate::word_as(0u32)
                    )
                );
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    });
}

// Typed from 0084d240
/// The `NiTMap<TESGlobal *, bool>` constructor (`RET 4`): `0084d2a0(count)`, then the vtable.
/// Answers `this`.
pub fn fn_0084d240(e: &mut Engine, this: Ptr, bucket_count: u32) -> Ptr {
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_d2a0,
        fn_0084d2a0(e, this, bucket_count)
    );
    e.mem.set_u32(this.addr(), GLOBAL_MAP_VTABLE);
    this
}

// Typed from 0084d270
pub fn ni_t_map_global_bool_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(crate::save::FAMILY, 0x0084_d3f0, fn_0084d3f0(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0084d2a0
/// The `NiTMapBase<.., TESGlobal *, bool>` constructor (`RET 4`): the vtable, the bucket count at
/// +4, 0 at +0xC, a bucket table of `4 * count` bytes (`00aa1070`) at +8, zeroed (`00403d30`).
/// Answers `this`.
pub fn fn_0084d2a0(e: &mut Engine, this: Ptr, bucket_count: u32) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, GLOBAL_MAP_BASE_VTABLE);
    e.mem.set_u32(t.wrapping_add(4), bucket_count);
    e.mem.set_u32(t.wrapping_add(0xc), 0);
    let bytes = e.mem.u32(t.wrapping_add(4)) << 2;
    let table = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(bytes))
    ))
    .u32();
    e.mem.set_u32(t.wrapping_add(8), table);
    let bytes = e.mem.u32(t.wrapping_add(4)) << 2;
    let table = e.mem.u32(t.wrapping_add(8));
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(table),
            crate::word_as(0u32),
            crate::word_as(bytes)
        )
    );
    this
}

// Typed from 0084d3f0
/// The `NiTMap<TESGlobal *, bool>` destructor: its vtable, the map emptied (`00438af0`), then
/// the base destructor `0084d450`.
pub fn fn_0084d3f0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), GLOBAL_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(crate::save::FAMILY, 0x0084_d450, fn_0084d450(e, this));
}

// Typed from 0084d450
/// The `NiTMapBase<.., TESGlobal *, bool>` destructor: its vtable, the map emptied (`00438af0`),
/// the bucket table (+8) freed (`00aa10f0`).
pub fn fn_0084d450(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), GLOBAL_MAP_BASE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let table = e.mem.u32(this.addr().wrapping_add(8));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(table))
    );
}

// Typed from 0084d480
pub fn ni_t_map_base_global_bool_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(crate::save::FAMILY, 0x0084_d450, fn_0084d450(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}
