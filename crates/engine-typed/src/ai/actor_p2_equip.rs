//! The equipment and furniture functions of the `Actor` source unit's part 2 (batch ai-004): what
//! equips and takes off an actor's items and what puts it on furniture and takes it off at once.
//!
//! - `Actor::QueueEquipObject` (`0088c650`) and `Actor::QueueUnEquipObject` (`0088c790`): the
//!   equip or removal made at once or queued in the process (its slot 0x178).
//! - `Actor::EquipObject` (`0088c830`): by the item's form type, the broken and locked items'
//!   refusals with the player's messages, the book's read, the food's eating, the potion's drink
//!   (or the player's poison choice and the statistics it counts), the ammo's swap, and the worn
//!   items' (armor, light, type 0x1a) use test, the torch's sound and the notifications; with the
//!   player's power armour training byte (`0088d2d0`).
//! - `Actor::AddWornItem` (`0088db20`): the items in the biped slots the new one fills taken off
//!   (each through `UnEquipObject`), the held weapon or ammo replaced, the inventory changes'
//!   equip, the NPC's worn object, the enchantment's preload and the refraction; with the biped
//!   data's slot entry (`0088e0f0`).
//! - `Actor::UnEquipObject` (`0088d7d0`): the refusal of an item that cannot be taken off, the
//!   armor's magic effects and the player's queued enchantment, the weapon's sounds and the
//!   process's held items; with the container changes' removal and the enchantment's unload
//!   (`0088e110`).
//! - `Actor::PutActorInChairBedQuick` (`0088d2f0`) and `Actor::GetOutofFurnitureQuick`
//!   (`0088d640`).
//!
//! **Seams.** Each extender test the translation makes stays at its point: JIP LN NVSE's
//! `EquipAidItem` after an aid item's equip (`0x88C74E`) and `LockEquipment` at the first type test
//! (`0x88C87A`), both behind their hook's users; xNVSE's three `AddWornItem` calls (`0x88CAEB`,
//! `0x88CB97`, `0x88CD11`); JIP's G14 word for a worn item's removal (`0x88DCDC`), behind the fixes
//! bit. The calls to `SetActionFlag` (`005ac750`, overridable: by address) keep the item as the
//! caller word JIP's `MarkScriptEvent` reads.
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls; the
//! other families' typed functions are typed calls too (the leaves, the extra data's lists and
//! sound handles, the inventory count, the extra data lookup, the C runtime's dynamic cast, the
//! magic target's dispel and update, the potions' tests, the matrix and point maths, the player's
//! readers and animation, the animation group's type). Every other callee is called by address
//! (the two equip steps that hold an extender's seam, `008c1940` and `008c17c0`, among them),
//! every slot through the slot, as the exe calls them.
//!
//! **Threads and floats.** These run on main and on the AI threads. Their floats are moved or
//! compared, never computed: the item's health against the exe's double 0.0, a callee's `ST0`
//! answer handed on as a float word, the message's duration and the refraction value loaded and
//! stored as the exe's `FLD`/`FSTP` does (a signalling NaN quieted).

use super::actor_core_values::form_type;
use super::actor_frame::process_of;
use super::{
    actor_life_state, actor_magic, actor_melee, actor_p2_speed, actor_p3, actor_p6,
    actor_reactions, actor_steps, mobile_object, movement, word_as, FAMILY,
};
use crate::culling::layout::{NiMatrix3, NiPoint3};
use crate::magic::{self, alchemy_item, effect_item_list, magic_target};
use crate::{animation, crt, dispatch, draw, extra_data, game_update, pathing};
use engine_core::extend::{jip_patches, Hook};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The save/load game object, the combat object and the data handler (their pointers).
const SAVE_LOAD_GAME: u32 = 0x011d_df38;
const COMBAT_OBJECT: u32 = 0x011d_e45c;
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The exe's 0.0 as a double, the message's duration (a float) and the icon's path.
const ZERO_DOUBLE: u32 = 0x0101_2060;
const MESSAGE_DURATION: u32 = 0x0101_62c0;
const MESSAGE_ICON: u32 = 0x0102_08a0;
/// The message settings.
const POWER_ARMOR_MESSAGE: u32 = 0x011d_3540;
const CANNOT_WEAR_MESSAGE: u32 = 0x011d_42ac;
const BROKEN_ITEM_MESSAGE: u32 = 0x011d_213c;
const CANNOT_USE_MESSAGE: u32 = 0x011d_39fc;
const EQUIP_FAILED_MESSAGE: u32 = 0x011d_201c;
const CANNOT_REMOVE_MESSAGE: u32 = 0x011d_3864;
/// The sound name `ITMTorchHeldEquip`, the format of the furniture's missing animation and the two
/// run-time type descriptors `AddWornItem` casts between.
const TORCH_EQUIP_SOUND_NAME: u32 = 0x0108_48d8;
const NO_ANIMATION_FORMAT: u32 = 0x0108_48ec;
const CAST_SOURCE_TYPE: u32 = 0x0118_3028;
const CAST_TARGET_TYPE: u32 = 0x0118_3978;

/// The form types the equip code switches on: armor, book, 0x1a, food, light, weapon, ammo,
/// potion, 0x33.
const ARMOR: u32 = 0x18;
const BOOK: u32 = 0x19;
const TYPE_1A: u32 = 0x1a;
const FOOD: u32 = 0x1d;
const LIGHT: u32 = 0x1e;
const WEAPON: u32 = 0x28;
const AMMO: u32 = 0x29;
const POTION: u32 = 0x2f;
const TYPE_33: u32 = 0x33;
/// The action flags set for a used item and a removed one.
const USED: u32 = 2;
const REMOVED: u32 = 8;
/// The biped slots the equip code walks.
const BIPED_SLOTS: u32 = 0x14;

/// The actor's process (+0x68), its magic target (+0x94).
const MAGIC_TARGET: u32 = 0x94;

/// Callees by address.
const SET_ACTION_FLAG: u32 = 0x005a_c750;
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const CREATE_MESSAGE: u32 = 0x0040_3df0;
const CREATE_MESSAGE_ALT: u32 = 0x004c_69f0;
const EXTRA_LIST_CAN_NOT_WEAR: u32 = 0x0041_8b10;
const PLAYER_AMMO_SWAP_HELPER: u32 = 0x0094_62c0;
const ITEM_HAS_MOD_EFFECT_ACTIVE: u32 = 0x004b_da70;
const FORM_CLIP_ROUNDS: u32 = 0x004f_e160;
const PLAYER_POISON_CHOICE: u32 = 0x0095_e6f0;
const ACTOR_DRINK_POTION: u32 = 0x008c_1f80;
const DATA_HANDLER_GET_SOUND: u32 = 0x0046_16c0;
const MATRIX_MAKE_ROTATION: u32 = 0x004a_0c90;
const SET_MARKER_USED: u32 = 0x0056_8020;
const CONTROLLER_SET_POSITION: u32 = 0x0056_20e0;
const REFERENCE_FULL_NAME: u32 = 0x0055_d520;
const LOG_MESSAGE: u32 = 0x005b_5e40;
const PLAYER_REMOVE_QUEUED_ENCHANTMENT: u32 = 0x0095_eb10;
const INVENTORY_WORN_ITEM: u32 = 0x004c_8c10;

/// A word's low byte (a byte argument or answer).
#[allow(clippy::cast_possible_truncation)]
fn low_byte(word: u32) -> u8 {
    word as u8
}

/// A word as the exe's signed integer.
fn signed(word: u32) -> i32 {
    i32::from_le_bytes(word.to_le_bytes())
}

/// The reference's extra data list (`005d43c0`, by address).
pub(super) fn extra_list(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    )
}

/// Whether the combat object answers its test (`0047c850`, the draw family's: false).
fn combat_test(e: &mut Engine) -> bool {
    let combat_object = e.mem.u32(COMBAT_OBJECT);
    typed_call!(
        draw::FAMILY,
        0x0047_c850,
        draw::shapes::answers_false(e, combat_object)
    )
}

/// `SetActionFlag` (`005ac750`, overridable: by address) on `target` with `list`, the item as the
/// caller word JIP LN NVSE's `MarkScriptEvent` reads while it has users.
fn set_action_flag(e: &mut Engine, item: u32, target: u32, list: u32, flag: u32) {
    let _caller = e.mark_caller_word(Hook::MarkScriptEvent, item);
    e.call(SET_ACTION_FLAG, &args![target, list, flag]);
}

/// Shows a message: `creator` (`00403df0`, typed, or `004c69f0`) makes it from the setting, then
/// `QueueUIMessage` (`007052f0`, overridable: by address) shows it with the icon and the duration
/// (`FLD`/`FSTP`: a signalling NaN quieted).
fn show_message(e: &mut Engine, creator: u32, setting: u32, icon: u32) {
    let duration = x87_quiet_bits(e.mem.u32(MESSAGE_DURATION));
    let message = if creator == CREATE_MESSAGE {
        typed_call!(
            game_update::FAMILY,
            0x0040_3df0,
            game_update::readers::setting_string(e, setting)
        )
    } else {
        e.call(creator, &args![setting]).u32()
    };
    e.call(
        SHOW_MESSAGE,
        &args![message, 0u32, icon, 0u32, duration, 0u32],
    );
}

// Typed from 0088c650
/// `Actor::QueueEquipObject`: form types 0x19, 0x1d and 0x2f are equipped at once (then JIP's
/// `EquipAidItem` seam, while the hook has users); for 0x18, 0x28, 0x29 and 0x33 the equip is made
/// at once when the actor has no process, its process level is above 1, it is the player in a
/// menu or the save/load object's flag 2 is set, and is queued in the process (slot 0x178)
/// otherwise. Other types do nothing.
#[allow(clippy::too_many_arguments)]
pub fn queue_equip_object(
    e: &mut Engine,
    this: Ptr,
    item: Ptr,
    count: i32,
    extra: Ptr,
    flag_a: u8,
    flag_b: u8,
    flag_c: u8,
) {
    let actor = this.addr();
    match form_type(e, item.addr()) {
        ARMOR | WEAPON | AMMO | TYPE_33 => {
            let process = process_of(e, actor);
            let at_once = process == 0
                || signed(typed_call!(
                    leaf::FAMILY,
                    0x0045_cd60,
                    leaf::word_at_28(e, process)
                )) > 1
                || (actor == e.mem.u32(PLAYER)
                    && typed_call!(
                        crate::interface::FAMILY,
                        0x0070_2360,
                        crate::interface::interface_cpp::interface_is_in_menu_mode(e)
                    ))
                || {
                    let save_load = e.mem.u32(SAVE_LOAD_GAME);
                    typed_call!(
                        extra_data::FAMILY,
                        0x0042_ce10,
                        extra_data::classes::flag_2_of_244(e, save_load)
                    )
                };
            if at_once {
                typed_call!(
                    FAMILY,
                    0x0088_c830,
                    equip_object(e, this, item, count, extra, flag_a, flag_b, flag_c)
                );
            } else {
                e.vcall(
                    process,
                    0x178,
                    &args![
                        actor, 1u32, item, count, extra, flag_a, flag_b, 0u32, 0u32, 0u32, flag_c
                    ],
                );
            }
        }
        BOOK | FOOD | POTION => {
            typed_call!(
                FAMILY,
                0x0088_c830,
                equip_object(e, this, item, count, extra, flag_a, flag_b, flag_c)
            );
            if e.hook_users(Hook::EquipAidItem) != 0 {
                e.site(0x0088_c74e, &[item.addr(), actor]);
            }
        }
        _ => {}
    }
}

// Typed from 0088c790
/// `Actor::QueueUnEquipObject`: queues the removal in the process (slot 0x178) when the actor has
/// a process at level 0 or 1 and is not the player in a menu; otherwise removes at once.
#[allow(clippy::too_many_arguments)]
pub fn queue_un_equip_object(
    e: &mut Engine,
    this: Ptr,
    item: Ptr,
    count: i32,
    extra: Ptr,
    flag_a: u8,
    flag_b: u8,
    flag_c: u8,
) {
    let actor = this.addr();
    let process = process_of(e, actor);
    if process != 0
        && signed(typed_call!(
            leaf::FAMILY,
            0x0045_cd60,
            leaf::word_at_28(e, process)
        )) <= 1
        && (actor != e.mem.u32(PLAYER)
            || !typed_call!(
                crate::interface::FAMILY,
                0x0070_2360,
                crate::interface::interface_cpp::interface_is_in_menu_mode(e)
            ))
    {
        e.vcall(
            process,
            0x178,
            &args![actor, 0u32, item, count, extra, 0u32, 0u32, 0u32, flag_a, flag_b, flag_c],
        );
        return;
    }
    typed_call!(
        FAMILY,
        0x0088_d7d0,
        un_equip_object(e, this, item, count, extra, flag_a, flag_b, flag_c)
    );
}

/// The words of `AddWornItem`'s seams: the actor, the item, the count, the extra list, the flag.
fn worn_words(actor: u32, form: u32, count: i32, extra: u32, flag: u8) -> [u32; 5] {
    [
        actor,
        form,
        u32::from_le_bytes(count.to_le_bytes()),
        extra,
        u32::from(flag),
    ]
}

/// `AddWornItem` at one of `EquipObject`'s calls: the seam's answer there, or the call.
fn add_worn_item_unless(
    e: &mut Engine,
    answer: Option<u32>,
    [actor, form, count, extra, flag]: [u32; 5],
) -> u8 {
    match answer {
        Some(answer) => low_byte(answer),
        None => typed_call!(
            FAMILY,
            0x0088_db20,
            add_worn_item(
                e,
                Ptr::new(actor),
                Ptr::new(form),
                signed(count),
                Ptr::new(extra),
                low_byte(flag)
            )
        ),
    }
}

/// The torch part of `EquipObject`: for a form of type 0x1e whose sound `ITMTorchHeldEquip`
/// exists, plays it (flags 0x120 when the player is in a menu, 0x102 otherwise).
fn equip_torch_sound(e: &mut Engine, actor: u32, form: u32, is_player: bool) {
    if form_type(e, form) != LIGHT {
        return;
    }
    let handler = e.mem.u32(DATA_HANDLER);
    let sound = e
        .call(
            DATA_HANDLER_GET_SOUND,
            &args![handler, TORCH_EQUIP_SOUND_NAME],
        )
        .u32();
    if sound == 0 {
        return;
    }
    e.with_stack(0x40, |e, frame| {
        let handle = frame.addr();
        let out = handle + 0x20;
        typed_call!(
            extra_data::FAMILY,
            0x0041_a250,
            extra_data::access::sound_handle_init(e, handle)
        );
        let flags = if is_player
            && typed_call!(
                crate::interface::FAMILY,
                0x0070_2360,
                crate::interface::interface_cpp::interface_is_in_menu_mode(e)
            ) {
            0x120u32
        } else {
            0x102u32
        };
        let argument = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
        typed_call!(
            FAMILY,
            0x0093_3150,
            mobile_object::play_sound_id(
                e,
                Ptr::new(actor),
                word_as(out),
                word_as(argument),
                0u8,
                word_as(flags),
                1u32
            )
        );
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, out)
        );
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, handle)
        );
    });
}

/// The statistics `EquipObject` counts for a potion an actor with slot 0x360 uses: 9 for a food
/// item, else 6, 8, 7 or 0x1a when the potion is one of four default objects (0, 3, 2, 0x15), else
/// 0x13 for water.
fn count_potion_statistic(e: &mut Engine, potion: u32) {
    if typed_call!(
        magic::FAMILY,
        0x0040_30b0,
        alchemy_item::addiction_item(e, Ptr::new(potion))
    ) != 0
    {
        typed_call!(
            crate::forms::FAMILY,
            0x004d_5c60,
            crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(9u32))
        );
        return;
    }
    for (default_object, statistic) in [(0u32, 6u32), (3, 8), (2, 7), (0x15, 0x1a)] {
        if potion
            == typed_call!(
                crate::forms::FAMILY,
                0x0058_db10,
                crate::forms::bgs_default_object_manager::get_default_object(
                    e,
                    crate::word_as(default_object)
                )
            )
        {
            typed_call!(
                crate::forms::FAMILY,
                0x004d_5c60,
                crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(statistic))
            );
            return;
        }
    }
    if typed_call!(
        magic::FAMILY,
        0x0040_36d0,
        alchemy_item::is_water(e, Ptr::new(potion))
    ) {
        typed_call!(
            crate::forms::FAMILY,
            0x004d_5c60,
            crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(0x13u32))
        );
    }
}

// Typed from 0088c830
/// `Actor::EquipObject`: uses or equips `item` by its form type. Armor and weapons refuse broken
/// items (the health from the extra data 0x25 or the form), books are read, food eaten, potions
/// drunk (or offered as poison to the player), ammo swapped, and light, 0x1a and armor go through
/// `AddWornItem` after the use test. The player gets a message for each refusal. `flag_b` lets an
/// item that cannot be worn through, `flag_a` picks the other notify step for the player and
/// `flag_c` asks for the final notification.
#[allow(clippy::too_many_arguments)]
pub fn equip_object(
    e: &mut Engine,
    this: Ptr,
    item: Ptr,
    count: i32,
    extra: Ptr,
    flag_a: u8,
    flag_b: u8,
    flag_c: u8,
) {
    let (actor, form, list) = (this.addr(), item.addr(), extra.addr());
    let mut count = count;
    let player = e.mem.u32(PLAYER);
    let is_player = actor == player;
    let mut unsupported = false;
    let mut action_flag_pending = true;
    let mut notify_flag = 0u32;
    typed_call!(
        FAMILY,
        0x0088_4f80,
        actor_p2_speed::clear_cached_speeds(e, Ptr::new(actor))
    );
    if e.hook_users(Hook::LockEquipment) != 0 && e.site(0x0088_c87a, &[form, actor]).is_some() {
        return;
    }
    if form_type(e, form) == AMMO && e.vcall(form, 0x94, &[]).bool() {
        set_action_flag(e, form, actor, list, USED);
        let own = extra_list(e, actor);
        set_action_flag(e, form, form, own, USED);
        return;
    }
    if is_player
        && typed_call!(
            FAMILY,
            0x0088_d2d0,
            power_armor_training(e, Ptr::new(player))
        ) == 0
        && form != 0
        && form_type(e, form) == ARMOR
        && typed_call!(
            crate::forms::FAMILY,
            0x0048_0d10,
            crate::forms::fields::tes_biped_model_form_is_power_armor(
                e,
                crate::word_as(form.wrapping_add(0x70))
            )
        )
    {
        show_message(e, CREATE_MESSAGE, POWER_ARMOR_MESSAGE, MESSAGE_ICON);
        return;
    }
    if list != 0 && e.call(EXTRA_LIST_CAN_NOT_WEAR, &args![list]).bool() && flag_b == 0 {
        if is_player {
            show_message(e, CREATE_MESSAGE, CANNOT_WEAR_MESSAGE, MESSAGE_ICON);
        }
        return;
    }
    let changes = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_f220,
        crate::forms::component_queries::inventory_changes_get_inventory_changes(
            e,
            crate::word_as(actor)
        )
    );
    let held_count = typed_call!(
        dispatch::FAMILY,
        0x004c_8f30,
        dispatch::refs::item_count(e, Ptr::new(changes), form)
    );
    if form_type(e, form) != AMMO
        && form_type(e, form) != WEAPON
        && list != 0
        && typed_call!(
            extra_data::FAMILY,
            0x0041_8ab0,
            extra_data::access::worn(e, list, false)
        )
    {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_0db0,
        crate::forms::biped::model_of(e, crate::word_as(form))
    );
    if held_count < 1 {
        return;
    }
    if count < 1 && form_type(e, form) == AMMO {
        count = held_count;
    }
    let mut health_data = 0u32;
    if list != 0 {
        health_data = typed_call!(
            dispatch::FAMILY,
            0x0041_0220,
            dispatch::extra::get_extra_data(e, extra, 0x25)
        )
        .addr();
    }
    let health = if health_data != 0 {
        f64::from(e.mem.f32(health_data.wrapping_add(0xc)))
    } else {
        f64::from(typed_call!(
            crate::forms::FAMILY,
            0x0048_73d0,
            crate::forms::methods::tes_health_form_get_form_health(e, crate::word_as(form))
        ))
    };
    let zero = f64::from_bits(e.mem.u64(ZERO_DOUBLE));
    let mut equip_step = false;
    match form_type(e, form) {
        WEAPON => {
            if count > 1
                && !typed_call!(
                    crate::forms::FAMILY,
                    0x004c_0bf0,
                    crate::forms::operations::inventorychanges_test_in_order(
                        e,
                        crate::word_as(form)
                    )
                )
            {
                count = 1;
            }
            if health > zero {
                let words = worn_words(actor, form, count, list, flag_b);
                let answer = e.site(0x0088_caeb, &words);
                add_worn_item_unless(e, answer, words);
            } else if is_player {
                show_message(e, CREATE_MESSAGE, BROKEN_ITEM_MESSAGE, MESSAGE_ICON);
                action_flag_pending = false;
            }
            if is_player {
                typed_call!(
                    FAMILY,
                    0x0096_27f0,
                    super::playercharacter_p3::fn_009627f0(e, crate::word_as(player))
                );
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0094_62c0,
                    crate::ai::player_character::player_character_ammo_swap_helper(
                        e,
                        crate::word_as(player),
                        crate::word_as(0u32),
                        crate::word_as(1u32)
                    )
                );
            }
            e.vcall(actor, 0x3c4, &[]);
            typed_call!(
                FAMILY,
                0x008b_be00,
                actor_p6::reset_float_188(e, Ptr::new(actor))
            );
            typed_call!(
                FAMILY,
                0x008a_cba0,
                actor_life_state::clear_cached_flag_8(e, Ptr::new(actor))
            );
            typed_call!(
                FAMILY,
                0x008c_1940,
                super::actor_p7::update_equip_speed(e, crate::word_as(actor))
            );
            typed_call!(
                FAMILY,
                0x008c_17c0,
                super::actor_p7::update_reload_speed(e, crate::word_as(actor))
            );
        }
        TYPE_33 => {
            let words = worn_words(actor, form, count, list, flag_b);
            let answer = e.site(0x0088_cb97, &words);
            add_worn_item_unless(e, answer, words);
            typed_call!(
                FAMILY,
                0x0096_27f0,
                super::playercharacter_p3::fn_009627f0(e, crate::word_as(player))
            );
            e.vcall(actor, 0x3c4, &[]);
        }
        ARMOR => {
            // `test ah, 0x41` / `JP`: above 0.0, or unordered.
            if health > zero || health.is_nan() {
                e.vcall(actor, 0x3c4, &[]);
                equip_torch_sound(e, actor, form, is_player);
                equip_step = true;
            } else {
                if e.vcall(actor, 0x360, &[]).bool() {
                    show_message(e, CREATE_MESSAGE, BROKEN_ITEM_MESSAGE, MESSAGE_ICON);
                }
                action_flag_pending = false;
            }
        }
        LIGHT => {
            equip_torch_sound(e, actor, form, is_player);
            equip_step = true;
        }
        TYPE_1A => equip_step = true,
        AMMO => {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            let held = e.vcall(process, 0x148, &[]).u32();
            let held_form = if held == 0 {
                0
            } else {
                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, held))
            };
            if held_form != 0
                && !(10..=13).contains(
                    &engine_core::abi::RetVal::into_ret(typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_6390,
                        crate::cell_refs::methods::modelloader_get_current_weapon(
                            e,
                            crate::word_as(held_form)
                        )
                    ))
                    .u32(),
                )
            {
                let mod_active =
                    u32::from(e.call(ITEM_HAS_MOD_EFFECT_ACTIVE, &args![held, 2u32]).u8());
                let rounds = e
                    .call(FORM_CLIP_ROUNDS, &args![held_form, mod_active])
                    .u32();
                count = typed_call!(
                    crate::forms::FAMILY,
                    0x004a_8f20,
                    crate::forms::methods::object_get_2(
                        e,
                        crate::word_as(rounds),
                        crate::word_as(count)
                    )
                );
            }
            if engine_core::abi::RetVal::into_ret(typed_call!(
                crate::refr_3d::FAMILY,
                0x0057_0f60,
                crate::refr_3d::set_3d::fn_00570f60(e)
            ))
            .i32()
                > 0
            {
                typed_call!(
                    FAMILY,
                    0x008c_e180,
                    super::run_008ce180::remove_arrows(
                        e,
                        crate::word_as(form),
                        crate::word_as(count),
                        crate::word_as(actor),
                        true,
                        true
                    )
                );
            }
            let storage = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0xcu32)
            )
            .addr();
            let change = if storage == 0 {
                0
            } else {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_c550,
                    crate::forms::component_queries::item_change_item_change(
                        e,
                        crate::word_as(storage),
                        crate::word_as(form),
                        crate::word_as(count)
                    )
                )
                .addr()
            };
            let process = process_of(e, actor);
            e.vcall(process, 0x168, &args![change]);
        }
        FOOD => {
            set_action_flag(e, form, actor, list, USED);
            if !e.vcall(form, 0x94, &[]).bool() {
                typed_call!(
                    FAMILY,
                    0x008c_1de0,
                    actor_magic::eat(
                        e,
                        Ptr::new(actor),
                        Ptr::new(form),
                        Ptr::new(list),
                        !is_player
                    )
                );
                typed_call!(
                    FAMILY,
                    0x008a_ded0,
                    actor_melee::play_pickup_sound(e, Ptr::new(actor), Ptr::new(form), 1u8, 1u8)
                );
            } else if is_player {
                show_message(e, CREATE_MESSAGE, CANNOT_USE_MESSAGE, MESSAGE_ICON);
            }
            return;
        }
        BOOK => {
            if e.vcall(actor, 0x360, &[]).bool()
                && engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::forms::FAMILY,
                    0x0051_4fd0,
                    crate::forms::methods::tesobjectbook_query_to_actor_value(
                        e,
                        crate::word_as(form)
                    )
                ))
                .i32()
                    != -1
                && engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0051_5040,
                    crate::forms::inventory_updates::tes_object_book_read(
                        e,
                        crate::word_as(form),
                        crate::word_as(actor)
                    )
                )
            {
                e.vcall(
                    actor,
                    0x17c,
                    &args![form, list, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
                );
                typed_call!(
                    FAMILY,
                    0x008a_ded0,
                    actor_melee::play_pickup_sound(e, Ptr::new(actor), Ptr::new(form), 1u8, 1u8)
                );
                return;
            }
        }
        POTION => {
            notify_flag = 1;
            if form != 0 {
                if e.vcall(actor, 0x360, &[]).bool() {
                    count_potion_statistic(e, form);
                }
                if typed_call!(
                    magic::FAMILY,
                    0x0040_5da0,
                    effect_item_list::can_be_poison(e, Ptr::new(form.wrapping_add(0x3c)))
                ) {
                    if is_player {
                        engine_core::typed_call!(
                            crate::ai::FAMILY,
                            0x0095_e6f0,
                            crate::ai::player_character_p3::fn_0095e6f0(
                                e,
                                crate::word_as(player),
                                crate::word_as(form)
                            )
                        );
                        return;
                    }
                } else {
                    for notification in [5u32, 9] {
                        engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x005f_5950,
                            crate::forms::challenge::count_event(
                                e,
                                crate::word_as(notification),
                                crate::word_as(1u32),
                                crate::word_as(form),
                                crate::word_as(0u32),
                                crate::word_as(0u32),
                                crate::word_as(0u32),
                                crate::word_as(0u32)
                            )
                        );
                    }
                    set_action_flag(e, form, actor, list, USED);
                    if e.call(ACTOR_DRINK_POTION, &args![actor, form, list, !is_player])
                        .bool()
                    {
                        typed_call!(
                            FAMILY,
                            0x008a_ded0,
                            actor_melee::play_pickup_sound(
                                e,
                                Ptr::new(actor),
                                Ptr::new(form),
                                1u8,
                                word_as(notify_flag)
                            )
                        );
                    }
                    return;
                }
            }
        }
        _ => unsupported = true,
    }
    if equip_step {
        if typed_call!(
            crate::magic::FAMILY,
            0x0080_f7d0,
            crate::magic::projectiles::answers_true(
                e,
                crate::word_as(actor),
                crate::word_as(form),
                crate::word_as(list)
            )
        ) {
            if count > 1 {
                count = 1;
            }
            let words = worn_words(actor, form, count, list, flag_b);
            let answer = e.site(0x0088_cd11, &words);
            if add_worn_item_unless(e, answer, words) != 0 {
                if is_player && flag_a == 0 {
                    engine_core::typed_call!(crate::ai::FAMILY, 0x0095_ea30, crate::ai::process_actions::playercharacter_call_member_form_get_type(e, crate::word_as(player), crate::word_as(form)); words player, form; unused list);
                } else {
                    typed_call!(
                        FAMILY,
                        0x008c_2630,
                        actor_magic::cast_enchantment(e, Ptr::new(actor), Ptr::new(form), list)
                    );
                }
                let biped = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_0db0,
                    crate::forms::biped::model_of(e, crate::word_as(form))
                )
                .addr();
                if biped != 0
                    && engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_0af0,
                        crate::forms::biped::fills_slot(
                            e,
                            crate::word_as(biped),
                            crate::word_as(6u32),
                            crate::word_as(0u32),
                            crate::word_as(0u32)
                        )
                    )
                {
                    let pipboy = typed_call!(
                        crate::interface::FAMILY,
                        0x0070_5990,
                        crate::interface::interface_cpp::interface_get_pipboy(e)
                    );
                    if pipboy != 0 {
                        typed_call!(
                            crate::interface::FAMILY,
                            0x007f_a990,
                            crate::interface::methods::invoke_step(e, crate::word_as(pipboy))
                        );
                    }
                }
            }
        } else if is_player {
            show_message(e, CREATE_MESSAGE, EQUIP_FAILED_MESSAGE, 0);
            return;
        }
    }
    if unsupported && is_player {
        show_message(e, CREATE_MESSAGE, CANNOT_WEAR_MESSAGE, MESSAGE_ICON);
    }
    if is_player && flag_c != 0 {
        typed_call!(
            FAMILY,
            0x008a_ded0,
            actor_melee::play_pickup_sound(
                e,
                Ptr::new(actor),
                Ptr::new(form),
                1u8,
                word_as(notify_flag)
            )
        );
    }
    if !combat_test(e) && action_flag_pending {
        set_action_flag(e, form, actor, list, USED);
        let own = extra_list(e, actor);
        set_action_flag(e, form, form, own, USED);
    }
}

// Typed from 0088d2d0
/// The byte +0x7c7 (the player's power armour training, in `EquipObject`).
pub fn power_armor_training(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x7c7))
}

// Typed from 0088d2f0
/// `Actor::PutActorInChairBedQuick`: puts the actor on the marker of `furniture` at once (`marker`:
/// the position at +0, the angle in thousandths at +0xc, the marker's number at +0xe). Answers 0
/// without an animation or a character controller, or when the furniture can be neither sat nor
/// slept on; 0 too (after the furniture state's reset) when the process has no animation for it;
/// else 1. With `sleeping` the actor goes to state 6 and then 9, else 1 and then 4.
pub fn put_in_chair_bed_quick(
    e: &mut Engine,
    this: Ptr,
    furniture: Ptr,
    marker: Ptr,
    marker_user: u32,
    sleeping: u8,
) -> u8 {
    let (actor, reference, at) = (this.addr(), furniture.addr(), marker.addr());
    let player = e.mem.u32(PLAYER);
    let is_player = actor == player;
    let saved_state = typed_call!(
        game_update::FAMILY,
        0x004e_af60,
        game_update::readers::third_person(e, player)
    );
    if is_player {
        typed_call!(
            crate::scripts::FAMILY,
            0x005c_4210,
            crate::scripts::lifecycle::tesscriptfunctions_initialize_field_64c(
                e,
                crate::word_as(player),
                1u8
            ); words player, 1u8);
    }
    let animation = e.vcall(actor, 0x1e4, &[]).u32();
    if animation == 0
        || typed_call!(FAMILY, 0x0093_06d0, mobile_object::char_controller(e, this)) == 0
    {
        return 0;
    }
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    if !typed_call!(
        crate::forms::FAMILY,
        0x0050_93f0,
        crate::forms::records::tes_furniture_can_sit_on(e, crate::word_as(form))
    ) && !typed_call!(
        crate::forms::FAMILY,
        0x0050_9420,
        crate::forms::records::tes_furniture_can_sleep_on(e, crate::word_as(form))
    ) {
        return 0;
    }
    let angle = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8650,
        crate::cell_refs::reference_updates::tesobjectrefr_get_offset(e, crate::word_as(at))
    );
    e.vcall(actor, 0x2c4, &args![angle]);
    let scale = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7400,
        crate::cell_refs::refr_ownership::scale(e, crate::word_as(actor))
    );
    let marker_number = u32::from(typed_call!(
        crate::forms::FAMILY,
        0x0050_94b0,
        crate::forms::fields::tesfurniture_read_u8_at_e(e, crate::word_as(at))
    ));
    e.with_stack(0x60, |e, frame| {
        let matrix = frame.addr();
        let offset = matrix + 0x30;
        let rotated = matrix + 0x40;
        let sum = matrix + 0x50;
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_9920,
            crate::forms::record_values::tes_furniture_get_marker_target_offset(
                e,
                crate::word_as(form),
                crate::word_as(offset),
                crate::word_as(marker_number),
                crate::word_as(scale)
            )
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        let angle = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8650,
            crate::cell_refs::reference_updates::tesobjectrefr_get_offset(e, crate::word_as(at))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(matrix),
                crate::word_as(angle)
            )
        );
        let result = typed_call!(
            dispatch::FAMILY,
            0x004b_4500,
            dispatch::math::rotate(
                e,
                Ptr::<NiMatrix3>::new(matrix),
                Ptr::<NiPoint3>::new(rotated),
                Ptr::<NiPoint3>::new(offset)
            )
        )
        .addr();
        for word in 0..3 {
            let value = e.mem.u32(result.wrapping_add(4 * word));
            e.mem.set_u32(offset + 4 * word, value);
        }
        let process = process_of(e, actor);
        e.vcall(process, 0x284, &args![2u32]);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8020,
            crate::cell_refs::object_refr_p2::tes_object_refr_set_marker_used(
                e,
                crate::word_as(reference),
                crate::word_as(marker_user),
                crate::word_as(1u32)
            )
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at));
        let position = typed_call!(
            pathing::FAMILY,
            0x0043_9e90,
            pathing::point::add(
                e,
                Ptr::<NiPoint3>::new(at),
                Ptr::<NiPoint3>::new(sum),
                Ptr::<NiPoint3>::new(offset)
            )
        )
        .addr();
        e.vcall(actor, 0x2a8, &args![position]);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at));
        let controller = typed_call!(FAMILY, 0x0093_06d0, mobile_object::char_controller(e, this));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_20e0,
            crate::cell_refs::object_refr::bhk_character_controller_set_position(
                e,
                crate::word_as(controller),
                crate::word_as(at)
            )
        );
        let animation = e.vcall(actor, 0x1e4, &[]).u32();
        typed_call!(
            crate::animation::FAMILY,
            0x0049_6080,
            crate::animation::anim_object::clear_group(
                e,
                crate::word_as(animation),
                crate::word_as(0x14u32),
                0.0f32
            )
        );
        if is_player {
            let animation = typed_call!(
                game_update::FAMILY,
                0x0095_0a60,
                game_update::player_steps::animation(e, player, 1)
            );
            typed_call!(
                crate::animation::FAMILY,
                0x0049_6080,
                crate::animation::anim_object::clear_group(
                    e,
                    crate::word_as(animation),
                    crate::word_as(0x14u32),
                    0.0f32
                )
            );
        }
        let marker_number = u32::from(typed_call!(
            crate::forms::FAMILY,
            0x0050_94b0,
            crate::forms::fields::tesfurniture_read_u8_at_e(e, crate::word_as(at))
        ));
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        let height = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_99c0,
            crate::forms::record_values::query_limit(
                e,
                crate::word_as(form),
                crate::word_as(marker_number)
            )
        ))
        .f32();
        typed_call!(
            FAMILY,
            0x0093_1d30,
            mobile_object::turn_by(e, Ptr::new(actor), word_as(height))
        );
        let user_byte = marker_user & 0xff;
        let process = process_of(e, actor);
        if sleeping != 0 {
            e.vcall(process, 0x4c0, &args![actor, 6u32, reference, user_byte]);
            let process = process_of(e, actor);
            e.vcall(process, 0x284, &args![1u32]);
        } else {
            e.vcall(process, 0x4c0, &args![actor, 1u32, reference, user_byte]);
        }
        let process = process_of(e, actor);
        let placed = if e.vcall(process, 0x4d8, &args![actor]).bool() {
            let process = process_of(e, actor);
            if sleeping != 0 {
                let face = typed_call!(
                    FAMILY,
                    0x008a_dcb0,
                    actor_life_state::face_animation_data(e, Ptr::new(actor))
                );
                if face != 0 {
                    e.vcall(face, 0xd8, &args![1u32, 0u32]);
                }
                e.vcall(process, 0x4c0, &args![actor, 9u32, reference, user_byte]);
            } else {
                e.vcall(process, 0x4c0, &args![actor, 4u32, reference, user_byte]);
            }
            1
        } else {
            let furniture_name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(reference))
            );
            let actor_name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
            );
            e.call(
                LOG_MESSAGE,
                &args![NO_ANIMATION_FORMAT, actor_name, furniture_name],
            );
            let process = process_of(e, actor);
            e.vcall(process, 0x4c0, &args![actor, 0u32, 0u32, 0x7fu32]);
            0
        };
        if is_player && saved_state == 0 {
            typed_call!(
                crate::scripts::FAMILY,
                0x005c_4210,
                crate::scripts::lifecycle::tesscriptfunctions_initialize_field_64c(
                    e,
                    crate::word_as(player),
                    0u8
                ); words player, 0u8);
        }
        placed
    })
}

// Typed from 0088d640
/// `Actor::GetOutofFurnitureQuick`: when the process's slot 0x4bc says the actor is on furniture,
/// clears (on a load, or with the player sleeping or resting) or blends out the furniture's
/// animation group, plays the group the actor leaves with (not for the player), resets the
/// process (slots 0x71c and 0x84) and the chase bip.
pub fn get_out_of_furniture_quick(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    let process = process_of(e, actor);
    if e.vcall(process, 0x4bc, &[]).u32() == 0 {
        return;
    }
    let player = e.mem.u32(PLAYER);
    let is_player = actor == player;
    let saved_state = typed_call!(
        game_update::FAMILY,
        0x004e_af60,
        game_update::readers::third_person(e, player)
    );
    if is_player {
        typed_call!(
            crate::scripts::FAMILY,
            0x005c_4210,
            crate::scripts::lifecycle::tesscriptfunctions_initialize_field_64c(
                e,
                crate::word_as(player),
                1u8
            ); words player, 1u8);
    }
    let animation = e.vcall(actor, 0x1e4, &[]).u32();
    if animation != 0 {
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        if typed_call!(
            extra_data::FAMILY,
            0x0042_ce10,
            extra_data::classes::flag_2_of_244(e, save_load)
        ) || typed_call!(
            FAMILY,
            0x0094_df60,
            movement::is_sleeping_or_resting(e, Ptr::new(player))
        ) {
            typed_call!(
                crate::animation::FAMILY,
                0x0049_74a0,
                crate::animation::idle_save::skip_next_blend(e, crate::word_as(animation))
            );
            typed_call!(
                crate::animation::FAMILY,
                0x0049_6080,
                crate::animation::anim_object::clear_group(
                    e,
                    crate::word_as(animation),
                    crate::word_as(0x14u32),
                    0.0f32
                )
            );
        } else {
            typed_call!(
                crate::animation::FAMILY,
                0x0049_94f0,
                crate::animation::clear::blend_out(
                    e,
                    crate::word_as(animation),
                    crate::word_as(0x14u32),
                    0u8
                )
            );
        }
        let process = process_of(e, actor);
        let held = e.vcall(process, 0x148, &[]).u32();
        let group = typed_call!(
            FAMILY,
            0x0089_7910,
            actor_p3::actor_get_anim_group(
                e,
                Ptr::new(actor),
                0u32,
                held,
                1u8,
                Ptr::new(animation)
            )
        );
        if is_player {
            let player_animation = typed_call!(
                game_update::FAMILY,
                0x0095_0a60,
                game_update::player_steps::animation(e, player, 1)
            );
            typed_call!(
                crate::animation::FAMILY,
                0x0049_6080,
                crate::animation::anim_object::clear_group(
                    e,
                    crate::word_as(player_animation),
                    crate::word_as(0x14u32),
                    0.0f32
                )
            );
        } else if typed_call!(
            animation::FAMILY,
            0x005f_2440,
            animation::anim_group::type_of(e, group)
        ) == 0
        {
            typed_call!(
                crate::animation::FAMILY,
                0x0049_4740,
                crate::animation::anim_object::play_group(
                    e,
                    crate::word_as(animation),
                    crate::word_as(u32::from(group)),
                    crate::word_as(1u32),
                    crate::word_as(0xffff_ffffu32),
                    crate::word_as(0xffff_ffffu32)
                )
            );
        }
        let process = process_of(e, actor);
        e.vcall(process, 0x71c, &args![0u32]);
    }
    let process = process_of(e, actor);
    e.vcall(process, 0x84, &args![actor]);
    typed_call!(
        FAMILY,
        0x0093_1fb0,
        mobile_object::set_chase_bip(e, Ptr::new(actor), 0u8)
    );
    if is_player && saved_state == 0 {
        typed_call!(
            crate::scripts::FAMILY,
            0x005c_4210,
            crate::scripts::lifecycle::tesscriptfunctions_initialize_field_64c(
                e,
                crate::word_as(player),
                0u8
            ); words player, 0u8);
    }
}

// Typed from 0088d7d0
/// `Actor::UnEquipObject`: takes `item` off. Refuses (with a message for the player) an extra list
/// that cannot be taken off while the actor's slot 0x22c is false; armor (after slot 0x3c4) and
/// type 0x1a drop their magic effects, tell the player's menu and go through the removal
/// (`0088e110`); a weapon goes through it too, then releases the idle and attack sounds, resets
/// the process (slots 0x458, 0x14c, 0x168, 0x3e4) and runs the actor's steps. Answers the
/// removal's answer, 0 when refused or for other types. The fifth stack word is not read.
#[allow(clippy::too_many_arguments)]
pub fn un_equip_object(
    e: &mut Engine,
    this: Ptr,
    item: Ptr,
    count: i32,
    extra: Ptr,
    flag_a: u8,
    _unused: u8,
    flag_c: u8,
) -> u8 {
    let (actor, form, list) = (this.addr(), item.addr(), extra.addr());
    let player = e.mem.u32(PLAYER);
    let is_player = actor == player;
    typed_call!(
        FAMILY,
        0x0088_4f80,
        actor_p2_speed::clear_cached_speeds(e, Ptr::new(actor))
    );
    if list != 0
        && e.call(EXTRA_LIST_CAN_NOT_WEAR, &args![list]).bool()
        && !e.vcall(actor, 0x22c, &args![0u32]).bool()
    {
        if is_player {
            show_message(e, CREATE_MESSAGE_ALT, CANNOT_REMOVE_MESSAGE, 0);
        }
        return 0;
    }
    let worn = list != 0
        && typed_call!(
            extra_data::FAMILY,
            0x0041_8ab0,
            extra_data::access::worn(e, list, true)
        );
    if form == 0 {
        return 0;
    }
    let kind = form_type(e, form);
    match kind {
        ARMOR | TYPE_1A => {
            if kind == ARMOR {
                e.vcall(actor, 0x3c4, &[]);
            }
            typed_call!(
                magic::FAMILY,
                0x0082_48e0,
                magic_target::dispel_source(
                    e,
                    Ptr::new(actor.wrapping_add(MAGIC_TARGET)),
                    form,
                    true
                )
            );
            if is_player {
                if typed_call!(
                    crate::interface::FAMILY,
                    0x0070_2360,
                    crate::interface::interface_cpp::interface_is_in_menu_mode(e)
                ) && !typed_call!(
                    FAMILY,
                    0x0094_df60,
                    movement::is_sleeping_or_resting(e, Ptr::new(player))
                ) {
                    typed_call!(
                        magic::FAMILY,
                        0x0082_3c40,
                        magic_target::update_target(
                            e,
                            Ptr::new(player.wrapping_add(MAGIC_TARGET)),
                            0.0
                        )
                    );
                }
                engine_core::typed_call!(crate::ai::FAMILY, 0x0095_eb10, crate::ai::player_character_p3::player_character_remove_queued_enchantment(e, crate::word_as(player), crate::word_as(form)); words player, form ; unused list);
                if flag_c != 0 {
                    typed_call!(
                        FAMILY,
                        0x008a_ded0,
                        actor_melee::play_pickup_sound(e, Ptr::new(actor), word_as(form), 0u8, 0u8)
                    );
                }
            }
            typed_call!(
                FAMILY,
                0x0088_e110,
                remove_item(e, this, item, count, extra, u8::from(worn), flag_a)
            )
        }
        WEAPON => {
            let result = typed_call!(
                FAMILY,
                0x0088_e110,
                remove_item(e, this, item, count, extra, u8::from(worn), flag_a)
            );
            e.with_stack(0x20, |e, handle| {
                let handle = handle.addr();
                typed_call!(
                    extra_data::FAMILY,
                    0x0041_a250,
                    extra_data::access::sound_handle_init(e, handle)
                );
                let own = extra_list(e, actor);
                typed_call!(
                    extra_data::FAMILY,
                    0x0041_89c0,
                    extra_data::access::weapon_idle_sound(e, own, handle)
                );
                release_sound_handle(e, handle);
                let own = extra_list(e, actor);
                typed_call!(
                    extra_data::FAMILY,
                    0x0041_a3e0,
                    extra_data::access::set_weapon_idle_sound(e, own, handle)
                );
                let own = extra_list(e, actor);
                typed_call!(
                    extra_data::FAMILY,
                    0x0041_8a00,
                    extra_data::access::weapon_attack_sound(e, own, handle)
                );
                release_sound_handle(e, handle);
                let own = extra_list(e, actor);
                typed_call!(
                    extra_data::FAMILY,
                    0x0041_a540,
                    extra_data::access::set_weapon_attack_sound(e, own, handle)
                );
                let process = process_of(e, actor);
                if process != 0 {
                    e.vcall(process, 0x458, &args![actor, 0u32]);
                    if e.vcall(process, 0x14c, &[]).u32() != 0 {
                        e.vcall(process, 0x168, &args![0u32]);
                    }
                    if e.vcall(process, 0x3e4, &[]).u32() == 7 {
                        typed_call!(FAMILY, 0x0089_4cc0, actor_steps::set_block(e, this, 0));
                    }
                }
                typed_call!(
                    FAMILY,
                    0x008b_be00,
                    actor_p6::reset_float_188(e, Ptr::new(actor))
                );
                typed_call!(
                    FAMILY,
                    0x008c_1940,
                    super::actor_p7::update_equip_speed(e, crate::word_as(actor))
                );
                typed_call!(
                    FAMILY,
                    0x008c_17c0,
                    super::actor_p7::update_reload_speed(e, crate::word_as(actor))
                );
                if is_player && flag_c != 0 {
                    typed_call!(
                        FAMILY,
                        0x008a_ded0,
                        actor_melee::play_pickup_sound(e, Ptr::new(actor), word_as(form), 0u8, 0u8)
                    );
                }
                typed_call!(
                    dispatch::FAMILY,
                    0x0048_3710,
                    dispatch::refs::nothing_1(e, handle)
                );
            });
            result
        }
        _ => 0,
    }
}

/// Releases a sound handle: fades it out (500) when it is playing, else releases it at once.
fn release_sound_handle(e: &mut Engine, handle: u32) {
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8930,
        crate::bs_audio::handle::is_playing(e, crate::word_as(handle))
    ))
    .bool()
    {
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8da0,
            crate::bs_audio::handle::fade_out_and_release(
                e,
                crate::word_as(handle),
                crate::word_as(500u32)
            )
        );
    } else {
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8d10,
            crate::bs_audio::handle::release(e, crate::word_as(handle))
        );
    }
}

/// The first word of the worn entry, then the word it points to (`00559450`, then the identity
/// `006815c0`).
fn worn_entry_word(e: &mut Engine, worn: u32) -> u32 {
    let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, worn));
    let pointer = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, first));
    e.mem.u32(pointer)
}

// Typed from 0088db20
/// `Actor::AddWornItem`: takes off whatever holds the biped slots `item` fills (each through
/// `UnEquipObject`), then replaces the held items (a weapon or type 0x33: the held item taken off
/// and the weapon equipped through slot 0x3ec; ammo: the held ammo taken off), applies the equip
/// to the inventory changes (`004bffe0`) and finishes with the NPC's worn object, the enchantment's
/// preload and the refraction. Answers 0 when a worn item that cannot be taken off blocks it
/// (unless the combat object's test holds), else 1.
pub fn add_worn_item(e: &mut Engine, this: Ptr, item: Ptr, count: i32, extra: Ptr, flag: u8) -> u8 {
    let (actor, form, list) = (this.addr(), item.addr(), extra.addr());
    let player = e.mem.u32(PLAYER);
    let is_player = actor == player;
    let biped_data = if is_player {
        typed_call!(FAMILY, 0x0095_0b00, super::methods::player_character_get_biped(e, crate::word_as(player), 0u8); words player, 0u32)
    } else {
        e.vcall(actor, 0x1e8, &[]).u32()
    };
    let biped = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_0db0,
        crate::forms::biped::model_of(e, crate::word_as(form))
    )
    .addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_f220,
        crate::forms::component_queries::inventory_changes_get_inventory_changes(
            e,
            crate::word_as(actor)
        )
    );
    let mut blocked = false;
    if biped != 0 && biped_data != 0 {
        for slot in 0..BIPED_SLOTS {
            if !engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_0af0,
                crate::forms::biped::fills_slot(
                    e,
                    crate::word_as(biped),
                    crate::word_as(slot),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            ) {
                continue;
            }
            for inner in 0..BIPED_SLOTS {
                let equipped = typed_call!(
                    FAMILY,
                    0x0088_e0f0,
                    biped_slot_entry(e, Ptr::new(biped_data), inner)
                );
                let cast = typed_call!(
                    crt::FAMILY,
                    0x00ec_43fb,
                    crt::rtti::rt_dyn_cast(e, equipped, 0, CAST_SOURCE_TYPE, CAST_TARGET_TYPE, 0)
                );
                if cast == 0
                    || !engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_0af0,
                        crate::forms::biped::fills_slot(
                            e,
                            crate::word_as(cast),
                            crate::word_as(slot),
                            crate::word_as(0u32),
                            crate::word_as(0u32)
                        )
                    )
                    || form_type(e, equipped) == 0xc
                {
                    continue;
                }
                let own = extra_list(e, actor);
                let changes = typed_call!(
                    extra_data::FAMILY,
                    0x0041_8520,
                    extra_data::access::container_changes(e, own)
                );
                let worn = e
                    .call(INVENTORY_WORN_ITEM, &args![changes, slot, 0u32])
                    .u32();
                let mut worn_extra = 0u32;
                if worn != 0
                    && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, worn)) != 0
                    && worn_entry_word(e, worn) != 0
                {
                    let worn_list = worn_entry_word(e, worn);
                    if e.call(EXTRA_LIST_CAN_NOT_WEAR, &args![worn_list]).bool() {
                        blocked = true;
                    }
                    worn_extra = worn_entry_word(e, worn);
                }
                if !blocked {
                    let notice = worn_take_off_word(e);
                    typed_call!(
                        FAMILY,
                        0x0088_d7d0,
                        un_equip_object(
                            e,
                            this,
                            Ptr::new(equipped),
                            1,
                            Ptr::new(worn_extra),
                            0,
                            0,
                            notice
                        )
                    );
                    for removed_slot in 0..BIPED_SLOTS {
                        if engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0048_0af0,
                            crate::forms::biped::fills_slot(
                                e,
                                crate::word_as(cast),
                                crate::word_as(removed_slot),
                                crate::word_as(0u32),
                                crate::word_as(0u32)
                            )
                        ) {
                            typed_call!(crate::cell_refs::FAMILY, 0x004a_aff0, crate::cell_refs::operations::bipedanim_invoke_objects_offset(e, crate::word_as(biped_data), crate::word_as(removed_slot), 1u8, engine_core::Ptr::new(0)); words biped_data, removed_slot, 1u32, 0u32);
                        }
                    }
                }
                if worn != 0 {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_59e0,
                        crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                            e,
                            crate::word_as(worn),
                            1u32
                        )
                    );
                }
            }
        }
    }
    if blocked && !combat_test(e) {
        return 0;
    }
    let process = process_of(e, actor);
    if process != 0 {
        match form_type(e, form) {
            WEAPON | TYPE_33 => {
                let held = e.vcall(process, 0x148, &[]).u32();
                if held == 0 {
                    if is_player {
                        e.vcall(process, 0x458, &args![actor, 0u32]);
                    }
                } else {
                    let mut held_blocks = false;
                    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, held)) != form
                        && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, held)) != 0
                        && worn_entry_word(e, held) != 0
                    {
                        let held_list = worn_entry_word(e, held);
                        if e.call(EXTRA_LIST_CAN_NOT_WEAR, &args![held_list]).bool() {
                            held_blocks = true;
                        }
                    }
                    let held_extra = worn_entry_word(e, held);
                    let held_item =
                        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, held));
                    typed_call!(
                        FAMILY,
                        0x0088_d7d0,
                        un_equip_object(
                            e,
                            this,
                            Ptr::new(held_item),
                            1,
                            Ptr::new(held_extra),
                            0,
                            0,
                            0
                        )
                    );
                    if held_blocks && !combat_test(e) {
                        return 0;
                    }
                    if e.vcall(actor, 0x390, &[]).u32() == 0 {
                        typed_call!(
                            FAMILY,
                            0x008b_0b00,
                            actor_reactions::reload_targets(e, Ptr::new(actor), 0u8)
                        );
                    }
                }
                let mut mod_active = 0u32;
                if list != 0 {
                    for mask in [1u8, 2, 4] {
                        if engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x004b_d880,
                            crate::forms::inventory_stacks::find_mod_object(
                                e,
                                crate::word_as(form),
                                u32::from(mask)
                            )
                        ) == 2
                            && typed_call!(
                                extra_data::FAMILY,
                                0x0041_8c00,
                                extra_data::access::weapon_mod_slot_active(e, list, mask)
                            )
                        {
                            mod_active = 1;
                            break;
                        }
                    }
                }
                e.vcall(actor, 0x3ec, &args![form, 0u32, mod_active, 1u32]);
            }
            AMMO => {
                let held = e.vcall(process, 0x14c, &[]).u32();
                if held != 0
                    && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, held)) != form
                {
                    let held_extra = worn_entry_word(e, held);
                    let held_item =
                        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, held));
                    typed_call!(
                        FAMILY,
                        0x0088_d7d0,
                        un_equip_object(
                            e,
                            this,
                            Ptr::new(held_item),
                            1,
                            Ptr::new(held_extra),
                            0,
                            0,
                            1
                        )
                    );
                }
            }
            _ => {}
        }
    }
    let changes = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_f220,
        crate::forms::component_queries::inventory_changes_get_inventory_changes(
            e,
            crate::word_as(actor)
        )
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x004b_ffe0, crate::forms::actor_inventory::equip_item(e, crate::word_as(changes), crate::word_as(form), crate::word_as(count), crate::word_as(actor), crate::word_as(list), crate::word_as(0u32), crate::word_as(flag)); registers changes, form, count, actor, list, 0u32, flag);
    if e.vcall(actor, 0x218, &[]).bool() && !is_player && form_type(e, form) != WEAPON {
        let data = e.vcall(actor, 0x1e8, &[]).u32();
        if data != 0 {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
            engine_core::typed_call!(crate::forms::FAMILY, 0x0060_61b0, crate::forms::actor_inventory::tesnpc_init_worn_object(e, crate::word_as(base), crate::word_as(actor), crate::word_as(data), crate::word_as(form)); registers base, actor, data, form);
        }
    }
    form_type(e, form);
    let enchanting = typed_call!(
        crate::forms::FAMILY,
        0x004b_e330,
        crate::forms::methods::tes_enchantable_form_get_form_enchanting(e, crate::word_as(form))
    );
    if enchanting != 0 {
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040a420, crate::magic::effect_updates::magic_item_preload(e, crate::word_as(enchanting.wrapping_add(0x18)), crate::word_as(0u32)); registers enchanting.wrapping_add(0x18), 0u32);
    }
    if typed_call!(
        crate::scripts::FAMILY,
        0x005b_9b00,
        crate::scripts::methods::tesscriptfunctions_test_limit(e)
    ) && typed_call!(
        FAMILY,
        0x008c_51c0,
        actor_magic::is_refractive(e, Ptr::new(actor))
    ) {
        let own = extra_list(e, actor);
        let property = typed_call!(
            extra_data::FAMILY,
            0x0042_2820,
            extra_data::followers::refraction_property_extra(e, own)
        );
        let value = x87_quiet_bits(e.mem.u32(property.wrapping_add(0xc)));
        e.vcall(actor, 0x384, &args![1u32, value]);
    }
    1
}

/// The last word of `UnEquipObject` for a worn item [`add_worn_item`] takes off (its `push 1` at
/// `0x88DCDB`). JIP LN NVSE's G14 (a fix, the row `NV_JIP_GAME_PATCHES`) writes 0 there (no
/// un-equip notice): the seam at `0x88DCDC` answers the word. With the word's fixes bit clear: one
/// load, then 1.
#[inline]
fn worn_take_off_word(e: &mut Engine) -> u8 {
    if e.jip_patches() & jip_patches::FIXES != 0 {
        if let Some(word) = e.site(0x0088_dcdc, &[]) {
            return low_byte(word);
        }
    }
    1
}

// Typed from 0088e0f0
/// The entry of slot `slot` of the biped data: the word at `this + 0x2c + 16 * slot`.
pub fn biped_slot_entry(e: &mut Engine, this: Ptr, slot: u32) -> u32 {
    e.mem.u32(
        this.addr()
            .wrapping_add(0x2c)
            .wrapping_add(slot.wrapping_shl(4)),
    )
}

// Typed from 0088e110
/// Removes `item` from the actor's container changes (`004c0cf0`) after setting the removal action
/// flag on the actor and the item (unless the combat object's test holds), and unloads the item's
/// enchantment. Answers 1 for no item, else what `004c0cf0` answers (0 without container changes).
pub fn remove_item(
    e: &mut Engine,
    this: Ptr,
    item: Ptr,
    count: i32,
    extra: Ptr,
    worn: u8,
    flag: u8,
) -> u8 {
    let (actor, form, list) = (this.addr(), item.addr(), extra.addr());
    if form == 0 {
        return 1;
    }
    let mut result = 0u8;
    let own = extra_list(e, actor);
    let changes = typed_call!(
        extra_data::FAMILY,
        0x0041_8520,
        extra_data::access::container_changes(e, own)
    );
    if changes != 0 {
        if !combat_test(e) {
            set_action_flag(e, form, actor, list, REMOVED);
            let own = extra_list(e, actor);
            set_action_flag(e, form, form, own, REMOVED);
        }
        result = e.with_stack(4, |e, local| {
            e.mem.set_u8(local.addr(), 1);
            engine_core::typed_call!(crate::forms::FAMILY, 0x004c_0cf0, crate::forms::actor_inventory::unequip_item(e, crate::word_as(changes), crate::word_as(local), crate::word_as(form), crate::word_as(count), crate::word_as(actor), crate::word_as(list), crate::word_as(worn), crate::word_as(flag), crate::word_as(0u32), crate::word_as(0u32)); registers changes, local, form, count, actor, list, worn, flag, 0u32, 0u32)
            .u8()
        });
    }
    let enchanting = typed_call!(
        crate::forms::FAMILY,
        0x004b_e330,
        crate::forms::methods::tes_enchantable_form_get_form_enchanting(e, crate::word_as(form))
    );
    if enchanting != 0 {
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040b800, crate::magic::effect_updates::magic_item_unload(e, crate::word_as(enchanting.wrapping_add(0x18)), crate::word_as(1u32)); registers enchanting.wrapping_add(0x18), 1u32);
    }
    result
}
