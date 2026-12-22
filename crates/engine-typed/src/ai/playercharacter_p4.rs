//! `PlayerCharacter` (its Xbox PDB source unit), part 4: the functions from `00967aa0` up to
//! `0096a7b0` in `FalloutNV.exe` 1.4.0.525, over the translation in `engine-fallout-ai`'s
//! `playercharacter_p4`.
//!
//! **Threads and floats.** The player character's code runs on main and the AI threads; the
//! family's row is [`Threads::Both`](engine_core::typed::Threads::Both) and the tests compare under
//! both control words. The floats are moved, compared, or a single x87 operation on floats; a value
//! that depends on the thread's precision is computed as the translation does (in `f64`, rounded
//! to a float where the exe stores one).

use super::actor_magic::node_value as node_item;
use super::actor_update::list_next as node_next;
use super::FAMILY;
use crate::image;
use crate::native::to_float;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_step;
use engine_core::{args, typed_call, Engine};

// ---------------------------------------------------------------------------
// Globals

const PLAYER_POINTER: u32 = 0x011d_ea3c;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const CALENDAR: u32 = 0x011d_e7b8;
const COMBAT_MANAGER: u32 = 0x011f_1958;
const COMBAT_DIALOGUE_MANAGER: u32 = 0x011f_1708;
const TIMER_ACTIVE_FLAG: u32 = 0x011e_07ab;
const TIMER_START_SECONDS: u32 = 0x011e_07b4;
const LAST_VALUE_49: u32 = 0x011e_0d7c;
const LAST_VALUE_4A: u32 = 0x011e_0d78;
const LAST_VALUE_4B: u32 = 0x011e_0d74;
const NOW_VALUE_49: u32 = 0x011e_0d80;
const NOW_VALUE_4A: u32 = 0x011e_0d84;
const NOW_VALUE_4B: u32 = 0x011e_0d88;

const SETTING_COMBAT_RADIUS: u32 = 0x011c_e3a8;
const SETTING_LIMIT_49: u32 = 0x011d_0c48;
const SETTING_LIMIT_4B: u32 = 0x011d_1440;
const SETTING_LIMIT_4A: u32 = 0x011d_1014;
const SETTING_TIMER_SECONDS: u32 = 0x011d_3570;
const SETTING_TODDLER_TEXT: u32 = 0x011c_dd78;
const MESSAGE_FIRST: u32 = 0x011d_4474;
const MESSAGE_SECOND: u32 = 0x011d_28b0;
const MESSAGE_THIRD: u32 = 0x011d_4948;
const MESSAGE_FOURTH: u32 = 0x011d_2e50;
const MESSAGE_FIFTH: u32 = 0x011d_3e20;
const MESSAGE_SIXTH: u32 = 0x011d_20ac;
const MESSAGE_SEVENTH: u32 = 0x011d_4b10;
const MESSAGE_EIGHTH: u32 = 0x011d_47d4;

const DOUBLE_ZERO: u32 = 0x0101_2060;
const HARDCORE_DIVISOR: u32 = 0x0101_2638;
const MESSAGE_ICON: u32 = 0x0102_08a0;
const MESSAGE_TIME: u32 = 0x0101_62c0;
const SLEEP_TEST_DISTANCE: u32 = 0x0108_4d20;
const NEAREST_MARKER_START: u32 = 0x0101_6970;
const NEAREST_ACTOR_START: u32 = 0x0108_a8a0;

// ---------------------------------------------------------------------------
// Functions of other units

const TIME_IMPORT: u32 = 0x00fd_f060;
const FLOAT_TO_INT: u32 = 0x00ec_62c0;

const EXTRA_GET_CAN_NOT_WEAR: u32 = 0x0041_8b10;

const PROCESS_LISTS_ENTRIES: u32 = 0x0097_1fd0;
const PROCESS_LISTS_ACTOR_NODE: u32 = 0x0096_e290;

const LIST_NODE_CONSTRUCT: u32 = 0x0096_a2d0;
const EXTRA_DATA_LIST_CONSTRUCT: u32 = 0x0041_0360;

const PACKAGE_LOCATION_CONSTRUCTOR: u32 = 0x0067_f030;
const PACKAGE_TARGET_CONSTRUCTOR: u32 = 0x0067_ff70;
const PROCESS_LISTS_QUEUE_TARGET: u32 = 0x0097_3710;

const SHOW_MESSAGE: u32 = 0x0070_52f0;

const SETTING_INT_POINTER: u32 = 0x0043_d4d0;

const MAP_VTABLE: u32 = 0x0108_b474;
const HASH_TABLE_VTABLE: u32 = 0x0108_b494;
const ITEM_CHANGE_ARRAY_VTABLE: u32 = 0x0108_b4b4;
const AMMO_ARRAY_VTABLE: u32 = 0x0108_b4c8;
const TABLE_ARRAY_DERIVED_VTABLE: u32 = 0x0108_b4dc;
const CAPACITY_ARRAY_VTABLE: u32 = 0x0108_b4e4;

// ---------------------------------------------------------------------------
// Layout

image! {
    /// `PlayerCharacter` (Xbox PDB source unit), 0xE5C bytes on the Xbox; the PC size is not
    /// established, the code of this part reaches +0xE39. The fields of this part, at their PC
    /// offsets (0x10 lower than the PDB's, which are named in the comments).
    pub struct PlayerCharacter / PlayerCharacterImage: 0xe5c {
        0x000 padding_000: [u8; 0x68],
        /// The actor's process, the word at +0x68 (`008d8520` returns it).
        0x068 pProcess: Ptr,
        0x06c padding_06c: [u8; 0x190],
        /// The word `00973710`'s result is stored in.
        0x1fc field_01fc: u32,
        0x200 padding_200: [u8; 0x24],
        /// A pointer whose object has a word at +0x94.
        0x224 field_0224: Ptr,
        0x228 padding_228: [u8; 0x3e0],
        /// `bSpeaking` (Xbox PDB +0x618).
        0x608 bSpeaking: u8,
        0x609 padding_609: [u8; 0xb],
        /// `pInactiveListofCaravanCards` (Xbox PDB +0x624).
        0x614 pInactiveListofCaravanCards: Ptr,
        /// `pActiveListofCaravanCards` (Xbox PDB +0x628).
        0x618 pActiveListofCaravanCards: Ptr,
        0x61c padding_61c: [u8; 0x74],
        /// `p1stPersonAnimation` (Xbox PDB +0x6a0).
        0x690 p1stPersonAnimation: Ptr,
        0x694 padding_694: [u8; 0x128],
        /// `eHardcoreSetting` (Xbox PDB +0x7cc).
        0x7bc eHardcoreSetting: u32,
        0x7c0 padding_7c0: [u8; 5],
        /// `bIsYoung` (Xbox PDB +0x7d5).
        0x7c5 bIsYoung: u8,
        /// `bIsToddler` (Xbox PDB +0x7d6).
        0x7c6 bIsToddler: u8,
        0x7c7 padding_7c7: [u8; 0xd],
        /// `AudioMarkerList` (Xbox PDB +0x7e4): the head node embedded.
        0x7d4 AudioMarkerList: u32,
        0x7d8 padding_7d8: [u8; 4],
        /// `pClosestAudioMarkerInfo` (Xbox PDB +0x7ec).
        0x7dc pClosestAudioMarkerInfo: Ptr,
        0x7e0 padding_7e0: [u8; 0x584],
        /// `pCombatGroup` (Xbox PDB +0xd74).
        0xd64 pCombatGroup: Ptr,
        0xd68 padding_d68: [u8; 0x88],
        /// `bPlayerInCombat` (Xbox PDB +0xe00).
        0xdf0 bPlayerInCombat: u8,
        0xdf1 padding_df1: [u8; 3],
        /// `RockItLauncherAmmoList` (Xbox PDB +0xe04): the embedded `BSSimpleArray` head.
        0xdf4 RockItLauncherAmmoList: u32,
        0xdf8 padding_df8: [u8; 0xc],
        /// `fRockItLauncherAmmoWeight` (Xbox PDB +0xe14).
        0xe04 fRockItLauncherAmmoWeight: f32,
        0xe08 padding_e08: [u8; 0x30],
        /// `bAlwaysHardcore` (Xbox PDB +0xe48).
        0xe38 bAlwaysHardcore: u8,
        /// `bResetHardcoreTimers` (Xbox PDB +0xe49).
        0xe39 bResetHardcoreTimers: u8,
        0xe3a padding_e3a: [u8; 0x22],
    }
}

// ---------------------------------------------------------------------------
// Helpers

/// The count of a `BSSimpleArray`.
pub(crate) fn array_count(e: &mut Engine, array: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

/// Element `index` of a `BSSimpleArray` of pointers.
fn array_item(e: &mut Engine, array: u32, index: u32) -> u32 {
    let slot = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, array, index)
    );
    e.mem.u32(slot)
}

/// The number of an `ItemChange`.
fn item_number(e: &mut Engine, item: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item))
}

/// The `float` setting stored in the setting object.
fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let at = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    e.mem.f32(at)
}

/// The player pointer.
fn player(e: &Engine) -> Ptr<PlayerCharacter> {
    e.global(PLAYER_POINTER)
}

/// Allocates a block with `operator new` and runs `construct` on it unless the
/// allocation failed; 0 when it failed.
fn new_object(e: &mut Engine, size: u32, construct: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr();
    if block != 0 {
        e.call(construct, &args![block]).u32()
    } else {
        0
    }
}

/// Allocates and constructs an `ItemChange` (12 bytes) for `form` and
/// `number`; 0 when the allocation fails.
fn new_item_change(e: &mut Engine, form: u32, number: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0xcu32)
    )
    .addr();
    if block != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_c550,
            crate::forms::component_queries::item_change_item_change(
                e,
                crate::word_as(block),
                crate::word_as(form),
                crate::word_as(number)
            )
        )
        .addr()
    } else {
        0
    }
}

/// Allocates an `ExtraDataList` (0x20 bytes) and copies `source` into it for a
/// container, giving it `number` as its count.
fn new_extra_copy(e: &mut Engine, source: u32, number: u32) -> u32 {
    let list = new_object(e, 0x20, EXTRA_DATA_LIST_CONSTRUCT);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_2380,
        crate::extra_data::copy::duplicate_for_container(
            e,
            crate::word_as(list),
            crate::word_as(source)
        )
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_9ad0,
        crate::extra_data::access::set_count(e, crate::word_as(list), crate::word_as(number))
    );
    list
}

/// Appends `extra` to the extra data list of `item`, through the address of a
/// temporary holding it.
fn add_extra_to_item(e: &mut Engine, item: u32, extra: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), extra);
        let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
        crate::forms::unplaced_a_005::prepend(e, list, slot);
    });
}

/// The weight of one unit of `form` the way the game asks.
fn form_weight(e: &mut Engine, this: Ptr<PlayerCharacter>, form: u32) -> f64 {
    let flag = u8::from(typed_call!(
        crate::game_update::FAMILY,
        0x004d_1360,
        crate::game_update::readers::weight_mode_one(e, crate::word_as(this))
    ));
    engine_core::typed_call!(
        crate::forms::FAMILY, 0x0048_ebc0,
        crate::forms::record_values::form_weight(e, crate::word_as(form), crate::word_as(u32::from(flag)));
        registers form, u32::from(flag)
    ).f64()
}

/// `MiddleHighProcess::GetForceNextUpdate` of an actor.
fn force_next_update(e: &mut Engine, actor: u32) -> bool {
    (typed_call!(
        super::FAMILY,
        0x0056_6950,
        super::movement::force_next_update(e, crate::word_as(actor))
    ) != 0)
}

// ---------------------------------------------------------------------------
// Translations

// Typed from 00967aa0
/// Clears the player's byte at +0x608.
pub fn fn_00967aa0(e: &mut Engine) {
    let this = player(e);
    typed_call!(FAMILY, 0x0096_7ac0, fn_00967ac0(e, this, 0));
}

// Typed from 00967ac0
/// Stores a byte at +0x608 of the player.
pub fn fn_00967ac0(e: &mut Engine, this: Ptr<PlayerCharacter>, value: u8) {
    e.set(this, PlayerCharacter::bSpeaking, value);
}

// Typed from 00967ae0
/// `PlayerCharacter::IsPipboyActive` (Xbox PDB): true while the first person
/// animation plays animation group `0xe2` or `0xf0`, else whether the Pipboy
/// menu is open.
pub fn player_character_is_pipboy_active(e: &mut Engine, this: Ptr<PlayerCharacter>) -> bool {
    let animation = e.get(this, PlayerCharacter::p1stPersonAnimation);
    if !animation.is_null() {
        let sequence = typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                2u32
            )
        )
        .addr();
        if sequence != 0 {
            for group in [0xe2u32, 0xf0] {
                let sequence = typed_call!(
                    crate::animation::FAMILY,
                    0x0049_1040,
                    crate::animation::anim_object::current_sequence_of_group(
                        e,
                        crate::word_as(animation),
                        2u32
                    )
                )
                .addr();
                let inner = typed_call!(
                    crate::animation::FAMILY,
                    0x0048_f7f0,
                    crate::animation::anim_object::sequence_group(e, crate::word_as(sequence))
                )
                .addr();
                if typed_call!(
                    crate::animation::FAMILY,
                    0x005f_2420,
                    crate::animation::anim_group::kind(e, crate::word_as(inner))
                ) == group
                {
                    return true;
                }
            }
        }
    }
    (typed_call!(
        crate::interface::FAMILY,
        0x0070_5a00,
        crate::interface::interface_cpp::interface_is_in_pipboy_menu(e)
    ) != 0)
}

// Typed from 00967b70
/// Whether the inventory entry passes the player's usability test.
pub fn fn_00967b70(e: &mut Engine, this: Ptr<PlayerCharacter>, entry: Ptr) -> bool {
    let mut usable = true;
    let (form, list) = {
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
        let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
        (form, list)
    };
    let extra = if list != 0 { node_item(e, list) } else { 0 };
    if e.vcall(form, 0x94, &args![]).bool() {
        let kind = u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
        ));
        if (kind != 0x28
            && u32::from(typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
            )) != 0x18)
            || !typed_call!(
                crate::forms::FAMILY,
                0x0047_bcf0,
                crate::forms::fields::test_bit_7_at_100(e, crate::word_as(form))
            )
        {
            usable = false;
        }
    }
    if extra != 0 && e.call(EXTRA_GET_CAN_NOT_WEAR, &args![extra]).bool() {
        usable = false;
    }
    let health_extra = if extra != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0041_0220,
            crate::dispatch::extra::get_extra_data(
                e,
                crate::word_as(extra),
                crate::word_as(0x25u32)
            )
        )
        .addr()
    } else {
        0
    };
    let health = if health_extra != 0 {
        e.mem.f32(health_extra + 0xc)
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_73d0,
            crate::forms::methods::tes_health_form_get_form_health(e, crate::word_as(form))
        ) as f32
    };
    let entry_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
    let kind = u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(entry_form))
    ));
    match kind {
        0x18 | 0x28 => {
            if health <= 0.0 {
                usable = false;
            }
        }
        0x19 | 0x1d | 0x1e | 0x2f => {}
        0x1a => {
            if !typed_call!(
                crate::magic::FAMILY,
                0x0080_f7d0,
                crate::magic::projectiles::answers_true(
                    e,
                    crate::word_as(this),
                    crate::word_as(form),
                    crate::word_as(extra)
                )
            ) {
                usable = false;
            }
        }
        0x29 => {
            usable = true;
            let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
            let weapon = typed_call!(
                super::FAMILY,
                0x008a_1710,
                super::actor_update::current_weapon(e, crate::word_as(this))
            );
            if weapon == 0 || form == 0 {
                usable = false;
            } else {
                let first = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_4a00,
                    crate::forms::component_queries::query_argument(
                        e,
                        crate::word_as(weapon + 0xa4)
                    )
                );
                let list = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_4a40,
                    crate::forms::component_queries::query_argument_2(
                        e,
                        crate::word_as(weapon + 0xa4)
                    )
                );
                if first != form
                    && (list == 0
                        || engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0058_ff60,
                            crate::forms::record_values::bgs_list_form_get_item_index(
                                e,
                                crate::word_as(list),
                                crate::word_as(form)
                            )
                        ))
                        .i32()
                            == -1)
                {
                    usable = false;
                }
            }
        }
        _ => usable = false,
    }
    usable
}

// Typed from 00967da0
/// Gives up the player's fight with the other combat groups and returns how
/// many of their members it dealt with.
pub fn fn_00967da0(e: &mut Engine, this: Ptr<PlayerCharacter>) -> u32 {
    let mut handled = 0u32;
    let radius = setting_float(e, SETTING_COMBAT_RADIUS);
    let entries = e
        .call(PROCESS_LISTS_ENTRIES, &args![PROCESS_LISTS, radius])
        .u32();
    if entries == 0 {
        return 0;
    }
    let group = e.get(this, PlayerCharacter::pCombatGroup).addr();
    let mut created = 0u32;
    let member_total = if group != 0 {
        typed_call!(
            super::FAMILY,
            0x0099_0890,
            super::methods::bs_simple_array_get_offset(e, crate::word_as(group))
        )
    } else {
        0
    };
    let mut free_members = 0u32;
    for member_index in 0..member_total {
        let member = typed_call!(
            super::FAMILY,
            0x0090_3600,
            super::methods::highprocess_query_offset(
                e,
                crate::word_as(group),
                crate::word_as(member_index)
            )
        );
        if member == e.global::<u32>(PLAYER_POINTER) {
            continue;
        }
        if !force_next_update(e, member) {
            free_members += 1;
        }
    }
    let manager = e.global::<u32>(COMBAT_MANAGER);
    if free_members != 0 {
        created = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0099_1e80,
            crate::ai::combat_behavior::combat_manager_create_combat_group(
                e,
                crate::word_as(manager)
            )
        ))
        .u32();
        typed_call!(
            super::FAMILY,
            0x0098_6740,
            super::combat_roster::copy_group_targets(
                e,
                crate::word_as(created),
                crate::word_as(group)
            )
        );
    }
    let group_total = typed_call!(FAMILY, 0x0096_8650, fn_00968650(e, Ptr::new(manager)));
    for group_index in 0..group_total {
        let other = typed_call!(
            crate::dispatch::FAMILY,
            0x0096_8670,
            crate::dispatch::refs::array_item(
                e,
                crate::word_as(manager),
                crate::word_as(group_index)
            )
        );
        if other == 0 || other == group || other == created {
            continue;
        }
        if !typed_call!(
            super::FAMILY,
            0x0098_65b0,
            super::operations::combat_group_is_target(
                e,
                crate::word_as(other),
                crate::word_as(this)
            )
        ) {
            continue;
        }
        let mut hostile_free = true;
        let mut all_clear = true;
        let other_total = typed_call!(
            super::FAMILY,
            0x0099_0890,
            super::methods::bs_simple_array_get_offset(e, crate::word_as(other))
        );
        e.with_stack(0xe8, |e, frame| {
            let out = frame.addr() + 0x88;
            for other_index in 0..other_total {
                let candidate = typed_call!(
                    super::FAMILY,
                    0x0090_3600,
                    super::methods::highprocess_query_offset(
                        e,
                        crate::word_as(other),
                        crate::word_as(other_index)
                    )
                );
                e.mem.set_u32(out, 0);
                if typed_call!(
                    super::FAMILY,
                    0x008b_06d0,
                    super::actor_reactions::should_attack_actor(
                        e,
                        crate::word_as(candidate),
                        crate::word_as(this),
                        false,
                        crate::word_as(out),
                        true
                    )
                ) {
                    hostile_free = false;
                    break;
                }
                if all_clear && free_members != 0 {
                    for member_index in 0..member_total {
                        let member = typed_call!(
                            super::FAMILY,
                            0x0090_3600,
                            super::methods::highprocess_query_offset(
                                e,
                                crate::word_as(group),
                                crate::word_as(member_index)
                            )
                        );
                        if member == e.global::<u32>(PLAYER_POINTER) || force_next_update(e, member)
                        {
                            continue;
                        }
                        if typed_call!(
                            super::FAMILY,
                            0x008b_06d0,
                            super::actor_reactions::should_attack_actor(
                                e,
                                crate::word_as(candidate),
                                crate::word_as(member),
                                false,
                                crate::word_as(out),
                                true
                            )
                        ) || typed_call!(
                            super::FAMILY,
                            0x008b_06d0,
                            super::actor_reactions::should_attack_actor(
                                e,
                                crate::word_as(member),
                                crate::word_as(candidate),
                                false,
                                crate::word_as(out),
                                true
                            )
                        ) {
                            all_clear = false;
                            break;
                        }
                    }
                }
            }
        });
        if !hostile_free {
            continue;
        }
        let mut nearest = 0u32;
        let mut nearest_distance: f32 = e.global(NEAREST_ACTOR_START);
        e.with_stack(0xe8, |e, frame| {
            let work = frame.addr() + 0x94;
            let difference = frame.addr() + 0x5c;
            let position = e.vcall(this.addr(), 0x1f4, &args![]).u32();
            for word in 0..3 {
                let value = e.mem.u32(position + 4 * word);
                e.mem.set_u32(work + 4 * word, value);
            }
            if group != 0 {
                for member_index in 0..member_total {
                    let member = typed_call!(
                        super::FAMILY,
                        0x0090_3600,
                        super::methods::highprocess_query_offset(
                            e,
                            crate::word_as(group),
                            crate::word_as(member_index)
                        )
                    );
                    if all_clear
                        || force_next_update(e, member)
                        || member == e.global::<u32>(PLAYER_POINTER)
                    {
                        typed_call!(
                            super::FAMILY,
                            0x0098_6500,
                            super::combat_roster::remove_target(
                                e,
                                crate::word_as(other),
                                crate::word_as(member)
                            )
                        );
                    } else if created != 0 {
                        engine_core::typed_call!(
                            super::FAMILY,
                            0x0098_67d0,
                            super::group::add_member(
                                e,
                                crate::word_as(created),
                                crate::word_as(member)
                            )
                        );
                    }
                }
            } else {
                typed_call!(
                    super::FAMILY,
                    0x0098_6500,
                    super::combat_roster::remove_target(
                        e,
                        crate::word_as(other),
                        crate::word_as(this)
                    )
                );
            }
            let mut target_index = 0u32;
            while target_index
                < typed_call!(
                    crate::scripts::FAMILY,
                    0x005a_4320,
                    crate::scripts::conditions_p2::fn_005a4320(e, crate::word_as(other))
                )
            {
                let target = typed_call!(
                    FAMILY,
                    0x0096_8630,
                    fn_00968630(e, Ptr::new(other), target_index)
                );
                if target != 0
                    && force_next_update(e, target)
                    && !typed_call!(
                        super::FAMILY,
                        0x008b_ffc0,
                        super::actor_p7::is_angry_with_player(e, crate::word_as(target))
                    )
                {
                    typed_call!(
                        super::FAMILY,
                        0x0098_6500,
                        super::combat_roster::remove_target(
                            e,
                            crate::word_as(other),
                            crate::word_as(target)
                        )
                    );
                    target_index = target_index.wrapping_sub(1);
                    e.vcall(target, 0x434, &args![0u32]);
                }
                target_index = target_index.wrapping_add(1);
            }
            for other_index in 0..other_total {
                let candidate = typed_call!(
                    super::FAMILY,
                    0x0090_3600,
                    super::methods::highprocess_query_offset(
                        e,
                        crate::word_as(other),
                        crate::word_as(other_index)
                    )
                );
                handled += 1;
                if group != 0 {
                    typed_call!(
                        super::FAMILY,
                        0x0098_6500,
                        super::combat_roster::remove_target(
                            e,
                            crate::word_as(group),
                            crate::word_as(candidate)
                        )
                    );
                }
                if all_clear && created != 0 {
                    typed_call!(
                        super::FAMILY,
                        0x0098_6500,
                        super::combat_roster::remove_target(
                            e,
                            crate::word_as(created),
                            crate::word_as(candidate)
                        )
                    );
                }
                let candidate_position = e.vcall(candidate, 0x1f4, &args![]).u32();
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9ef0,
                    crate::pathing::point::subtract(
                        e,
                        crate::word_as(work),
                        crate::word_as(difference),
                        crate::word_as(candidate_position)
                    )
                );
                let distance = typed_call!(
                    crate::pathing::FAMILY,
                    0x004a_7290,
                    crate::pathing::point::length_squared(e, crate::word_as(difference))
                );
                if distance < nearest_distance {
                    nearest = candidate;
                    nearest_distance = distance;
                }
                let mut current = entries;
                let mut previous = 0u32;
                while current != 0
                    && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, current))
                {
                    let item = node_item(e, current);
                    let mut remove = false;
                    if item == 0 {
                        remove = true;
                    } else if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item))
                        == candidate
                    {
                        typed_call!(
                            super::FAMILY,
                            0x008f_25e0,
                            super::destroy::highprocess_scalar_deleting_destructor_2(
                                e,
                                crate::word_as(item),
                                1u32
                            )
                        );
                        remove = true;
                    }
                    if remove {
                        if previous != 0 {
                            let slot =
                                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, current));
                            engine_core::typed_call!(
                                crate::ai::FAMILY,
                                0x0090_5330,
                                crate::ai::combat_behavior::remove_list_item_by_pointer(
                                    e,
                                    crate::word_as(previous),
                                    crate::word_as(slot)
                                )
                            );
                            current = node_next(e, previous);
                        } else {
                            typed_call!(
                                crate::sky::FAMILY,
                                0x0063_f7b0,
                                crate::sky::runs::pop_first_node(e, crate::word_as(current))
                            );
                        }
                    } else {
                        previous = current;
                        current = node_next(e, current);
                    }
                }
            }
        });
        if nearest != 0 {
            let dialogue: u32 = e.global(COMBAT_DIALOGUE_MANAGER);
            engine_core::typed_call!(super::FAMILY,0x0098_39b0,super::dialogue::start_line(e,crate::word_as(dialogue),crate::word_as(nearest),crate::word_as(this),crate::word_as(2u32),crate::word_as(0xbu32),crate::word_as(1u32),crate::word_as(0u32)); words dialogue, nearest, this, 2u32, 0xbu32, 1u32, 0u32);
        }
    }
    if group != 0 && handled != 0 {
        let mut member_index = 0u32;
        while member_index
            < typed_call!(
                super::FAMILY,
                0x0099_0890,
                super::methods::bs_simple_array_get_offset(e, crate::word_as(group))
            )
        {
            let member = typed_call!(
                super::FAMILY,
                0x0090_3600,
                super::methods::highprocess_query_offset(
                    e,
                    crate::word_as(group),
                    crate::word_as(member_index)
                )
            );
            if member != 0 && e.vcall(member, 0x428, &args![]).u32() != 0 {
                let target = e.vcall(member, 0x428, &args![]).u32();
                typed_call!(
                    crate::scripts::FAMILY,
                    0x005c_1ae0,
                    crate::scripts::fields::tesscriptfunctions_write_u8_at_125_1(
                        e,
                        crate::word_as(target)
                    )
                );
            }
            member_index += 1;
        }
        while typed_call!(
            crate::scripts::FAMILY,
            0x005a_4320,
            crate::scripts::conditions_p2::fn_005a4320(e, crate::word_as(group))
        ) != 0
        {
            let target = typed_call!(FAMILY, 0x0096_8630, fn_00968630(e, Ptr::new(group), 0));
            typed_call!(
                super::FAMILY,
                0x0098_6500,
                super::combat_roster::remove_target(
                    e,
                    crate::word_as(group),
                    crate::word_as(target)
                )
            );
        }
    }
    let mut node = e
        .call(PROCESS_LISTS_ACTOR_NODE, &args![PROCESS_LISTS])
        .u32();
    while node != 0 {
        let actor = node_item(e, node);
        if actor != 0 {
            let package = typed_call!(
                crate::ai_queries::FAMILY,
                0x0093_44a0,
                crate::ai_queries::queries::current_package(e, crate::word_as(actor))
            );
            if package != 0 {
                let the_player = e.global::<u32>(PLAYER_POINTER);
                match typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0041_ca90,
                    crate::ai_queries::queries::package_type(e, crate::word_as(package))
                ) {
                    0x18 => {
                        engine_core::typed_call!(crate::ai::FAMILY, 0x009f_84d0, crate::ai::combat_procedures::spectatorpackage_invoke_threat_info_list_2(e, crate::word_as(package), crate::word_as(the_player)));
                        typed_call!(
                            super::FAMILY,
                            0x008a_6ce0,
                            super::actor_packages::evaluate_package(
                                e,
                                crate::word_as(actor),
                                0u8,
                                0u8
                            )
                        );
                    }
                    0x16 => {
                        engine_core::typed_call!(
                            super::FAMILY,
                            0x009f_1350,
                            super::combat_groups::fleepackage_update_list_remove_value(
                                e,
                                crate::word_as(package),
                                crate::word_as(the_player)
                            )
                        );
                        typed_call!(
                            super::FAMILY,
                            0x008a_6ce0,
                            super::actor_packages::evaluate_package(
                                e,
                                crate::word_as(actor),
                                0u8,
                                0u8
                            )
                        );
                    }
                    0x0a => {
                        typed_call!(
                            super::FAMILY,
                            0x008a_6ce0,
                            super::actor_packages::evaluate_package(
                                e,
                                crate::word_as(actor),
                                0u8,
                                0u8
                            )
                        );
                    }
                    _ => {}
                }
            }
        }
        node = node_next(e, node);
    }
    e.set(this, PlayerCharacter::bPlayerInCombat, 0);
    let mut node = entries;
    while node != 0 {
        let item = node_item(e, node);
        if item != 0 {
            let actor = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
            if actor != 0 {
                typed_call!(
                    super::FAMILY,
                    0x008b_cbd0,
                    super::actor_p6b::add_crime(e, crate::word_as(actor), crate::word_as(item))
                );
            }
        }
        node = node_next(e, node);
    }
    if created != 0 {
        let created_total = typed_call!(
            super::FAMILY,
            0x0099_0890,
            super::methods::bs_simple_array_get_offset(e, crate::word_as(created))
        );
        for created_index in 0..created_total {
            let member = typed_call!(
                super::FAMILY,
                0x0090_3600,
                super::methods::highprocess_query_offset(
                    e,
                    crate::word_as(created),
                    crate::word_as(created_index)
                )
            );
            e.vcall(member, 0x3fc, &args![created]);
            typed_call!(
                super::FAMILY,
                0x0098_69a0,
                super::combat_roster::remove_member(
                    e,
                    crate::word_as(group),
                    crate::word_as(member)
                )
            );
        }
    }
    handled
}

// Typed from 00968630
/// The actor of target `index` of a combat group.
pub fn fn_00968630(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let target = typed_call!(FAMILY, 0x0096_a2b0, fn_0096a2b0(e, this.byte_add(8), index));
    e.mem.u32(target.addr())
}

// Typed from 00968650
/// The 16-bit word at +0xa of the object.
pub fn fn_00968650(e: &mut Engine, this: Ptr) -> u32 {
    u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0065_8930,
        crate::dispatch::scene::array_size(e, crate::word_as(this))
    ))
}

// Typed from 00968690
/// The reference's position moved ahead by its character controller's linear
/// velocity times `time`, written to `result`, which is returned.
pub fn fn_00968690(e: &mut Engine, this: Ptr, result: Ptr, time: f32) -> Ptr {
    let position = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_6aa0,
        crate::dispatch::refs::position(e, crate::word_as(this))
    )
    .addr();
    e.with_stack(0x28, |e, frame| {
        let velocity = frame.addr() + 0x10;
        let scaled = frame.addr() + 4;
        let sum = frame.addr() + 0x1c;
        for word in 0..3 {
            let value = e.mem.u32(position + 4 * word);
            e.mem.set_u32(sum + 4 * word, value);
        }
        if f64::from(time) > e.global::<f64>(DOUBLE_ZERO) {
            let controller = typed_call!(
                super::FAMILY,
                0x0093_06d0,
                super::mobile_object::char_controller(e, crate::word_as(this))
            );
            if controller != 0 {
                let controller = typed_call!(
                    super::FAMILY,
                    0x0093_06d0,
                    super::mobile_object::char_controller(e, crate::word_as(this))
                );
                typed_call!(
                    crate::scene::FAMILY,
                    0x0066_ca00,
                    crate::scene::tree_contacts::character_velocity(
                        e,
                        crate::word_as(controller),
                        crate::word_as(velocity)
                    )
                );
                let scaled_vector = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_bb20,
                    crate::dispatch::math::times(
                        e,
                        crate::word_as(velocity),
                        crate::word_as(scaled),
                        crate::word_as(time)
                    )
                )
                .addr();
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0063_c8a0,
                    crate::pathing::point::add_to(
                        e,
                        crate::word_as(sum),
                        crate::word_as(scaled_vector)
                    )
                );
            }
        }
        for word in 0..3 {
            let value = e.mem.u32(sum + 4 * word);
            e.mem.set_u32(result.addr() + 4 * word, value);
        }
    });
    result
}

// Typed from 009687b0
/// `PlayerCharacter::AddRockItAmmo` (Xbox PDB).
pub fn player_character_add_rock_it_ammo(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    form: u32,
    extra: u32,
    number: i32,
) {
    let array = this.addr() + 0xdf4;
    let mut added = false;
    let mut index = 0u32;
    while !added && index < array_count(e, array) {
        let item = array_item(e, array, index);
        if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item)) == form {
            let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
            let default_extras = !(list != 0 && {
                let first = node_item(e, list);
                first != 0
                    && !typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_d120,
                        crate::extra_data::packages::is_default_for_container(
                            e,
                            crate::word_as(first),
                            0u8
                        )
                    )
            });
            if extra == 0 {
                if default_extras {
                    let total = item_number(e, item).wrapping_add(number as u32);
                    typed_call!(
                        super::FAMILY,
                        0x006e_cd40,
                        super::fields::combatprocedureattackmelee_write_u32_at_4(
                            e,
                            crate::word_as(item),
                            crate::word_as(total)
                        )
                    );
                    added = true;
                }
            } else {
                let mut node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
                while !added && node != 0 && node_item(e, node) != 0 {
                    let held = node_item(e, node);
                    let differs = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_26c0,
                        crate::extra_data::copy::compare_list_for_container(
                            e,
                            crate::word_as(held),
                            crate::word_as(extra),
                            true,
                            false
                        )
                    ) || typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_26c0,
                        crate::extra_data::copy::compare_list_for_container(
                            e,
                            crate::word_as(extra),
                            crate::word_as(held),
                            true,
                            false
                        )
                    );
                    if !differs {
                        let total = item_number(e, item).wrapping_add(number as u32);
                        typed_call!(
                            super::FAMILY,
                            0x006e_cd40,
                            super::fields::combatprocedureattackmelee_write_u32_at_4(
                                e,
                                crate::word_as(item),
                                crate::word_as(total)
                            )
                        );
                        let held_number = typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_8770,
                            crate::extra_data::access::count(e, crate::word_as(held))
                        ) as i16 as i32;
                        typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_9ad0,
                            crate::extra_data::access::set_count(
                                e,
                                crate::word_as(held),
                                crate::word_as(held_number.wrapping_add(number))
                            )
                        );
                        added = true;
                    }
                    node = node_next(e, node);
                }
                if !added
                    && typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_d120,
                        crate::extra_data::packages::is_default_for_container(
                            e,
                            crate::word_as(extra),
                            0u8
                        )
                    )
                    && default_extras
                {
                    let copy = new_extra_copy(e, extra, (number & 0xffff) as u32);
                    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item)) == 0 {
                        let node = new_object(e, 8, LIST_NODE_CONSTRUCT);
                        e.mem.set_u32(item, node);
                    }
                    add_extra_to_item(e, item, copy);
                    let total = item_number(e, item).wrapping_add(number as u32);
                    typed_call!(
                        super::FAMILY,
                        0x006e_cd40,
                        super::fields::combatprocedureattackmelee_write_u32_at_4(
                            e,
                            crate::word_as(item),
                            crate::word_as(total)
                        )
                    );
                    added = true;
                }
            }
        }
        index += 1;
    }
    if !added {
        let item = new_item_change(e, form, number as u32);
        if extra != 0 {
            let copy = new_extra_copy(e, extra, (number & 0xffff) as u32);
            add_extra_to_item(e, item, copy);
        }
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), item);
            typed_call!(
                super::FAMILY,
                0x007c_b2e0,
                super::components::hitdata_update_array_reserve_slot(
                    e,
                    crate::word_as(array),
                    crate::word_as(slot)
                )
            );
        });
    }
    let weight = form_weight(e, this, form);
    let old = e.get(this, PlayerCharacter::fRockItLauncherAmmoWeight);
    e.set(
        this,
        PlayerCharacter::fRockItLauncherAmmoWeight,
        (x87_step(weight) * f64::from(number) + f64::from(old)).single(),
    );
}

// Typed from 00968be0
/// `PlayerCharacter::RemoveRockItAmmo` (Xbox PDB).
pub fn player_character_remove_rock_it_ammo(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    form: u32,
    extra: u32,
    number: i32,
    keep: u8,
) -> u32 {
    let array = this.addr() + 0xdf4;
    let mut done = false;
    let mut taken = 0u32;
    let mut remaining = number;
    let mut index = 0u32;
    while !done && index < array_count(e, array) {
        let item = array_item(e, array, index);
        if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item)) == form {
            if extra == 0 {
                let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
                if list == 0 || node_item(e, list) == 0 {
                    if keep != 0 {
                        taken = new_item_change(e, form, remaining as u32);
                    }
                    let held = item_number(e, item) as i32;
                    if remaining >= held {
                        typed_call!(super::FAMILY, 0x006b_f8f0, super::methods::bs_simple_array_item_change_remove(e, crate::word_as(array), crate::word_as(index), true); words array, index, 1u32);
                    } else {
                        typed_call!(
                            super::FAMILY,
                            0x006e_cd40,
                            super::fields::combatprocedureattackmelee_write_u32_at_4(
                                e,
                                crate::word_as(item),
                                (held - remaining) as u32
                            )
                        );
                    }
                    done = true;
                }
            } else {
                let mut node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
                while !done && node != 0 && node_item(e, node) != 0 {
                    if node_item(e, node) == extra {
                        let held = typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_8770,
                            crate::extra_data::access::count(e, crate::word_as(extra))
                        ) as i16 as i32;
                        let whole = held <= number;
                        if whole {
                            remaining = held;
                        }
                        if keep != 0 {
                            let mut moved = extra;
                            taken = new_item_change(e, form, remaining as u32);
                            if !whole {
                                moved = new_extra_copy(e, extra, (remaining & 0xffff) as u32);
                            }
                            add_extra_to_item(e, taken, moved);
                        }
                        if !whole {
                            typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_9ad0,
                                crate::extra_data::access::set_count(
                                    e,
                                    crate::word_as(extra),
                                    crate::word_as((held - number) as u32)
                                )
                            );
                        } else {
                            let list =
                                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
                            if list != 0 {
                                e.with_stack(4, |e, slot| {
                                    e.mem.set_u32(slot.addr(), extra);
                                    engine_core::typed_call!(
                                        crate::ai::FAMILY,
                                        0x0090_5330,
                                        crate::ai::combat_behavior::remove_list_item_by_pointer(
                                            e,
                                            crate::word_as(list),
                                            crate::word_as(slot)
                                        )
                                    );
                                });
                            }
                            if keep == 0 {
                                e.vcall(extra, 0, &args![1u32]);
                            }
                        }
                        let held = item_number(e, item) as i32;
                        if remaining >= held {
                            typed_call!(super::FAMILY, 0x006b_f8f0, super::methods::bs_simple_array_item_change_remove(e, crate::word_as(array), crate::word_as(index), true); words array, index, 1u32);
                        } else {
                            typed_call!(
                                super::FAMILY,
                                0x006e_cd40,
                                super::fields::combatprocedureattackmelee_write_u32_at_4(
                                    e,
                                    crate::word_as(item),
                                    (held - remaining) as u32
                                )
                            );
                        }
                        done = true;
                    }
                    node = node_next(e, node);
                }
            }
        }
        index += 1;
    }
    let weight = form_weight(e, this, form);
    let old = e.get(this, PlayerCharacter::fRockItLauncherAmmoWeight);
    e.set(
        this,
        PlayerCharacter::fRockItLauncherAmmoWeight,
        (x87_step(f64::from(old)) - x87_step(weight) * f64::from(remaining)).single(),
    );
    taken
}

// Typed from 00968f90
/// Takes one unit of a randomly chosen entry out of the RockIt launcher
/// ammunition list and returns the `ItemChange` it made; 0 when the list is
/// empty.
pub fn fn_00968f90(e: &mut Engine, this: Ptr<PlayerCharacter>) -> u32 {
    let array = this.addr() + 0xdf4;
    if typed_call!(
        crate::scene::FAMILY,
        0x0076_b610,
        crate::scene::helpers::word_8_is_zero(e, crate::word_as(array))
    ) {
        return 0;
    }
    let random = typed_call!(
        crate::forms::FAMILY,
        0x0048_7f50,
        crate::forms::leveled_list::random_number(e)
    );
    let count = array_count(e, array);
    let item = array_item(e, array, random % count);
    let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
    let extra = if list != 0 { node_item(e, list) } else { 0 };
    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
    typed_call!(
        FAMILY,
        0x0096_8be0,
        player_character_remove_rock_it_ammo(e, this, form, extra, 1, 1)
    )
}

// Typed from 00969040
/// `PlayerCharacter::GetNumRockItAmmo` (Xbox PDB): the sum of the numbers of
/// the entries.
pub fn player_character_get_num_rock_it_ammo(e: &mut Engine, this: Ptr<PlayerCharacter>) -> u32 {
    let array = this.addr() + 0xdf4;
    let mut total = 0u32;
    let mut index = 0;
    while index < array_count(e, array) {
        let item = array_item(e, array, index);
        total = total.wrapping_add(item_number(e, item));
        index += 1;
    }
    total
}

// Typed from 009690a0
/// `PlayerCharacter::ClearRockItAmmo` (Xbox PDB).
pub fn player_character_clear_rock_it_ammo(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    let array = this.addr() + 0xdf4;
    let mut index = 0;
    while index < array_count(e, array) {
        let item = array_item(e, array, index);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_c780,
            crate::forms::inventory_stacks::item_change_delete_all_extra(e, crate::word_as(item))
        );
        index += 1;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, crate::word_as(array), 1u8)
    );
    typed_call!(
        FAMILY,
        0x0096_9110,
        player_character_reset_rock_it_ammo_weight(e, this, 0)
    );
}

// Typed from 00969110
/// `PlayerCharacter::ResetRockItAmmoWeight` (Xbox PDB).
pub fn player_character_reset_rock_it_ammo_weight(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    recompute: u8,
) {
    e.set(this, PlayerCharacter::fRockItLauncherAmmoWeight, 0.0);
    if recompute != 0 {
        let array = this.addr() + 0xdf4;
        let mut index = 0;
        while index < array_count(e, array) {
            let item = array_item(e, array, index);
            let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
            let weight = form_weight(e, this, form);
            let number = item_number(e, item) as i32;
            let old = e.get(this, PlayerCharacter::fRockItLauncherAmmoWeight);
            e.set(
                this,
                PlayerCharacter::fRockItLauncherAmmoWeight,
                (x87_step(f64::from(number)) * weight + f64::from(old)).single(),
            );
            index += 1;
        }
    }
}

// Typed from 009691d0
/// `PlayerCharacter::ReturnRockItAmmo` (Xbox PDB).
pub fn player_character_return_rock_it_ammo(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    let array = this.addr() + 0xdf4;
    let inventory = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_f220,
        crate::forms::component_queries::inventory_changes_get_inventory_changes(
            e,
            crate::word_as(player(e))
        )
    );
    let mut index = 0;
    while inventory != 0 && index < array_count(e, array) {
        let item = array_item(e, array, index);
        engine_core::typed_call!(crate::forms::FAMILY, 0x004c_3380, crate::forms::actor_inventory::merge_changes(e, crate::word_as(inventory), crate::word_as(item), crate::word_as(1u32)); registers inventory, item, 1u32);
        index += 1;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, crate::word_as(array), 1u8)
    );
    typed_call!(
        FAMILY,
        0x0096_9110,
        player_character_reset_rock_it_ammo_weight(e, this, 0)
    );
}

/// The package set-up the two package starters share.
fn build_package(e: &mut Engine, kind: u32, word: u32, this: u32, reference: u32) -> u32 {
    let package = typed_call!(
        crate::forms::FAMILY,
        0x0067_0b90,
        crate::forms::package::create_package(e, crate::word_as(kind))
    );
    typed_call!(crate::magic::FAMILY, 0x0082_6b40, crate::magic::components::reanimateeffect_set(e, crate::word_as(package), true); words package, 1u32);
    typed_call!(crate::magic::FAMILY, 0x0082_6b90, crate::magic::components::reanimateeffect_set_2(e, crate::word_as(package), true); words package, 1u32);
    let location = new_object(e, 0xc, PACKAGE_LOCATION_CONSTRUCTOR);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_f140,
        crate::forms::entry_conditions::package_location_set_loc_type(
            e,
            crate::word_as(location),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0067_f3c0,
        crate::forms::lifecycle::package_location_set_loc_reference(
            e,
            crate::word_as(location),
            crate::word_as(this)
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0067_1d30,
        crate::forms::package::set_location(e, crate::word_as(package), crate::word_as(location))
    );
    if location != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x0067_0b30,
            crate::forms::destroy::package_location_destructor(e, crate::word_as(location), 1u32)
        );
    }
    let target = new_object(e, 0x10, PACKAGE_TARGET_CONSTRUCTOR);
    typed_call!(
        crate::forms::FAMILY,
        0x0067_2fc0,
        crate::forms::package::set_target(e, crate::word_as(package), crate::word_as(target))
    );
    if target != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x007b_3fa0,
            crate::interface::methods::racesexmenu_destruct_2(e, crate::word_as(target), 1u32)
        );
    }
    typed_call!(
        super::FAMILY,
        0x0098_4f60,
        super::fields::write_u32_at_18(e, crate::word_as(package), crate::word_as(word))
    );
    let object = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
    typed_call!(
        crate::forms::FAMILY,
        0x0068_00b0,
        crate::forms::package_target::set_targ_type(e, crate::word_as(object), 0u32)
    );
    let object = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
    typed_call!(
        crate::forms::FAMILY,
        0x0068_0110,
        crate::forms::package_target::set_targ_reference(
            e,
            crate::word_as(object),
            crate::word_as(reference)
        )
    );
    let object = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_3550,
        crate::cell_refs::extra_list::set_next(e, crate::word_as(object), 0u32)
    );
    package
}

// Typed from 00969260
/// Starts a package of type 0x25 on the player.
pub fn fn_00969260(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    reference: u32,
    first: u32,
    third: u32,
    second: u8,
) {
    let queued = e
        .call(
            PROCESS_LISTS_QUEUE_TARGET,
            &args![PROCESS_LISTS, player(e), 0u32],
        )
        .u32();
    e.set(this, PlayerCharacter::field_01fc, queued);
    typed_call!(
        crate::scripts::FAMILY,
        0x005c_c7a0,
        crate::scripts::commands::c::fn_005cc7a0(e, crate::word_as(this), 1u8)
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0095_0340,
        crate::ai::process_actions::player_character_force_temp_3rd_person(
            e,
            crate::word_as(this),
            1u8
        )
    );
    let process = e.get(this, PlayerCharacter::pProcess).addr();
    e.vcall(process, 0x210, &args![0u32, this]);
    let process = e.get(this, PlayerCharacter::pProcess).addr();
    e.vcall(process, 0x644, &args![0u32]);
    let package = build_package(e, 0x25, 0x1d, this.addr(), reference);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    e.vcall(process, 0x28, &args![]);
    e.vcall(this.addr(), 0x370, &args![1u32]);
    let process = e.get(this, PlayerCharacter::pProcess).addr();
    e.vcall(process, 0x540, &args![first, u32::from(second), third]);
    e.vcall(this.addr(), 0x2f4, &args![package, 0u32, 1u32]);
    typed_call!(
        super::FAMILY,
        0x008a_8060,
        super::actor_ammo::start_package_1b(e, crate::word_as(reference))
    );
}

// Typed from 009694d0
/// Starts a package of type 0x26 on the player for `reference` unless
/// `008a8170` says the reference is ruled out.
pub fn fn_009694d0(e: &mut Engine, this: Ptr<PlayerCharacter>, reference: u32) {
    if (typed_call!(
        crate::dispatch::FAMILY,
        0x008a_8170,
        crate::dispatch::methods::query_extra_list(e, crate::word_as(reference))
    ) != 0)
    {
        return;
    }
    typed_call!(
        crate::scripts::FAMILY,
        0x005c_c7a0,
        crate::scripts::commands::c::fn_005cc7a0(e, crate::word_as(this), 1u8)
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0095_0340,
        crate::ai::process_actions::player_character_force_temp_3rd_person(
            e,
            crate::word_as(this),
            1u8
        )
    );
    let process = e.get(this, PlayerCharacter::pProcess).addr();
    e.vcall(process, 0x210, &args![0u32, this]);
    let process = e.get(this, PlayerCharacter::pProcess).addr();
    e.vcall(process, 0x644, &args![0u32]);
    let package = build_package(e, 0x26, 0x2f, this.addr(), reference);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    e.vcall(process, 0x28, &args![]);
    e.vcall(this.addr(), 0x2f4, &args![package, 0u32, 1u32]);
}

/// Whether the player's current package has the type `kind`.
fn current_package_is(e: &mut Engine, this: Ptr<PlayerCharacter>, kind: i32) -> bool {
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_a740,
        crate::ai::process_tasks::playercharacter_address_of_b_ai_controlled_from_pos(
            e,
            crate::word_as(this)
        )
    ) {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        let package = e.vcall(process, 0x22c, &args![]).u32();
        if package != 0
            && typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package))
            ) == kind
        {
            return true;
        }
    }
    false
}

// Typed from 00969700
/// Whether the player's current package is of type 0x25.
pub fn fn_00969700(e: &mut Engine, this: Ptr<PlayerCharacter>) -> bool {
    current_package_is(e, this, 0x25)
}

// Typed from 00969760
/// Whether the player's current package is of type 0x26.
pub fn fn_00969760(e: &mut Engine, this: Ptr<PlayerCharacter>) -> bool {
    current_package_is(e, this, 0x26)
}

// Typed from 009697c0
/// Sets the toddler byte at +0x7c6.
pub fn fn_009697c0(e: &mut Engine, this: Ptr<PlayerCharacter>, value: u8) {
    if e.get(this, PlayerCharacter::bIsToddler) == value {
        return;
    }
    e.set(this, PlayerCharacter::bIsToddler, value);
    let text = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(SETTING_TODDLER_TEXT))
    );
    let text = typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(text)); words text; unused 0u32);
    let animation = typed_call!(
        crate::game_update::FAMILY,
        0x0095_0a60,
        crate::game_update::player_steps::animation(e, crate::word_as(this), 1u8)
    );
    typed_call!(
        super::FAMILY,
        0x008b_73f0,
        super::actor_locomotion::load_locomotion(
            e,
            crate::word_as(this),
            0u8,
            crate::word_as(animation),
            crate::word_as(text),
            0u32
        )
    );
}

// Typed from 00969820
/// Sets the young byte at +0x7c5.
pub fn fn_00969820(e: &mut Engine, this: Ptr<PlayerCharacter>, value: u8) {
    if e.get(this, PlayerCharacter::bIsYoung) == value {
        return;
    }
    e.set(this, PlayerCharacter::bIsYoung, value);
    typed_call!(
        super::FAMILY,
        0x008b_78c0,
        super::actor_locomotion::refresh_locomotion(e, crate::word_as(this), 0u8)
    );
    typed_call!(
        super::FAMILY,
        0x008d_3fa0,
        super::character::reset_3d(e, crate::word_as(this))
    );
}

// Typed from 00969860
/// Whether the object at +0x224 exists and has a non-zero word at +0x94.
pub fn fn_00969860(e: &mut Engine, this: Ptr<PlayerCharacter>) -> bool {
    let object = e.get(this, PlayerCharacter::field_0224);
    !object.is_null() && e.mem.u32(object.addr() + 0x94) != 0
}

// Typed from 009698a0
/// The lookup of the closest audio marker's word at +0x24.
pub fn fn_009698a0(e: &mut Engine, this: Ptr<PlayerCharacter>) -> u32 {
    let cached = e.get(this, PlayerCharacter::pClosestAudioMarkerInfo);
    if !cached.is_null() && e.mem.u32(cached.addr() + 4) != 0 {
        let info = e.mem.u32(cached.addr() + 4);
        return typed_call!(FAMILY, 0x0096_9910, fn_00969910(e, Ptr::new(info)));
    }
    let closest = Ptr::<()>::new(typed_call!(FAMILY, 0x0096_9930, fn_00969930(e, this)));
    if !closest.is_null() && e.mem.u32(closest.addr() + 4) != 0 {
        let info = e.mem.u32(closest.addr() + 4);
        return typed_call!(FAMILY, 0x0096_9910, fn_00969910(e, Ptr::new(info)));
    }
    0
}

// Typed from 00969910
/// The lookup of the word at +0x24 of the object.
pub fn fn_00969910(e: &mut Engine, this: Ptr) -> u32 {
    let word = e.mem.u32(this.addr() + 0x24);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(word))
    )
}

// Typed from 00969930
/// The closest audio marker (cached at +0x7dc).
pub fn fn_00969930(e: &mut Engine, this: Ptr<PlayerCharacter>) -> u32 {
    let cached = e.get(this, PlayerCharacter::pClosestAudioMarkerInfo);
    if !cached.is_null() {
        return cached.addr();
    }
    let head = this.addr() + 0x7d4;
    if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, head)) {
        return 0;
    }
    let mut best = 0u32;
    let mut best_distance: f32 = e.global(NEAREST_MARKER_START);
    let mut best_inside = false;
    let mut node = head;
    while node != 0 && node_item(e, node) != 0 {
        let marker = node_item(e, node);
        node = node_next(e, node);
        let reference = e.mem.u32(marker);
        if reference == 0 {
            continue;
        }
        let jip_position = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
            match e.site(0x0096_99c5, &[reference]) {
                Some(0) => continue,
                answer => answer,
            }
        } else {
            None
        };
        let (distance, radius) = e.with_stack(0x40, |e, frame| {
            let work = frame.addr() + 0x1c;
            let difference = frame.addr() + 0x10;
            let position = match jip_position {
                Some(position) => position,
                None => e.vcall(reference, 0x1f4, &args![]).u32(),
            };
            for word in 0..3 {
                let value = e.mem.u32(position + 4 * word);
                e.mem.set_u32(work + 4 * word, value);
            }
            let mine = e.vcall(this.addr(), 0x1f4, &args![]).u32();
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(work),
                    crate::word_as(difference),
                    crate::word_as(mine)
                )
            );
            let distance = typed_call!(
                crate::pathing::FAMILY,
                0x0059_5c80,
                crate::pathing::point::length_xy_squared(e, crate::word_as(difference))
            );
            let radius = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8cb0,
                crate::cell_refs::reference_streams::tes_object_refr_get_radius(
                    e,
                    crate::word_as(reference)
                )
            );
            (distance, radius)
        });
        let inside =
            f64::from(distance) < (x87_step(f64::from(radius)) * f64::from(radius)).value();
        if best_distance > distance {
            if !best_inside {
                best_distance = distance;
                best = marker;
                best_inside = inside;
            }
        } else if inside && !best_inside {
            best_distance = distance;
            best = marker;
            best_inside = inside;
        }
    }
    e.set(
        this,
        PlayerCharacter::pClosestAudioMarkerInfo,
        Ptr::new(best),
    );
    best
}

// Typed from 00969ac0
/// Sets the timer flag byte.
pub fn fn_00969ac0(e: &mut Engine, _this: Ptr) {
    e.set_global(TIMER_ACTIVE_FLAG, 1u8);
}

// Typed from 00969ae0
/// Clears the timer flag byte.
pub fn fn_00969ae0(e: &mut Engine, _this: Ptr) {
    e.set_global(TIMER_ACTIVE_FLAG, 0u8);
}

// Typed from 00969b00
/// Clears the timer's start second.
pub fn fn_00969b00(e: &mut Engine, _this: Ptr) {
    e.set_global(TIMER_START_SECONDS, 0u32);
}

// Typed from 00969b20
/// Stores the current time in whole seconds as the timer's start second.
pub fn fn_00969b20(e: &mut Engine, _this: Ptr) {
    let milliseconds = e.call(TIME_IMPORT, &args![]).u32();
    e.set_global(TIMER_START_SECONDS, milliseconds / 1000);
}

// Typed from 00969b40
/// The seconds left on the timer.
pub fn fn_00969b40(e: &mut Engine, _this: Ptr) -> i32 {
    let at = e
        .call(SETTING_INT_POINTER, &args![SETTING_TIMER_SECONDS])
        .u32();
    let length = e.mem.u32(at);
    let started = e.global::<u32>(TIMER_START_SECONDS);
    let milliseconds = e.call(TIME_IMPORT, &args![]).u32();
    started
        .wrapping_add(length)
        .wrapping_sub(milliseconds / 1000) as i32
}

// Typed from 00969b80
/// Whether the timer is running with time left.
pub fn fn_00969b80(e: &mut Engine, this: Ptr) -> bool {
    if e.global::<u8>(TIMER_ACTIVE_FLAG) != 0
        && typed_call!(FAMILY, 0x0096_9b40, fn_00969b40(e, this)) > 0
    {
        return true;
    }
    typed_call!(FAMILY, 0x0096_9b00, fn_00969b00(e, this));
    typed_call!(FAMILY, 0x0096_9ae0, fn_00969ae0(e, this));
    false
}

// Typed from 00969bc0
/// Adds the caravan card `card` to the player's inactive caravan card list
/// unless either list holds it already. Always true.
pub fn fn_00969bc0(e: &mut Engine, this: Ptr<PlayerCharacter>, card: u32) -> bool {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), card);
        let inactive = e
            .get(this, PlayerCharacter::pInactiveListofCaravanCards)
            .addr();
        let active = e
            .get(this, PlayerCharacter::pActiveListofCaravanCards)
            .addr();
        if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_65d0,
            crate::forms::record_values::get_offset(
                e,
                crate::word_as(inactive),
                crate::word_as(slot)
            )
        ))
        .bool()
            && !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_65d0,
                crate::forms::record_values::get_offset(
                    e,
                    crate::word_as(active),
                    crate::word_as(slot)
                )
            ))
            .bool()
        {
            typed_call!(
                crate::pathing::FAMILY,
                0x006e_2b50,
                crate::pathing::requests::set_cant_open_doors(e, crate::word_as(card), 0u8)
            );
            let inactive = e
                .get(this, PlayerCharacter::pInactiveListofCaravanCards)
                .addr();
            crate::forms::unplaced_a_005::prepend(e, inactive, slot);
        }
    });
    true
}

/// The limit of a hardcore need: its setting times the time scale over the
/// divisor.
fn hardcore_limit(e: &mut Engine, setting: u32, time_scale: f32, divisor: f64) -> f32 {
    let value = setting_float(e, setting);
    (x87_step(f64::from(value)) * f64::from(time_scale) / divisor).single()
}

// Typed from 00969c30
/// `PlayerCharacter::UpdateHardcoreMode` (Xbox PDB).
pub fn player_character_update_hardcore_mode(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    let the_player = player(e);
    let jip_answer = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(0x0096_9c41, &[the_player.addr()])
    } else {
        None
    };
    let in_state = match jip_answer {
        Some(answer) => answer & 0xff != 0,
        None => typed_call!(
            crate::game_update::FAMILY,
            0x005a_03f0,
            crate::game_update::readers::controls_disabled(e, crate::word_as(the_player), 4u32)
        ),
    };
    if in_state {
        return;
    }
    let time_scale = typed_call!(
        crate::save::FAMILY,
        0x0086_7950,
        crate::save::calendar::calendar_get_time_scale(e, crate::word_as(CALENDAR))
    );
    let divisor: f64 = e.global(HARDCORE_DIVISOR);
    let limit_49 = hardcore_limit(e, SETTING_LIMIT_49, time_scale, divisor);
    let limit_4b = hardcore_limit(e, SETTING_LIMIT_4B, time_scale, divisor);
    let limit_4a = hardcore_limit(e, SETTING_LIMIT_4A, time_scale, divisor);
    let now = typed_call!(
        crate::dispatch::FAMILY,
        0x0086_7ea0,
        crate::dispatch::misc_018::fn_00867ea0(e, crate::word_as(CALENDAR))
    );
    e.set_global(NOW_VALUE_4B, now);
    let now: f32 = e.global(NOW_VALUE_4B);
    e.set_global(NOW_VALUE_4A, now);
    let now: f32 = e.global(NOW_VALUE_4A);
    e.set_global(NOW_VALUE_49, now);
    if f64::from(e.global::<f32>(LAST_VALUE_49)) == e.global::<f64>(DOUBLE_ZERO)
        || typed_call!(FAMILY, 0x0096_9e70, fn_00969e70(e, this)) != 0
    {
        let value: f32 = e.global(NOW_VALUE_49);
        e.set_global(LAST_VALUE_49, value);
        let value: f32 = e.global(NOW_VALUE_4A);
        e.set_global(LAST_VALUE_4A, value);
        let value: f32 = e.global(NOW_VALUE_4B);
        e.set_global(LAST_VALUE_4B, value);
        typed_call!(
            super::FAMILY,
            0x0095_90d0,
            super::fields::playercharacter_write_u8_at_e39(e, crate::word_as(this), 0u8)
        );
    }
    let passed_49 = to_float(
        f64::from(e.global::<f32>(NOW_VALUE_49)) - f64::from(e.global::<f32>(LAST_VALUE_49)),
    );
    let passed_4a = to_float(
        f64::from(e.global::<f32>(NOW_VALUE_4A)) - f64::from(e.global::<f32>(LAST_VALUE_4A)),
    );
    let passed_4b = to_float(
        f64::from(e.global::<f32>(NOW_VALUE_4B)) - f64::from(e.global::<f32>(LAST_VALUE_4B)),
    );
    if limit_49 <= passed_49 {
        let times = e
            .call(
                FLOAT_TO_INT,
                &args![(x87_step(f64::from(passed_49)) / f64::from(limit_49)).value()],
            )
            .i32();
        e.vcall(this.addr(), 0x3b0, &args![0x49u32, times, 0u32]);
        let value = typed_call!(
            crate::dispatch::FAMILY,
            0x0086_7ea0,
            crate::dispatch::misc_018::fn_00867ea0(e, crate::word_as(CALENDAR))
        );
        e.set_global(NOW_VALUE_49, value);
        let value: f32 = e.global(NOW_VALUE_49);
        e.set_global(LAST_VALUE_49, value);
    }
    if limit_4b <= passed_4b {
        let times = e
            .call(
                FLOAT_TO_INT,
                &args![(x87_step(f64::from(passed_4b)) / f64::from(limit_4b)).value()],
            )
            .i32();
        if !(typed_call!(
            crate::game_update::FAMILY,
            0x005a_1e50,
            crate::game_update::readers::byte_658(e, crate::word_as(the_player))
        ) != 0)
        {
            e.vcall(this.addr(), 0x3b0, &args![0x4bu32, times, 0u32]);
        }
        let value = typed_call!(
            crate::dispatch::FAMILY,
            0x0086_7ea0,
            crate::dispatch::misc_018::fn_00867ea0(e, crate::word_as(CALENDAR))
        );
        e.set_global(NOW_VALUE_4B, value);
        let value: f32 = e.global(NOW_VALUE_4B);
        e.set_global(LAST_VALUE_4B, value);
    }
    if limit_4a <= passed_4a {
        let times = e
            .call(
                FLOAT_TO_INT,
                &args![(x87_step(f64::from(passed_4a)) / f64::from(limit_4a)).value()],
            )
            .i32();
        e.vcall(this.addr(), 0x3b0, &args![0x4au32, times, 0u32]);
        let value = typed_call!(
            crate::dispatch::FAMILY,
            0x0086_7ea0,
            crate::dispatch::misc_018::fn_00867ea0(e, crate::word_as(CALENDAR))
        );
        e.set_global(NOW_VALUE_4A, value);
        let value: f32 = e.global(NOW_VALUE_4A);
        e.set_global(LAST_VALUE_4A, value);
    }
}

// Typed from 00969e70
/// The byte `bResetHardcoreTimers` at +0xe39.
pub fn fn_00969e70(e: &mut Engine, this: Ptr<PlayerCharacter>) -> u8 {
    e.get(this, PlayerCharacter::bResetHardcoreTimers)
}

// Typed from 00969e90
/// `PlayerCharacter::SetHardcore` (Xbox PDB).
pub fn player_character_set_hardcore(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    mode: u32,
    keep: u8,
) {
    let list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    let extra = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8520,
        crate::extra_data::access::container_changes(e, crate::word_as(list))
    );
    if extra != 0 {
        typed_call!(
            super::FAMILY,
            0x0096_3b00,
            super::playercharacter_p3::fn_00963b00(e, crate::word_as(extra))
        );
    }
    if mode == 0 && keep == 0 {
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_e9b0,
            crate::scripts::fields::tesscriptfunctions_write_u8_at_e38(e, crate::word_as(this))
        );
        if typed_call!(
            crate::dispatch::FAMILY,
            0x007d_6e60,
            crate::dispatch::unplaced_a_011::initial_load_flag(e)
        ) == 0
        {
            for value in [0x49u32, 0x4b, 0x4a] {
                let current = e.vcall(this.addr() + 0xa4, 0xc, &args![value]).f32();
                e.vcall(this.addr(), 0x3a4, &args![value, -current, 0u32]);
            }
        }
    }
    e.set(this, PlayerCharacter::eHardcoreSetting, mode);
}

/// Shows the message of the setting object `setting`.
fn show_message(e: &mut Engine, setting: u32) {
    let text = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(setting))
    );
    let time: f32 = e.global(MESSAGE_TIME);
    e.call(
        SHOW_MESSAGE,
        &args![text, 0u32, MESSAGE_ICON, 0u32, time, 0u32],
    );
}

// Typed from 00969fa0
/// The player's sleep/wait request.
pub fn fn_00969fa0(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    if e.vcall(this.addr(), 0x448, &args![]).bool() {
        show_message(e, MESSAGE_FIRST);
        return;
    }
    if typed_call!(
        super::FAMILY,
        0x0095_3c80,
        super::methods::process_lists_test_process_lists(e, crate::word_as(this))
    ) {
        show_message(e, MESSAGE_SECOND);
        return;
    }
    let distance: f32 = e.global(SLEEP_TEST_DISTANCE);
    let place = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    let position = e.vcall(this.addr(), 0x1f4, &args![]).u32();
    if typed_call!(
        super::FAMILY,
        0x0088_5520,
        super::actor_steps::is_under_water(
            e,
            crate::word_as(this),
            crate::word_as(position),
            crate::word_as(place),
            crate::word_as(distance)
        )
    ) {
        show_message(e, MESSAGE_THIRD);
        return;
    }
    let the_player = player(e);
    let interior = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d10,
        crate::cell_refs::reference_streams::tes_object_refr_get_interior(
            e,
            crate::word_as(the_player)
        )
    );
    if typed_call!(
        super::FAMILY,
        0x0097_64a0,
        super::process_lists::fn_009764a0(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(u32::from(interior))
        )
    ) {
        show_message(e, MESSAGE_FOURTH);
        return;
    }
    let controller = typed_call!(
        super::FAMILY,
        0x0093_06d0,
        super::mobile_object::char_controller(e, crate::word_as(the_player))
    );
    if typed_call!(
        crate::dispatch::FAMILY,
        0x005c_0880,
        crate::dispatch::forward::tesscriptfunctions_forward_to_member_controller_part_value(
            e,
            crate::word_as(controller)
        )
    ) == 1
    {
        show_message(e, MESSAGE_FIFTH);
        return;
    }
    let controller = typed_call!(
        super::FAMILY,
        0x0093_06d0,
        super::mobile_object::char_controller(e, crate::word_as(the_player))
    );
    if typed_call!(
        crate::dispatch::FAMILY,
        0x005c_0880,
        crate::dispatch::forward::tesscriptfunctions_forward_to_member_controller_part_value(
            e,
            crate::word_as(controller)
        )
    ) == 2
    {
        show_message(e, MESSAGE_FIFTH);
        return;
    }
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(the_player))
    );
    if (typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_44c0,
        crate::cell_refs::components::tesobjectcell_query_world_space_flag_80000(
            e,
            crate::word_as(cell)
        )
    ) != 0)
        || !(typed_call!(
            super::FAMILY,
            0x0094_4360,
            super::lifecycle::playercharacter_get_b_can_wait(e, crate::word_as(the_player))
        ) != 0)
    {
        show_message(e, MESSAGE_SIXTH);
        return;
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0050_98e0,
        crate::forms::methods::tesfurniture_get_offset(e, crate::word_as(PROCESS_LISTS))
    ) {
        show_message(e, MESSAGE_SEVENTH);
        return;
    }
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        if e.vcall(process, 0x764, &args![]).f64() != 0.0 {
            show_message(e, MESSAGE_SEVENTH);
            return;
        }
    }
    if typed_call!(
        crate::magic::FAMILY,
        0x0082_2e00,
        crate::magic::magic_target::loses_health(e, crate::word_as(the_player.addr() + 0x94))
    ) {
        show_message(e, MESSAGE_EIGHTH);
        return;
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0070_54f0,
        crate::interface::interface_cpp::interface_create_sleep_menu(e, 1u8)
    );
}

// Typed from 0096a280
/// Constructor: runs the base initialiser `0096a390(size)` and installs the
/// vtable `0108b474`.
pub fn fn_0096a280(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    typed_call!(FAMILY, 0x0096_a390, fn_0096a390(e, this, size));
    e.mem.set_u32(this.addr(), MAP_VTABLE);
    this
}

// Typed from 0096a2b0
/// The address of element `index` of a `BSSimpleArray` of 0x68-byte elements.
pub fn fn_0096a2b0(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    Ptr::new(typed_call!(
        FAMILY,
        0x0096_a330,
        fn_0096a330(e, this, index)
    ))
}

// Typed from 0096a2d0
/// Constructor of a two-word object: clears both words.
pub fn fn_0096a2d0(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + 4, 0);
    this
}

// Typed from 0096a300
/// `NiTMap<unsigned_int_unsigned_char>::_scalar_deleting_destructor_` (Xbox
/// PDB).
pub fn fn_0096a300(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0096_a4b0, fn_0096a4b0(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0096a330
pub fn fn_0096a330(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    index
        .wrapping_mul(0x68)
        .wrapping_add(e.mem.u32(this.addr() + 4))
}

// Typed from 0096a350
/// The 16-bit word at +4 of the object.
pub fn fn_0096a350(e: &mut Engine, this: Ptr) -> u32 {
    u32::from(e.mem.u16(this.addr() + 4))
}

// Typed from 0096a370
pub fn fn_0096a370(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    index
        .wrapping_mul(0x30)
        .wrapping_add(e.mem.u32(this.addr()))
}

// Typed from 0096a390
/// Initialiser of the hash table base.
pub fn fn_0096a390(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    e.mem.set_u32(this.addr(), HASH_TABLE_VTABLE);
    e.mem.set_u32(this.addr() + 4, size);
    e.mem.set_u32(this.addr() + 0xc, 0);
    let bytes = size << 2;
    let buckets = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(bytes))
    ))
    .u32();
    e.mem.set_u32(this.addr() + 8, buckets);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(buckets),
            crate::word_as(0u32),
            crate::word_as(bytes)
        )
    );
    this
}

// Typed from 0096a400
/// Advances a hash table iterator.
pub fn fn_0096a400(e: &mut Engine, this: Ptr, position: Ptr, key: Ptr, value: Ptr) {
    let item = e.mem.u32(position.addr());
    let item_key = e.mem.u32(item + 4);
    e.mem.set_u32(key.addr(), item_key);
    let item_value = e.mem.u8(item + 8);
    e.mem.set_u8(value.addr(), item_value);
    let next = e.mem.u32(item);
    if next != 0 {
        e.mem.set_u32(position.addr(), next);
        return;
    }
    let mut bucket = e.vcall(this.addr(), 4, &args![item_key]).u32();
    let count = e.mem.u32(this.addr() + 4);
    loop {
        bucket = bucket.wrapping_add(1);
        if bucket >= count {
            e.mem.set_u32(position.addr(), 0);
            return;
        }
        let buckets = e.mem.u32(this.addr() + 8);
        let first = e.mem.u32(buckets + bucket * 4);
        if first != 0 {
            e.mem.set_u32(position.addr(), first);
            return;
        }
    }
}

// Typed from 0096a4b0
/// Destructor of the map class whose vtable is `0108b474`.
pub fn fn_0096a4b0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    typed_call!(FAMILY, 0x0096_a510, fn_0096a510(e, this));
}

// Typed from 0096a510
/// Destructor of the hash table base.
pub fn fn_0096a510(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), HASH_TABLE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let buckets = e.mem.u32(this.addr() + 8);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
}

// Typed from 0096a540
/// Clears the item's byte at +8 and passes `item` to `006b8310` on the
/// sub-object at +0xc.
pub fn fn_0096a540(e: &mut Engine, this: Ptr, item: u32) {
    e.mem.set_u8(item.wrapping_add(8), 0);
    typed_call!(
        crate::pathing::FAMILY,
        0x006b_8310,
        crate::pathing::search::free_item(
            e,
            crate::word_as(this.addr() + 0xc),
            crate::word_as(item)
        )
    );
}

// Typed from 0096a570
/// Constructor of the `BSSimpleArray<ItemChange *>` (vtable `0108b4b4`).
pub fn fn_0096a570(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), ITEM_CHANGE_ARRAY_VTABLE);
    typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 0096a5a0
/// Destructor of the `BSSimpleArray<ItemChange *>`.
pub fn fn_0096a5a0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ITEM_CHANGE_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8)
    );
}

// Typed from 0096a5c0
/// Constructor of the `BSSimpleArray<TESAmmo *>` (vtable `0108b4c8`).
pub fn fn_0096a5c0(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), AMMO_ARRAY_VTABLE);
    typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 0096a5f0
/// Destructor of the `BSSimpleArray<TESAmmo *>`.
pub fn fn_0096a5f0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), AMMO_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8)
    );
}

// Typed from 0096a610
/// `SetAtGrow` on the array object, at the 16-bit index stored at +0xa.
pub fn fn_0096a610(e: &mut Engine, this: Ptr, value: u32) {
    let index = u32::from(e.mem.u16(this.addr() + 0xa));
    typed_call!(
        crate::dispatch::FAMILY,
        0x0047_0000,
        crate::dispatch::misc_018::ni_t_array_set_at_grow(
            e,
            crate::word_as(this),
            crate::word_as(index),
            crate::word_as(value)
        )
    );
}

// Typed from 0096a640
/// Constructor: runs `0096a7b0(first, second)` and installs vtable
/// `0108b4dc`.
pub fn fn_0096a640(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    typed_call!(FAMILY, 0x0096_a7b0, fn_0096a7b0(e, this, first, second));
    e.mem.set_u32(this.addr(), TABLE_ARRAY_DERIVED_VTABLE);
    this
}

// Typed from 0096a670
/// `NiTMapBase<...>::_scalar_deleting_destructor_` (Xbox PDB).
pub fn fn_0096a670(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0096_a510, fn_0096a510(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0096a6a0
/// `BSSimpleArray<ItemChange *>::_scalar_deleting_destructor_` (Xbox PDB).
pub fn fn_0096a6a0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0096_a5a0, fn_0096a5a0(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0096a6d0
/// `BSSimpleArray<TESAmmo *>::_scalar_deleting_destructor_` (Xbox PDB).
pub fn fn_0096a6d0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0096_a5f0, fn_0096a5f0(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0096a7b0
/// Constructor of a fixed-capacity array.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the capacity and the grow size as 16-bit words.
pub fn fn_0096a7b0(e: &mut Engine, this: Ptr, capacity: u32, grow: u32) -> Ptr {
    let capacity = capacity as u16;
    e.mem.set_u32(this.addr(), CAPACITY_ARRAY_VTABLE);
    e.mem.set_u16(this.addr() + 8, capacity);
    e.mem.set_u16(this.addr() + 0xe, grow as u16);
    e.mem.set_u16(this.addr() + 0xa, 0);
    e.mem.set_u16(this.addr() + 0xc, 0);
    if capacity > 0 {
        let buffer = typed_call!(
            crate::forms::FAMILY,
            0x0096_afc0,
            crate::forms::methods::allocate_words(e, u32::from(capacity))
        )
        .addr();
        e.mem.set_u32(this.addr() + 4, buffer);
    } else {
        e.mem.set_u32(this.addr() + 4, 0);
    }
    this
}
