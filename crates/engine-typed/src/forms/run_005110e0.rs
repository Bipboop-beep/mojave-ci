use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `TESIdleManager::SetUsedItem`, `SetUsedItemLevel`, `SetUsedItemActivate`
/// (`00600900`, `00600920`, `00600940`, engine map; `cdecl`, one word).
const SET_USED_ITEM: u32 = 0x0060_0900;
const SET_USED_ITEM_LEVEL: u32 = 0x0060_0920;
const SET_USED_ITEM_ACTIVATE: u32 = 0x0060_0940;
/// `Actor::GetEyeLevel` (`008be940`, engine map; `thiscall`, ST0).
const ACTOR_GET_EYE_LEVEL: u32 = 0x008b_e940;
/// The player pointer (`011dea3c`) and the word `005113f0` stores the
/// form's +0x80 in when the player activates (`011e0788`).
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_ACTIVATED_WORD: u32 = 0x011e_0788;
/// `004fcbd0` (`thiscall` on the player, one word).
const PLAYER_004FCBD0: u32 = 0x004f_cbd0;
/// `PlayerCharacter::GetAnimation` (`00950a60`, `thiscall`, one word) and
/// `Animation::ClearGroup` (`00496080`, `thiscall`, a word and a float).
const PLAYER_GET_ANIMATION: u32 = 0x0095_0a60;
const ANIMATION_CLEAR_GROUP: u32 = 0x0049_6080;
/// `TESObjectREFR::IsAnOwner` (`005785e0`, `thiscall`, two words),
/// `TESObjectREFR::GetOwner` (`00567790`, `thiscall`, no stack words) and
/// `008c0ec0` (`thiscall` on the actor, three words; `actor.cpp`).
const IS_AN_OWNER: u32 = 0x0057_85e0;
const GET_OWNER: u32 = 0x0056_7790;
const ACTOR_008C0EC0: u32 = 0x008c_0ec0;
/// `00407820` (`thiscall`, no stack words): the form's sound (the object
/// the sound code works on).
const FORM_SOUND: u32 = 0x0040_7820;
/// `004ef990` (no arguments): the word at `011c61c8`, the name the 3D node
/// is asked for (slot +0x9C).
const SOUND_NODE_NAME: u32 = 0x004e_f990;
/// `0045bb80` (`thiscall`): a node's world position.
const NODE_WORLD_POSITION: u32 = 0x0045_bb80;
/// `004e75d0` (`thiscall`, one word, an out block) and `005e39b0`
/// (`cdecl`, one word): the extra sound flags for the player.
const SOUND_004E75D0: u32 = 0x004e_75d0;
const SOUND_FLAGS_005E39B0: u32 = 0x005e_39b0;
/// `BSAudio::QInstance` (`00453a70`), `BSAudio::GetSoundHandleByFilename`
/// (`00ad7480`, `thiscall`: out handle, name, flags, sound),
/// `BSSoundHandle::SetPosition` (`00ad8b60`, three floats),
/// `SetObjectToFollow` (`00ad8f20`) and `Play` (`00ad8830`); `00483710` is an
/// empty `thiscall` function (it returns at once), called on the handle
/// here and on `this` in the destructor.
const AUDIO_INSTANCE: u32 = 0x0045_3a70;
const GET_SOUND_HANDLE_BY_FILENAME: u32 = 0x00ad_7480;
const SOUND_SET_POSITION: u32 = 0x00ad_8b60;
const SOUND_SET_OBJECT_TO_FOLLOW: u32 = 0x00ad_8f20;
const SOUND_PLAY: u32 = 0x00ad_8830;
const EMPTY_00483710: u32 = 0x0048_3710;
/// `005d43c0` (`thiscall` on the player) and `0041a6a0` (`thiscall`, one
/// word: the sound handle).
const PLAYER_005D43C0: u32 = 0x005d_43c0;
const EXTRA_0041A6A0: u32 = 0x0041_a6a0;
/// `BGSOpenCloseForm::HandleActivate` (`0047a560`, `cdecl`, three words)
/// and `GetOpenState` (`0047b250`, `cdecl`).
const OPEN_CLOSE_HANDLE_ACTIVATE: u32 = 0x0047_a560;
const OPEN_CLOSE_GET_OPEN_STATE: u32 = 0x0047_b250;
/// `004fd3c0` (`thiscall`) and `008325b0` (`cdecl`, two words;
/// `falloutradio.cpp`).
const FORM_004FD3C0: u32 = 0x004f_d3c0;
const RADIO_008325B0: u32 = 0x0083_25b0;

// Typed from 005113f0
/// Unnamed in the engine map (`thiscall`, five words, `RET 0x14`): a form's
/// activation of `reference` by `activator`. When the activator is an actor
/// (vtable +0x100): marks the used item (`TESIdleManager`), its level 1 when
/// the reference's slot +0x218 answers true or the actor's eye height
/// (`z + GetEyeLevel - slot +0x380`, as a float) is below the reference's
/// `z` (ordered), and asks the actor's saved acquire object (slot +0x44 with
/// the actor, 0, 3, 1, 0, 1); the marks are cleared again. A refusal with a
/// script-like object at +0x80 answers false. The player succeeding stores
/// +0x80 at `011e0788`, runs `004fcbd0(1)` and clears group 1 of both
/// animations; an activator that does not own the reference gets
/// `008c0ec0(reference, owner, -1)`. With a sound (`00407820`) it plays it at
/// the reference's 3D node position (slot +0x1D0, the named node through
/// slot +0x9C, else slot +0x1F4), following the 3D, flags `0x40000102` (plus
/// the player's extra flags). The object at +0x80 then gets slot +0x124 with
/// all five words, `BGSOpenCloseForm::HandleActivate(reference, activator,
/// 0)` runs, and with `004fd3c0` the radio hook `008325b0` gets whether the
/// reference is opening or open (states 1 and 2). Answers true.
pub fn fn_005113f0(
    e: &mut Engine,
    this: Ptr,
    reference: u32,
    activator: u32,
    flag: u8,
    word_4: u32,
    word_5: u32,
) -> bool {
    let at = this.addr();
    let actor = if activator != 0 && e.vcall(activator, 0x100, &[]).bool() {
        activator
    } else {
        0
    };
    let mut player_activated = false;
    if actor != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x0060_0900,
            crate::forms::fields::tes_idle_manager_set_used_item(e, crate::word_as(at))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0060_0940,
            crate::forms::fields::tes_idle_manager_set_used_item_activate(e, crate::word_as(1u32))
        );
        let eye = typed_call!(
            crate::ai::FAMILY,
            0x008b_e940,
            crate::ai::actor_p6b::eye_level(e, crate::word_as(actor))
        )
        .into_ret()
        .f64();
        let position = e.vcall(actor, 0x1f4, &[]).u32();
        let sum = x87_add(x87_load32(e.mem.u32(position + 8)), eye);
        let offset = e.vcall(actor, 0x380, &[]).f64();
        let eye_height = x87_store32(x87_sub(sum, offset));
        let position = e.vcall(reference, 0x1f4, &[]).u32();
        let reference_z = x87_quiet_bits(e.mem.u32(position + 8));
        let level = if e.vcall(reference, 0x218, &[]).bool()
            || x87_load32(eye_height) < x87_load32(reference_z)
        {
            1u32
        } else {
            0
        };
        typed_call!(
            crate::forms::FAMILY,
            0x0060_0920,
            crate::forms::fields::tes_idle_manager_set_used_item_level(e, crate::word_as(level))
        );
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let accepted = e
            .vcall(acquire, 0x44, &args![actor, 0u32, 3u32, 1u32, 0u32, 1u32])
            .u8();
        typed_call!(
            crate::forms::FAMILY,
            0x0060_0900,
            crate::forms::fields::tes_idle_manager_set_used_item(e, crate::word_as(0u32))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0060_0940,
            crate::forms::fields::tes_idle_manager_set_used_item_activate(e, crate::word_as(0u32))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0060_0920,
            crate::forms::fields::tes_idle_manager_set_used_item_level(
                e,
                crate::word_as(0xffff_ffffu32)
            )
        );
        if accepted == 0 && e.mem.u32(at + 0x80) != 0 {
            return false;
        }
        if activator == e.mem.u32(PLAYER) && accepted != 0 {
            let script = e.mem.u32(at + 0x80);
            e.mem.set_u32(PLAYER_ACTIVATED_WORD, script);
            let player = e.mem.u32(PLAYER);
            typed_call!(
                crate::forms::FAMILY,
                0x004f_cbd0,
                crate::forms::fields::write_u8_at_79a(
                    e,
                    crate::word_as(player),
                    crate::word_as(1u32)
                )
            );
            player_activated = true;
            for first_person in [1u32, 0] {
                let player = e.mem.u32(PLAYER);
                let animation = typed_call!(
                    crate::game_update::FAMILY,
                    0x0095_0a60,
                    crate::game_update::player_steps::animation(
                        e,
                        crate::word_as(player),
                        crate::word_as(first_person)
                    )
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_6080,
                    crate::animation::anim_object::clear_group(
                        e,
                        crate::word_as(animation),
                        crate::word_as(1u32),
                        crate::word_as(0.0f32)
                    )
                );
            }
        }
        if !typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_85e0,
            crate::cell_refs::scene_effects::tes_object_refr_is_an_owner(
                e,
                crate::word_as(reference),
                crate::word_as(actor),
                crate::word_as(1u32)
            )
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
            typed_call!(
                crate::ai::FAMILY,
                0x008c_0ec0,
                crate::ai::actor_p7::faction_attacks_player(
                    e,
                    crate::word_as(actor),
                    crate::word_as(reference),
                    crate::word_as(owner),
                    crate::word_as(0xffff_ffffu32)
                )
            );
        }
    }
    if typed_call!(
        crate::magic::FAMILY,
        0x0040_7820,
        crate::magic::effect_setting::effect_shader(e, crate::word_as(at))
    )
    .into_ret()
    .u32()
        != 0
    {
        let mut node = 0u32;
        if reference != 0 && e.vcall(reference, 0x1d0, &[]).u32() != 0 {
            let root = e.vcall(reference, 0x1d0, &[]).u32();
            let name = engine_core::typed_call!(
                crate::animation::FAMILY,
                0x004e_f990,
                crate::animation::anim_group_sequence::global_word(e)
            );
            node = e.vcall(root, 0x9c, &args![name]).u32();
        }
        let position = if node != 0 {
            typed_call!(
                crate::draw::FAMILY,
                0x0045_bb80,
                crate::draw::packet::world_translate(e, crate::word_as(node))
            )
            .into_ret()
            .u32()
        } else {
            e.vcall(reference, 0x1f4, &[]).u32()
        };
        let point = [
            e.mem.u32(position),
            e.mem.u32(position + 4),
            e.mem.u32(position + 8),
        ];
        let mut extra_flags = 0u32;
        if player_activated {
            extra_flags = e.with_stack(0x24, |e, block| {
                let sound = typed_call!(
                    crate::magic::FAMILY,
                    0x0040_7820,
                    crate::magic::effect_setting::effect_shader(e, crate::word_as(at))
                )
                .into_ret()
                .u32();
                let info = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_75d0,
                    crate::cell_refs::reference_updates::copy_water_matrix(
                        e,
                        crate::word_as(sound),
                        crate::word_as(block)
                    )
                )
                .into_ret()
                .u32();
                let word = e.mem.u32(info + 4);
                typed_call!(
                    crate::forms::FAMILY,
                    0x005e_39b0,
                    crate::forms::run_005e::map_sound_flags(e, crate::word_as(word))
                )
                .into_ret()
                .u32()
            });
        }
        let sound = typed_call!(
            crate::magic::FAMILY,
            0x0040_7820,
            crate::magic::effect_setting::effect_shader(e, crate::word_as(at))
        )
        .into_ret()
        .u32();
        let flags = extra_flags | 0x4000_0102;
        let named = typed_call!(
            crate::magic::FAMILY,
            0x0040_7820,
            crate::magic::effect_setting::effect_shader(e, crate::word_as(at))
        )
        .into_ret()
        .u32();
        let name = typed_call!(
            crate::dispatch::FAMILY,
            0x0051_1840,
            crate::dispatch::forward::forward_to_member_get_location_name(
                e,
                crate::word_as(Ptr::<()>::new(named))
            )
        )
        .into_ret()
        .u32();
        e.with_stack(0xc, |e, handle| {
            let audio = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            );
            e.call(
                GET_SOUND_HANDLE_BY_FILENAME,
                &args![audio, handle, name, flags, sound],
            );
            if player_activated {
                let player = e.mem.u32(PLAYER);
                let list = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(player)
                    )
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_a6a0,
                    crate::extra_data::setters::set_activate_loop_sound(
                        e,
                        crate::word_as(list),
                        crate::word_as(handle)
                    )
                );
            }
            let [x, y, z] = point.map(x87_quiet_bits);
            e.call(SOUND_SET_POSITION, &args![handle, x, y, z]);
            let root = e.vcall(reference, 0x1d0, &[]).u32();
            typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8f20,
                crate::bs_audio::handle::set_object_to_follow(
                    e,
                    crate::word_as(handle),
                    crate::word_as(root)
                )
            );
            typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8830,
                crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
            );
        });
    }
    let script = e.mem.u32(at + 0x80);
    if script != 0 {
        e.vcall(
            script,
            0x124,
            &args![reference, activator, u32::from(flag), word_4, word_5],
        );
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0047_a560,
        crate::forms::bgsopencloseform::bgs_open_close_form_handle_activate(
            e,
            crate::word_as(reference),
            crate::word_as(activator),
            crate::word_as(0u32)
        )
    );
    if typed_call!(
        crate::forms::FAMILY,
        0x004f_d3c0,
        crate::forms::fields::read_u32_at_84(e, crate::word_as(at))
    )
    .into_ret()
    .u32()
        != 0
    {
        let state = typed_call!(
            crate::forms::FAMILY,
            0x0047_b250,
            crate::forms::file_records::bgs_open_close_form_get_open_state(
                e,
                crate::word_as(reference)
            )
        )
        .into_ret()
        .u32();
        let opening = u32::from(state == 1 || state == 2);
        typed_call!(
            crate::audio::FAMILY,
            0x0083_25b0,
            crate::audio::radio::fn_008325b0(e, crate::word_as(reference), crate::word_as(opening))
        );
    }
    true
}

/// `__RTDynamicCast` (`00ec43fb`, `cdecl`, five words) and the type
/// descriptors it is given: `.?AVTESForm@@` (`01183028`) to
/// `.?AVTESObjectACTI@@` (`01186584`).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_OBJECT_ACTI: u32 = 0x0118_6584;
/// `004fd3a0` (`thiscall`, no stack words) and `00407840` (`thiscall`, no
/// stack words): two more getters both `00511120` and `005111e0` read.
const FORM_004FD3A0: u32 = 0x004f_d3a0;
const FORM_00407840: u32 = 0x0040_7840;
const COMPARE_ALL_COMPONENTS: u32 = 0x0048_5270;
/// The `BSStringT` destructor (`004037d0`, `thiscall`).
const STRING_DESTRUCT: u32 = 0x0040_37d0;

/// Casts `form` to `TESObjectACTI` (`__RTDynamicCast(form, 0, TESForm,
/// TESObjectACTI, 0)`).
fn cast_to_activator(e: &mut Engine, form: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            crate::word_as(0u32),
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_OBJECT_ACTI),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32()
}

// Typed from 005111e0
/// Unnamed in the engine map (`thiscall`, one word, `RET 4`): whether
/// `this` differs from `other` (true) or matches it (false). A form that
/// does not cast to `TESObjectACTI` differs; so does any of `004fd3a0`,
/// `00407820`, `00407840`, slot +0x140 and `004fd3c0` answering differently
/// for the two (compared in that order); then the two strings `005110e0`
/// copies are compared by `00501c90` (on this form's copy, with the other's
/// and 1; both copies destroyed after), and a non-zero answer differs;
/// last, `TESForm::CompareAllComponents(other)` decides.
pub fn fn_005111e0(e: &mut Engine, this: Ptr, form: u32) -> bool {
    let other = cast_to_activator(e, form);
    if other == 0 {
        return true;
    }
    for getter in [FORM_004FD3A0, FORM_SOUND, FORM_00407840] {
        let mine = e.call(getter, &args![this]).u32();
        if mine != e.call(getter, &args![other]).u32() {
            return true;
        }
    }
    let mine = e.vcall(this.addr(), 0x140, &args![]).u32();
    if mine != e.vcall(other, 0x140, &args![]).u32() {
        return true;
    }
    let mine = typed_call!(
        crate::forms::FAMILY,
        0x004f_d3c0,
        crate::forms::fields::read_u32_at_84(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    if mine
        != typed_call!(
            crate::forms::FAMILY,
            0x004f_d3c0,
            crate::forms::fields::read_u32_at_84(e, crate::word_as(other))
        )
        .into_ret()
        .u32()
    {
        return true;
    }
    let compared = e.with_stack(0x10, |e, strings| {
        let strings = strings.addr();
        let theirs: Ptr = typed_call!(
            crate::forms::FAMILY,
            0x0051_10e0,
            crate::forms::lifecycle::query_string_copy(
                e,
                crate::word_as(Ptr::<()>::new(other)),
                crate::word_as(Ptr::<()>::new(strings))
            )
        )
        .into_ret()
        .ptr();
        let mine: Ptr = typed_call!(
            crate::forms::FAMILY,
            0x0051_10e0,
            crate::forms::lifecycle::query_string_copy(
                e,
                crate::word_as(this),
                crate::word_as(Ptr::<()>::new(strings + 8))
            )
        )
        .into_ret()
        .ptr();
        let compared = typed_call!(
            crate::forms::FAMILY,
            0x0050_1c90,
            crate::forms::methods::query(
                e,
                crate::word_as(mine),
                crate::word_as(theirs),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(strings + 8))
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(strings))
        );
        compared
    });
    if compared != 0 {
        return true;
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    )
    .into_ret()
    .bool()
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0051_11e0, fn_005111e0(Ptr, u32) -> bool),
        entry!(0x0051_13f0, fn_005113f0(Ptr, u32, u32, u8, u32, u32) -> bool),
    ]
}
