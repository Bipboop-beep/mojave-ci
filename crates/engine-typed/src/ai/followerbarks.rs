use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `FollowerBarks::FollowerBarkEntry` (Xbox PDB), 0x10 bytes.
    pub struct FollowerBarkEntry: 0x10 {
        /// `m_pSpeaker` (Xbox PDB): `Actor*`.
        0x00 m_pSpeaker: Ptr,
        /// `m_eBarkType` (Xbox PDB): `FollowerBarks::FollowerBarkType`.
        0x04 m_eBarkType: u32,
        /// `m_tNoRepeatExpiration` (Xbox PDB).
        0x08 m_tNoRepeatExpiration: u32,
        /// `m_tNoOtherBarksExpiration` (Xbox PDB).
        0x0C m_tNoOtherBarksExpiration: u32,
    }
}

/// The global list of entries (the head node is inline in the global).
const ENTRY_LIST: u32 = 0x011e_0098;
/// The global pointer (`0x011dea3c`) to the player-side object that the
/// conversation code is run against.
const PLAYER: u32 = 0x011d_ea3c;
/// `float`: the value written to the speaker's `+0x78` field (`-1.0`).
const MINUS_ONE: u32 = 0x0101_2054;
/// The tick count (a wrapper of an imported function).
const TICK_COUNT: u32 = 0x0045_7fe0;
/// `(this = node)`: removes the node from the list.
const NODE_REMOVE: u32 = 0x0063_f7b0;
/// `(this = list, pointer to the item)`: adds an item to the list.
const LIST_ADD: u32 = 0x005a_e3d0;
/// `operator new` (`size`).
const ALLOCATE: u32 = 0x0040_1000;
/// `memset` (`block, value, size`).
const MEMSET: u32 = 0x00ec_61c0;
/// `__RTDynamicCast` (cdecl: object, vfptr delta, source type, target type,
/// is-reference).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The type descriptors of the cast of the player-side object.
const PLAYER_SOURCE_TYPE: u32 = 0x0118_a23c;
const PLAYER_TARGET_TYPE: u32 = 0x0118_3108;

/// `TESTopic::GetMatchingInfo` (Xbox PDB name): `(this = topic, speaker, other)`.
const GET_MATCHING_INFO: u32 = 0x0061_a720;
/// `(this = speaker) -> int`: the process type (-1 without a process; the
/// engine map calls it `MobileObject::GetCurrentProcessType`).
const GET_PROCESS_TYPE: u32 = 0x0093_1850;
/// `TESObjectREFR::SetSayToTopic` (Xbox PDB name): `(this, topic)`.
const SET_SAY_TO_TOPIC: u32 = 0x0057_ad20;
/// `TESObjectREFR::SetSayToTopicInfo` (Xbox PDB name): `(this, info)`.
const SET_SAY_TO_TOPIC_INFO: u32 = 0x0057_ace0;
/// `TESTopic::CreateDialogueItem` (Xbox PDB name): `(this = topic, speaker, 0, 0, 0, flag)`.
const CREATE_DIALOGUE_ITEM: u32 = 0x0061_b320;
/// `BSSoundHandle::SetCompletionCallback` (Xbox PDB name): `(this = handle, callback, data)`.
const SET_COMPLETION_CALLBACK: u32 = 0x00ad_8e60;
/// The completion callback handed to it.
const COMPLETION_CALLBACK: u32 = 0x0057_90f0;
/// The sound handle's destructor.
const SOUND_HANDLE_DESTRUCT: u32 = 0x0048_3710;
/// `PlayerCharacter::IsSleepingorResting` (Xbox PDB name): `(this = player) -> bool`.
const IS_SLEEPING_OR_RESTING: u32 = 0x0094_df60;
/// `Actor::GetEssential` (Xbox PDB name): `(this = actor) -> bool`.
const GET_ESSENTIAL: u32 = 0x0087_f3d0;
/// `(this = actor) -> word at +0x108`.
const ACTOR_STATE: u32 = 0x004f_8960;
/// `DialogueItem::FirstResponse`, `GetCurrentResponse` and `RunResult` (Xbox PDB names).
const FIRST_RESPONSE: u32 = 0x0083_c7b0;
const GET_CURRENT_RESPONSE: u32 = 0x0083_c820;
const RUN_RESULT: u32 = 0x0083_c850;
/// `(this = actor) -> this + 0x44`.
const ACTION_FLAG_ADDRESS: u32 = 0x005d_43c0;
/// `Script::SetActionFlag` (Xbox PDB name), cdecl: `(topic, address, mask)`.
const SET_ACTION_FLAG: u32 = 0x005a_c750;
/// `(this = dialogue item, 1)`.
const FINISH_DIALOGUE_ITEM: u32 = 0x005c_90d0;

/// The first word of a list node's item pointer: the entry the node holds.
fn node_entry(e: &mut Engine, node: u32) -> u32 {
    let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(item)
}

// Typed from 008d5cb0
/// `FollowerBarks::TriggerFollowerBark` (Xbox PDB): asks for `speaker` to say
/// a bark of type `kind`. Walks the list: a bark of the speaker whose
/// `fn_008d5750` number is at least the new one's and whose other-barks time
/// has not passed blocks saying it; the same type with its no-repeat time not
/// passed blocks it and also stops the entry from being replaced. When the
/// repeat is not blocked, the speaker's entries of this type are removed
/// (without freeing them, as the exe does), a new zeroed 0x10-byte entry is
/// added and set for the bark (`fn_008d6000`), and said at once
/// (`fn_008d6050`) unless blocked.
pub fn follower_barks_trigger_follower_bark(e: &mut Engine, speaker: u32, kind: u32) {
    let now = typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    )
    .into_ret()
    .u32();
    let mut may_say = true;
    let mut may_replace = true;
    let mut node = ENTRY_LIST;
    while node != 0 {
        let entry = Ptr::<FollowerBarkEntry>::new(node_entry(e, node));
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        if !entry.is_null() && speaker == e.get(entry, FollowerBarkEntry::m_pSpeaker).addr() {
            let existing = e.get(entry, FollowerBarkEntry::m_eBarkType);
            let existing_number = e.inline_helper().call(0x008d_5750, &args![existing]).i32();
            let new_number = e.inline_helper().call(0x008d_5750, &args![kind]).i32();
            if existing_number >= new_number
                && now < e.get(entry, FollowerBarkEntry::m_tNoOtherBarksExpiration)
            {
                may_say = false;
            }
            if existing == kind && now < e.get(entry, FollowerBarkEntry::m_tNoRepeatExpiration) {
                may_say = false;
                may_replace = false;
            }
        }
    }
    if may_replace {
        let mut node = ENTRY_LIST;
        while node != 0 {
            let entry = Ptr::<FollowerBarkEntry>::new(node_entry(e, node));
            let matches = !entry.is_null()
                && speaker == e.get(entry, FollowerBarkEntry::m_pSpeaker).addr()
                && e.get(entry, FollowerBarkEntry::m_eBarkType) == kind;
            if matches {
                typed_call!(
                    crate::sky::FAMILY,
                    0x0063_f7b0,
                    crate::sky::runs::pop_first_node(e, crate::word_as(node))
                );
            } else {
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
        }
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0x10u32))
        )
        .into_ret()
        .u32();
        let new_entry = if block == 0 {
            0
        } else {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_61c0,
                crate::crt::mem::memset(
                    e,
                    crate::word_as(block),
                    crate::word_as(0u32),
                    crate::word_as(0x10u32)
                )
            );
            block
        };
        e.with_stack(4, |e, item| {
            e.mem.set_u32(item.addr(), new_entry);
            typed_call!(
                crate::forms::FAMILY,
                0x005a_e3d0,
                crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    crate::word_as(ENTRY_LIST),
                    crate::word_as(item)
                )
            );
        });
        typed_call!(
            crate::ai::FAMILY,
            0x008d_6000,
            crate::ai::methods::followerbarks_update_tick_count(
                e,
                crate::word_as(Ptr::<()>::new(new_entry)),
                crate::word_as(speaker),
                crate::word_as(kind)
            )
        );
        if may_say {
            typed_call!(
                crate::ai::FAMILY,
                0x008d_6050,
                crate::ai::followerbarks::fn_008d6050(e, crate::word_as(Ptr::<()>::new(new_entry)))
            );
        }
    }
}

// Typed from 008d6050
/// Says the entry's bark (unnamed in the Xbox PDB). Nothing unless the type has
/// a topic (`GetBarkTopicByType`), the topic has a matching response for the
/// speaker and the player-side object (`GetMatchingInfo`) and the speaker has
/// a process. Then, by case:
///
/// - the speaker's slot `0x22C` (with 1) false: the speaker's `+0x78` is set to
///   `-1.0` and its process is told (slots `0x370`, `0xAC`). With no process
///   type (`00931850` zero) the process is also driven through slots
///   `0x674`, `0x648`, `0x628` and `0x224`; otherwise the speaker is told the
///   topic and a dialogue item is created, the speaker's slot `0x408` makes
///   the sound, a completion callback is attached to it, and that is all. After
///   the process-type-zero path, the speaker either (when the player is
///   sleeping or resting, the process word is set, or the speaker is essential
///   with state 6) runs the dialogue item's first response and both results
///   and sets the topic's action flag, or has its process (slot `0x2A4`) say
///   the topic;
/// - slot `0x22C` true or no process: only the topic's action flag is set and
///   the process told (slot `0x88` with 0).
pub fn fn_008d6050(e: &mut Engine, entry: Ptr<FollowerBarkEntry>) {
    let kind = e.get(entry, FollowerBarkEntry::m_eBarkType);
    let topic = e.inline_helper().call(0x008d_5910, &args![kind]).u32();
    if topic == 0 {
        return;
    }
    let speaker = e.get(entry, FollowerBarkEntry::m_pSpeaker).addr();
    let player: u32 = e.global(PLAYER);
    let info = e
        .call(GET_MATCHING_INFO, &args![topic, speaker, player])
        .u32();
    if info == 0 || speaker == 0 {
        return;
    }
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker)) == 0 {
        return;
    }
    // The three flags are passed on to the sound (the first two) and the process
    // (the last); the fourth is passed to the process's slot 0x2A4.
    let flag_a = 1u32;
    let flag_b = 1u32;
    let flag_d = 0u32;
    // The cast result is only used by the branch that is left out.
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(player),
            crate::word_as(0u32),
            crate::word_as(PLAYER_SOURCE_TYPE),
            crate::word_as(PLAYER_TARGET_TYPE),
            crate::word_as(0u32)
        )
    );
    let has_process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker)) != 0;
    let in_conversation = has_process && e.vcall(speaker, 0x22c, &args![1u32]).bool();
    if !has_process || in_conversation {
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker)) != 0 {
            let address = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(speaker)
                )
            )
            .into_ret()
            .u32();
            e.call(SET_ACTION_FLAG, &args![topic, address, 0x40000u32]);
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
            e.vcall(process, 0x88, &args![0u32]);
        }
        return;
    }
    let minus_one: f32 = e.global(MINUS_ONE);
    e.mem.set_f32(speaker + 0x78, minus_one);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
    e.vcall(process, 0x370, &args![0u32]);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
    e.vcall(process, 0xac, &args![]);
    if typed_call!(
        crate::ai::FAMILY,
        0x0093_1850,
        crate::ai::mobile_object::current_process_type(e, crate::word_as(speaker))
    )
    .into_ret()
    .u32()
        == 0
    {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
        let value = e.vcall(process, 0x674, &args![2u32]).u32();
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
        e.vcall(process, 0x648, &args![0u32]);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
        e.vcall(process, 0x628, &args![value]);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
        e.vcall(process, 0x224, &args![]);
    } else {
        // (The exe also tests a flag byte that is always 1 here.)
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_ad20,
            crate::cell_refs::components::tesobjectrefr_set_say_to_topic(
                e,
                crate::word_as(speaker),
                crate::word_as(topic)
            )
        );
        let item = typed_call!(
            crate::forms::FAMILY,
            0x0061_b320,
            crate::forms::record_values::tes_topic_create_dialogue_item(
                e,
                crate::word_as(topic),
                crate::word_as(speaker),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        if item != 0 {
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_ace0,
                crate::cell_refs::components::tesobjectrefr_set_say_to_topic_info(
                    e,
                    crate::word_as(speaker),
                    crate::word_as(form_id)
                )
            );
        }
        e.with_stack(12, |e, handle| {
            e.vcall(
                speaker,
                0x408,
                &args![handle, topic, speaker, flag_a, flag_b, 0u32, 0u32],
            );
            let data = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, speaker));
            typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8e60,
                crate::bs_audio::handle::set_completion_callback(
                    e,
                    crate::word_as(handle),
                    crate::word_as(COMPLETION_CALLBACK),
                    crate::word_as(data)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
            );
        });
        return;
    }
    let said_through_dialogue = typed_call!(
        crate::ai::FAMILY,
        0x0094_df60,
        crate::ai::movement::is_sleeping_or_resting(e, crate::word_as(player))
    )
    .into_ret()
    .bool()
        || {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
            typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) != 0
        }
        || (typed_call!(
            crate::ai::FAMILY,
            0x0087_f3d0,
            crate::ai::actor_core_values::get_essential(e, crate::word_as(speaker))
        )
        .into_ret()
        .bool()
            && typed_call!(
                crate::dispatch::FAMILY,
                0x004f_8960,
                crate::dispatch::refs::word_108(e, crate::word_as(speaker))
            )
            .into_ret()
            .u32()
                == 6);
    if said_through_dialogue {
        let item = typed_call!(
            crate::forms::FAMILY,
            0x0061_b320,
            crate::forms::record_values::tes_topic_create_dialogue_item(
                e,
                crate::word_as(topic),
                crate::word_as(speaker),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u32();
        if item != 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0083_c7b0,
                crate::interface::dialogue_item::dialogue_item_first_response(
                    e,
                    crate::word_as(item)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0083_c820,
                crate::interface::dialogue_item::dialogue_item_get_current_response(
                    e,
                    crate::word_as(item)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0083_c850,
                crate::interface::dialogue_item::dialogue_item_run_result(
                    e,
                    crate::word_as(item),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0083_c850,
                crate::interface::dialogue_item::dialogue_item_run_result(
                    e,
                    crate::word_as(item),
                    crate::word_as(1u32)
                )
            );
            let address = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(speaker)
                )
            )
            .into_ret()
            .u32();
            e.call(SET_ACTION_FLAG, &args![topic, address, 0x40000u32]);
            typed_call!(
                crate::scripts::FAMILY,
                0x005c_90d0,
                crate::scripts::dialogue::dialogue_item_scalar_deleting_destructor(
                    e,
                    crate::word_as(item),
                    crate::word_as(1u32)
                )
            );
        }
    } else {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
        e.vcall(
            process,
            0x2a4,
            &args![speaker, topic, flag_d, 0u32, 1u32, 1u32],
        );
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x008d_5cb0, follower_barks_trigger_follower_bark(u32, u32)),
        entry!(0x008d_6050, fn_008d6050(Ptr<FollowerBarkEntry>)),
    ]
}
