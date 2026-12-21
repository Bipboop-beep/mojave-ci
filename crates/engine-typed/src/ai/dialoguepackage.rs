use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `DialoguePackage` fields on PC (the Xbox PDB's offsets less 0x10:
/// `TESPackage` is 0x80 bytes on PC): `handle` (`BSSoundHandle`) +0x80,
/// `ptopic` +0x8C, `flistentimer` +0x90, `pTalkingActor` +0x94,
/// `bWaitingforLipFile` +0x98, `pGenericSecondLoc` +0x9C, `bUseIdleManager`
/// +0xA0, `pConversation` +0xA4, `pCurrentItem` +0xA8, `pCurrentResponse`
/// +0xAC, `pActor` +0xB0, `pTargetActor` +0xB4, `pTalkingActivator` +0xB8,
/// `bActorHeadTrack` +0xBC, `bCreatedPack` +0xBD, `bContinueMoving` +0xBE,
/// `bTargetContinueMoving` +0xBF, `bTargetMoveTowardStarter` +0xC0,
/// `bDoNotControlTargetMovement` +0xC1, `bReachedAmbushLocation` +0xC2,
/// `iEmotion` +0xC4, `iEmotionValue` +0xC8, `bSoundFile` +0xCC.
const HANDLE: u32 = 0x80;
const LISTEN_TIMER: u32 = 0x90;
const TALKING_ACTOR: u32 = 0x94;
const WAITING_FOR_LIP_FILE: u32 = 0x98;
const USE_IDLE_MANAGER: u32 = 0xa0;
const CONVERSATION: u32 = 0xa4;
const CURRENT_ITEM: u32 = 0xa8;
const CURRENT_RESPONSE: u32 = 0xac;
const ACTOR: u32 = 0xb0;
const TARGET_ACTOR: u32 = 0xb4;
const TALKING_ACTIVATOR: u32 = 0xb8;
const DO_NOT_CONTROL_TARGET_MOVEMENT: u32 = 0xc1;
const EMOTION: u32 = 0xc4;
const EMOTION_VALUE: u32 = 0xc8;
const SOUND_FILE: u32 = 0xcc;
/// `Conversation::FirstItem` (`0083b9a0`, `thiscall`).
const CONVERSATION_FIRST_ITEM: u32 = 0x0083_b9a0;
/// The player (`011dea3c`) and `PlayerCharacter::CheckForClosesConversation`
/// (`00967730`, `thiscall (player, actor, target, package)`).
const PLAYER: u32 = 0x011d_ea3c;

fn field(this: Ptr, offset: u32) -> u32 {
    this.addr().wrapping_add(offset)
}

/// `Conversation::FirstItem`/`NextItem` (`0083b9a0`/`0083b9f0`),
/// `DialogueItem::FirstResponse`/`NextResponse`/`GetCurrentResponse`
/// (`0083c7b0`/`0083c7e0`/`0083c820`; `GetCurrentResponse` also answers a
/// conversation's current item) and `DialogueItem::RunResult` (`0083c850`,
/// thiscall(byte)).
const CONVERSATION_NEXT_ITEM: u32 = 0x0083_b9f0;
const ITEM_FIRST_RESPONSE: u32 = 0x0083_c7b0;
const ITEM_NEXT_RESPONSE: u32 = 0x0083_c7e0;
const GET_CURRENT: u32 = 0x0083_c820;
const ITEM_RUN_RESULT: u32 = 0x0083_c850;
/// `MobileObject::StopCurrentDialogue` (`00934250`, engine map).
const STOP_CURRENT_DIALOGUE: u32 = 0x0093_4250;
/// The response's speaker (`009611e0`, thiscall on the dialogue item).
const ITEM_SPEAKER: u32 = 0x0096_11e0;
/// `TESPackage::GetDialogueDoNotControlTarget` (`006727b0`, engine map).
const DO_NOT_CONTROL_TARGET: u32 = 0x0067_27b0;
/// `BSAudioManager::QInstance` (`00ad9060`) and its
/// `SetCompletionCallback` (`00adbfd0`, thiscall(handle id, callback,
/// form id)); the two callbacks the package uses (`00935cc0`, `00936ac0`).
const AUDIO_MANAGER: u32 = 0x00ad_9060;
const SET_COMPLETION_CALLBACK: u32 = 0x00ad_bfd0;
const LIP_FILE_CALLBACK: u32 = 0x0093_5cc0;
const DIALOGUE_DONE_CALLBACK: u32 = 0x0093_6ac0;
/// `BSStringT<char>` constructor (`004037b0`), constructor from a C string
/// (`004047f0`), `Set` (`00438470`) and destructor (`004037d0`).
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_FROM: u32 = 0x0040_47f0;
const STRING_SET: u32 = 0x0043_8470;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
/// `00460140` (thiscall): the response's text (a string object; its
/// pointer through `00559450`).
const RESPONSE_TEXT: u32 = 0x0046_0140;
/// The sound handle's assignment (`00418900`, thiscall(source)) and
/// release (`00483710`).
const HANDLE_ASSIGN: u32 = 0x0041_8900;
const HANDLE_RELEASE: u32 = 0x0048_3710;
/// The `bool` settings `Speak` reads (`00408d60`): `011e05ec` (lip sync),
/// `011d8928` (subtitles for everyone).
const LIP_SYNC_SETTING: u32 = 0x011e_05ec;
const ALL_SUBTITLES_SETTING: u32 = 0x011d_8928;
/// The byte at `011f122d` that also shows subtitles.
const SHOW_SUBTITLES: u32 = 0x011f_122d;
/// `float`s the listen timer is set to: 50.0 (`0101b268`), 2.0
/// (`010162c0`) and 10.0 (`01017b78`).
const LISTEN_LONG: u32 = 0x0101_b268;
const LISTEN_SHORT: u32 = 0x0101_62c0;
const LISTEN_DEFAULT: u32 = 0x0101_7b78;
/// `"AI: No responses found for conversation Topic Info..."`.
const NO_RESPONSES_MESSAGE: u32 = 0x0109_30cc;

/// `vcall(speaker, 0x284, ...)`, the actor's say call: the response's
/// values in the exe's evaluation order (`00441110`, `009611e0`,
/// `004048e0(006815c0)`, `0084e3a0`, `0044ddc0`), then the string, the
/// package's sound handle and `who` with the five trailing words. Answers
/// ST0.
fn say(e: &mut Engine, this: Ptr, speaker: u32, string: u32, who: u32, tail: [u32; 5]) -> f64 {
    let response = e.mem.u32(field(this, CURRENT_RESPONSE));
    let a = typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(response))
    )
    .into_ret()
    .u32();
    let response = e.mem.u32(field(this, CURRENT_RESPONSE));
    let b = typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(response))
    )
    .into_ret()
    .u32();
    let response = e.mem.u32(field(this, CURRENT_RESPONSE));
    let own = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, response));
    let c = typed_call!(
        crate::magic::FAMILY,
        0x0040_48e0,
        crate::magic::methods::effectitem_query_offset(e, crate::word_as(own))
    )
    .into_ret()
    .u32();
    let response = e.mem.u32(field(this, CURRENT_RESPONSE));
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, response));
    let response = e.mem.u32(field(this, CURRENT_RESPONSE));
    let kind = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, response));
    let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, string));
    e.vcall(
        speaker,
        0x284,
        &args![
            text,
            field(this, HANDLE),
            kind,
            id,
            c,
            b,
            a,
            who,
            tail[0],
            tail[1],
            tail[2],
            tail[3],
            tail[4]
        ],
    )
    .f64()
}

/// `008a5cf0(00543c30(response))` on `speaker` (the response's byte).
fn set_speaking(e: &mut Engine, this: Ptr, speaker: u32) {
    let response = e.mem.u32(field(this, CURRENT_RESPONSE));
    let byte = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_3c30,
        crate::cell_refs::records::get_tes_object_cell_c_cell_flags(e, crate::word_as(response))
    )
    .into_ret()
    .u8();
    typed_call!(
        crate::ai::FAMILY,
        0x008a_5cf0,
        crate::ai::actor_alert::set_use_emotion(
            e,
            crate::word_as(speaker),
            crate::word_as(u32::from(byte))
        )
    );
}

/// The audio manager's completion callback `callback` for the package's
/// sound handle, with `form`'s id.
fn completion_callback(e: &mut Engine, this: Ptr, callback: u32, form: u32) {
    let manager = e.call(AUDIO_MANAGER, &[]).u32();
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
    let handle = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, field(this, HANDLE))
    );
    e.call(
        SET_COMPLETION_CALLBACK,
        &args![manager, handle, callback, id],
    );
}

/// The talking activator's line (when its reference, `007af430`, is the
/// speaker): it becomes the talking actor and says the response to the
/// target (or to the starter when it is the target).
fn activator_says(e: &mut Engine, this: Ptr, speaker: u32, string: u32) -> Option<f64> {
    let activator = e.mem.u32(field(this, TALKING_ACTIVATOR));
    let reference = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, activator));
    if typed_call!(
        crate::forms::FAMILY,
        0x0051_6bf0,
        crate::forms::fields::tesobjectcont_read_u32_at_90(e, crate::word_as(reference))
    )
    .into_ret()
    .u32()
        != speaker
    {
        return None;
    }
    let mut who = e.mem.u32(field(this, TARGET_ACTOR));
    if e.mem.u32(field(this, TARGET_ACTOR)) == e.mem.u32(field(this, TALKING_ACTIVATOR)) {
        who = e.mem.u32(field(this, ACTOR));
    }
    let activator = e.mem.u32(field(this, TALKING_ACTIVATOR));
    e.mem.set_u32(field(this, TALKING_ACTOR), activator);
    set_speaking(e, this, activator);
    Some(say(e, this, activator, string, who, [0, 0, 0, 1, 1]))
}

/// The process's virtual `slot` (no words) answers true.
fn process_says(e: &mut Engine, actor: u32, slot: u32) -> bool {
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    e.vcall(process, slot, &args![]).bool()
}

// Typed from 009ee0a0
/// `DialoguePackage::Speak` (Xbox PDB; thiscall(`speak`, a byte), `RET 4`).
/// Nothing while the talking actor still talks (its byte +0x80 clear) or
/// the actor's process is busy (virtual +0x11C). Unless waiting for a lip
/// file it advances the conversation: the first item and response (the
/// head tracking through the target's process, virtual +0x644(1) and
/// +0x634(actor), unless the package does not control the target), or the
/// next response; the next item when the actor (virtual +0x2E8, +0x22C(0))
/// has no response left. Without an item both actors get virtual +0x200(1)
/// (the target unless `GetDialogueDoNotControlTarget`); an item without a
/// response is reported. With a response and `speak`:
///
/// - an actor speaker (virtual +0x100) stops the current talking actor,
///   starts the response's sound (`00933150`, with the lip callback) when
///   the package plays sound files, then, with lip sync
///   (`011e05ec`) and an idle process (virtual +0x37C, +0x36C, +0x378),
///   sets the emotion (`0044ddc0`, `0084e3a0`, `00705b10`), runs the
///   item's result, says the line (virtual +0x284) with the talking
///   activator's line too, and waits for the lip file or sets the
///   completion callback and the listen timer (50); otherwise says the
///   line without lip sync, the process's virtual +0x380(0) and +0x374(0),
///   and the listen timer 2. Then the actor's and target's processes look
///   at each other (virtual +0x44).
/// - another speaker plays the response's text as a sound file (copied to
///   a 0x200-byte buffer, `00406d30`) through the talking activator or
///   `BSAudio` (`00ad7480` with flags 0x106, positioned at the speaker
///   (`00ad8be0`, `00ad8b60`, `00ad8f20`) and played (`00ad8870(1, 0)`).
///
/// The player's dialogue (or the byte at `011f122d`) shows the subtitle
/// (`Interface::ShowSubtitle`) when every subtitle is on (`011d8928`) or
/// the speaker always shows them (`Actor::AlwaysShowSubtitles`); a speaker
/// other than the target sets an expired listen timer to 10.
pub fn dialogue_package_speak(e: &mut Engine, this: Ptr, speak: u32) {
    let speak = speak as u8;
    let talking = e.mem.u32(field(this, TALKING_ACTOR));
    if talking != 0 && e.mem.u8(talking.wrapping_add(0x80)) == 0 {
        return;
    }
    let actor = e.mem.u32(field(this, ACTOR));
    if process_says(e, actor, 0x11c) {
        return;
    }
    // The exe also sets a local "started" byte here that nothing reads.
    if e.mem.u8(field(this, WAITING_FOR_LIP_FILE)) == 0 && advance(e, this) {
        return;
    }
    if e.mem.u32(field(this, CURRENT_ITEM)) == 0 {
        let actor = e.mem.u32(field(this, ACTOR));
        e.vcall(actor, 0x200, &args![1u32]);
        if !typed_call!(
            crate::forms::FAMILY,
            0x0067_27b0,
            crate::forms::package::dialogue_do_not_control_target(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
        {
            let target = e.mem.u32(field(this, TARGET_ACTOR));
            e.vcall(target, 0x200, &args![1u32]);
        }
        return;
    }
    if e.mem.u32(field(this, CURRENT_RESPONSE)) == 0 {
        let item = e.mem.u32(field(this, CURRENT_ITEM));
        typed_call!(
            crate::interface::FAMILY,
            0x0083_c7b0,
            crate::interface::dialogue_item::dialogue_item_first_response(e, crate::word_as(item))
        );
        let item = e.mem.u32(field(this, CURRENT_ITEM));
        let response = typed_call!(
            crate::interface::FAMILY,
            0x0083_c820,
            crate::interface::dialogue_item::dialogue_item_get_current_response(
                e,
                crate::word_as(item)
            )
        )
        .into_ret()
        .u32();
        e.mem.set_u32(field(this, CURRENT_RESPONSE), response);
        if e.mem.u32(field(this, CURRENT_RESPONSE)) == 0 {
            let item = e.mem.u32(field(this, CURRENT_ITEM));
            let info = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item));
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, info));
            e.call(0x005b_5e40, &args![NO_RESPONSES_MESSAGE, id]);
        }
    }
    if e.mem.u32(field(this, CURRENT_RESPONSE)) == 0 {
        return;
    }
    let item = e.mem.u32(field(this, CURRENT_ITEM));
    let speaker = typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(item))
    )
    .into_ret()
    .u32();
    if e.vcall(speaker, 0x100, &args![]).bool() {
        let item = e.mem.u32(field(this, CURRENT_ITEM));
        let speaker = typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(item))
        )
        .into_ret()
        .u32();
        let mut unanswered = true;
        if speaker != 0 && speak != 0 {
            e.with_stack(0x40, |e, frame| {
                let ebp = frame.addr() + 0x40;
                unanswered = actor_speaks(e, this, speaker, ebp);
            });
        }
        if unanswered {
            look_at_each_other(e, this);
        }
    } else if speaker != 0 && speak != 0 {
        e.with_stack(0x2a0, |e, frame| {
            let ebp = frame.addr() + 0x2a0;
            other_speaks(e, this, speaker, ebp);
        });
    }
}

/// The conversation step of [`dialogue_package_speak`] (not waiting for a
/// lip file).
fn advance(e: &mut Engine, this: Ptr) -> bool {
    if e.mem.u32(field(this, CURRENT_ITEM)) == 0 {
        if e.mem.u32(field(this, CONVERSATION)) == 0 {
            let actor = e.mem.u32(field(this, ACTOR));
            e.vcall(actor, 0x200, &args![1u32]);
            let target = e.mem.u32(field(this, TARGET_ACTOR));
            e.vcall(target, 0x200, &args![1u32]);
            // The exe leaves `Speak` here.
            return true;
        }
        if typed_call!(
            crate::ai::FAMILY,
            0x009e_f510,
            crate::ai::operations::dialoguepackage_get_actor_head_track(e, crate::word_as(this))
        )
        .into_ret()
        .u8()
            != 0
            && e.mem.u8(field(this, DO_NOT_CONTROL_TARGET_MOVEMENT)) == 0
        {
            let target = e.mem.u32(field(this, TARGET_ACTOR));
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
            e.vcall(process, 0x644, &args![1u32]);
            let target = e.mem.u32(field(this, TARGET_ACTOR));
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
            let actor = e.mem.u32(field(this, ACTOR));
            e.vcall(process, 0x634, &args![actor]);
        }
        let conversation = e.mem.u32(field(this, CONVERSATION));
        typed_call!(
            crate::interface::FAMILY,
            0x0083_b9a0,
            crate::interface::conversation::conversation_first_item(
                e,
                crate::word_as(conversation)
            )
        );
        let conversation = e.mem.u32(field(this, CONVERSATION));
        let item = typed_call!(
            crate::interface::FAMILY,
            0x0083_c820,
            crate::interface::dialogue_item::dialogue_item_get_current_response(
                e,
                crate::word_as(conversation)
            )
        )
        .into_ret()
        .u32();
        e.mem.set_u32(field(this, CURRENT_ITEM), item);
        if e.mem.u32(field(this, CURRENT_ITEM)) != 0 {
            let item = e.mem.u32(field(this, CURRENT_ITEM));
            typed_call!(
                crate::interface::FAMILY,
                0x0083_c7b0,
                crate::interface::dialogue_item::dialogue_item_first_response(
                    e,
                    crate::word_as(item)
                )
            );
            let item = e.mem.u32(field(this, CURRENT_ITEM));
            let response = typed_call!(
                crate::interface::FAMILY,
                0x0083_c820,
                crate::interface::dialogue_item::dialogue_item_get_current_response(
                    e,
                    crate::word_as(item)
                )
            )
            .into_ret()
            .u32();
            e.mem.set_u32(field(this, CURRENT_RESPONSE), response);
        } else {
            let actor = e.mem.u32(field(this, ACTOR));
            e.vcall(actor, 0x200, &args![1u32]);
            if !typed_call!(
                crate::forms::FAMILY,
                0x0067_27b0,
                crate::forms::package::dialogue_do_not_control_target(e, crate::word_as(this))
            )
            .into_ret()
            .bool()
            {
                let target = e.mem.u32(field(this, TARGET_ACTOR));
                e.vcall(target, 0x200, &args![1u32]);
            }
        }
    } else if e.mem.u32(field(this, CURRENT_RESPONSE)) != 0 {
        let item = e.mem.u32(field(this, CURRENT_ITEM));
        typed_call!(
            crate::interface::FAMILY,
            0x0083_c7e0,
            crate::interface::dialogue_item::dialogue_item_next_response(e, crate::word_as(item))
        );
        let item = e.mem.u32(field(this, CURRENT_ITEM));
        let response = typed_call!(
            crate::interface::FAMILY,
            0x0083_c820,
            crate::interface::dialogue_item::dialogue_item_get_current_response(
                e,
                crate::word_as(item)
            )
        )
        .into_ret()
        .u32();
        e.mem.set_u32(field(this, CURRENT_RESPONSE), response);
    }
    let actor = e.mem.u32(field(this, ACTOR));
    if actor == 0 {
        return false;
    }
    // 009ee367: JIP's G102 (a fix) replaces the two state calls with "the actor's life state is
    // dead (2)"; the seam answers that byte (words: the actor). One load while JIP is not
    // installed.
    let jip = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(0x009e_e367, &[actor])
    } else {
        None
    };
    let busy = match jip {
        Some(dead) => dead != 0,
        None => {
            e.vcall(actor, 0x2e8, &args![]).bool() || {
                let actor = e.mem.u32(field(this, ACTOR));
                e.vcall(actor, 0x22c, &args![0u32]).bool()
            }
        }
    };
    if !busy {
        if e.mem.u32(field(this, CURRENT_RESPONSE)) == 0 {
            let conversation = e.mem.u32(field(this, CONVERSATION));
            typed_call!(
                crate::interface::FAMILY,
                0x0083_b9f0,
                crate::interface::conversation::conversation_next_item(
                    e,
                    crate::word_as(conversation)
                )
            );
            let conversation = e.mem.u32(field(this, CONVERSATION));
            let item = typed_call!(
                crate::interface::FAMILY,
                0x0083_c820,
                crate::interface::dialogue_item::dialogue_item_get_current_response(
                    e,
                    crate::word_as(conversation)
                )
            )
            .into_ret()
            .u32();
            e.mem.set_u32(field(this, CURRENT_ITEM), item);
        }
    } else if e.mem.u32(field(this, CURRENT_RESPONSE)) == 0 {
        e.mem.set_u32(field(this, CURRENT_ITEM), 0);
    }
    false
}

/// The actor speaker's line on its frame (`ebp`); answers whether the
/// actors should still look at each other (the exe's `[ebp-0xE]`).
fn actor_speaks(e: &mut Engine, this: Ptr, speaker: u32, ebp: u32) -> bool {
    let string = ebp - 0x20;
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(string))
    );
    let talking = e.mem.u32(field(this, TALKING_ACTOR));
    if talking != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0093_4250,
            crate::ai::mobile_object_dialogue::stop_current_dialogue(e, crate::word_as(talking))
        );
        e.mem.set_u32(field(this, TALKING_ACTOR), 0);
    }
    let mut speak_now = true;
    let response = e.mem.u32(field(this, CURRENT_RESPONSE));
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response)) != 0
        && e.mem.u8(field(this, SOUND_FILE)) != 0
    {
        let response = e.mem.u32(field(this, CURRENT_RESPONSE));
        let sound = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response));
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
        let handle = ebp - 0x38;
        typed_call!(
            crate::ai::FAMILY,
            0x0093_3150,
            crate::ai::mobile_object::play_sound_id(
                e,
                crate::word_as(speaker),
                crate::word_as(handle),
                crate::word_as(id),
                crate::word_as(0u32),
                crate::word_as(0x4000_0102u32),
                crate::word_as(1u32)
            )
        );
        let manager = e.call(AUDIO_MANAGER, &[]).u32();
        let actor = e.mem.u32(field(this, ACTOR));
        let actor_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, actor));
        let handle_id = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, handle));
        e.call(
            SET_COMPLETION_CALLBACK,
            &args![manager, handle_id, LIP_FILE_CALLBACK, actor_id],
        );
        e.mem.set_u8(field(this, SOUND_FILE), 0);
        speak_now = false;
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    }
    let mut unanswered = true;
    if speak_now && e.mem.u8(field(this, SOUND_FILE)) != 0 {
        let response = e.mem.u32(field(this, CURRENT_RESPONSE));
        let text = typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(response))
        )
        .addr();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0043_8470,
            crate::extra_data::object_templates::bs_string_t_set(
                e,
                crate::word_as(string),
                crate::word_as(text)
            )
        );
        let lip_synced = {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
            e.vcall(process, 0x37c, &args![]).u32() == 0
        } && !process_says(e, speaker, 0x36c)
            && {
                let value = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_8d60,
                    crate::game_update::readers::setting_byte(e, crate::word_as(LIP_SYNC_SETTING))
                )
                .into_ret()
                .u32();
                e.mem.u8(value) != 0
            }
            && !process_says(e, speaker, 0x378);
        if lip_synced {
            speak_with_lip_sync(e, this, speaker, string);
            typed_call!(
                crate::magic::FAMILY,
                0x0040_37d0,
                crate::magic::lifecycle::destruct(e, crate::word_as(string))
            );
            // The exe leaves `Speak` here.
            return false;
        }
        if process_says(e, speaker, 0x36c) && !process_says(e, speaker, 0x378) {
            typed_call!(
                crate::magic::FAMILY,
                0x0040_37d0,
                crate::magic::lifecycle::destruct(e, crate::word_as(string))
            );
            return false;
        }
        let value = typed_call!(
            crate::game_update::FAMILY,
            0x0040_8d60,
            crate::game_update::readers::setting_byte(e, crate::word_as(LIP_SYNC_SETTING))
        )
        .into_ret()
        .u32();
        if e.mem.u8(value) == 0 && e.mem.u32(field(this, CURRENT_ITEM)) != 0 {
            let item = e.mem.u32(field(this, CURRENT_ITEM));
            typed_call!(
                crate::interface::FAMILY,
                0x0083_c850,
                crate::interface::dialogue_item::dialogue_item_run_result(
                    e,
                    crate::word_as(item),
                    crate::word_as(0u32)
                )
            );
        }
        e.mem.set_u32(field(this, TALKING_ACTOR), speaker);
        set_speaking(e, this, speaker);
        let use_idle = u32::from(e.mem.u8(field(this, USE_IDLE_MANAGER)));
        let target = e.mem.u32(field(this, TARGET_ACTOR));
        say(e, this, speaker, string, target, [1, 0, 0, 1, use_idle]);
        // The exe tests the talking activator twice here.
        if e.mem.u32(field(this, TALKING_ACTIVATOR)) != 0 {
            let activator = e.mem.u32(field(this, TALKING_ACTIVATOR));
            if activator != 0 {
                activator_says(e, this, speaker, string);
            }
        }
        let actor = e.mem.u32(field(this, ACTOR));
        completion_callback(e, this, DIALOGUE_DONE_CALLBACK, actor);
        e.mem.set_u8(speaker.wrapping_add(0x80), 0);
        unanswered = false;
        e.mem.set_u32(field(this, TALKING_ACTOR), speaker);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
        e.vcall(process, 0x380, &args![0u32]);
        e.mem.set_u8(field(this, WAITING_FOR_LIP_FILE), 0);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
        e.vcall(process, 0x374, &args![0u32]);
        if e.mem.u32(field(this, ACTOR)) != e.mem.u32(field(this, TARGET_ACTOR)) {
            let timer = x87_quiet_bits(e.global::<u32>(LISTEN_SHORT));
            e.mem.set_u32(field(this, LISTEN_TIMER), timer);
        }
        let talking = e.mem.u32(field(this, TALKING_ACTOR));
        e.vcall(talking, 0x1e4, &args![]);
        let target = e.mem.u32(field(this, TARGET_ACTOR));
        e.vcall(target, 0x1e4, &args![]);
    }
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(string))
    );
    unanswered
}

/// The lip-synced line of [`actor_speaks`].
fn speak_with_lip_sync(e: &mut Engine, this: Ptr, speaker: u32, string: u32) {
    let response = e.mem.u32(field(this, CURRENT_RESPONSE));
    let emotion = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, response));
    e.mem.set_u32(field(this, EMOTION), emotion);
    let response = e.mem.u32(field(this, CURRENT_RESPONSE));
    let value = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, response));
    e.mem.set_u32(field(this, EMOTION_VALUE), value);
    let emotion = e.mem.u32(field(this, EMOTION));
    e.call(0x0070_5b10, &args![this, emotion]);
    if e.mem.u32(field(this, CURRENT_ITEM)) != 0 {
        let item = e.mem.u32(field(this, CURRENT_ITEM));
        typed_call!(
            crate::interface::FAMILY,
            0x0083_c850,
            crate::interface::dialogue_item::dialogue_item_run_result(
                e,
                crate::word_as(item),
                crate::word_as(0u32)
            )
        );
    }
    e.mem.set_u32(field(this, TALKING_ACTOR), speaker);
    set_speaking(e, this, speaker);
    let use_idle = u32::from(e.mem.u8(field(this, USE_IDLE_MANAGER)));
    let target = e.mem.u32(field(this, TARGET_ACTOR));
    // The duration (ST0) is stored in a local nothing reads.
    say(e, this, speaker, string, target, [1, 0, 1, 1, use_idle]);
    if e.mem.u32(field(this, TALKING_ACTIVATOR)) != 0 {
        activator_says(e, this, speaker, string);
    }
    if process_says(e, speaker, 0x36c) {
        e.mem.set_u8(field(this, WAITING_FOR_LIP_FILE), 1);
    } else {
        let actor = e.mem.u32(field(this, ACTOR));
        completion_callback(e, this, DIALOGUE_DONE_CALLBACK, actor);
        if e.mem.u32(field(this, ACTOR)) != e.mem.u32(field(this, TARGET_ACTOR)) {
            let timer = x87_quiet_bits(e.global::<u32>(LISTEN_LONG));
            e.mem.set_u32(field(this, LISTEN_TIMER), timer);
        }
        e.mem.set_u8(speaker.wrapping_add(0x80), 0);
    }
}

/// The actor's and the target's processes' virtual +0x44 toward each
/// other (`(actor, 0, 2, 0, 1, 1)`), the target's only when the talking
/// actor is someone else with a process.
fn look_at_each_other(e: &mut Engine, this: Ptr) {
    let actor = e.mem.u32(field(this, ACTOR));
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
        let actor = e.mem.u32(field(this, ACTOR));
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let actor = e.mem.u32(field(this, ACTOR));
        e.vcall(process, 0x44, &args![actor, 0u32, 2u32, 0u32, 1u32, 1u32]);
    }
    let talking = e.mem.u32(field(this, TALKING_ACTOR));
    if e.mem.u32(field(this, ACTOR)) != talking
        && talking != 0
        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, talking)) != 0
    {
        let target = e.mem.u32(field(this, TARGET_ACTOR));
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
        let target = e.mem.u32(field(this, TARGET_ACTOR));
        e.vcall(process, 0x44, &args![target, 0u32, 2u32, 0u32, 1u32, 1u32]);
    }
}

/// The non-actor speaker's line on its frame (`ebp`).
fn other_speaks(e: &mut Engine, this: Ptr, speaker: u32, ebp: u32) {
    let string = ebp - 0x26c;
    let text_string = ebp - 0x274;
    let file = ebp - 0x264;
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(string))
    );
    let response = e.mem.u32(field(this, CURRENT_RESPONSE));
    let text = typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, crate::word_as(response))
    )
    .addr();
    typed_call!(
        crate::magic::FAMILY,
        0x0040_47f0,
        crate::magic::methods::effectitem_query_in_order(
            e,
            crate::word_as(text_string),
            crate::word_as(text)
        )
    );
    let response = e.mem.u32(field(this, CURRENT_RESPONSE));
    let text = typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, crate::word_as(response))
    )
    .addr();
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text)) != 0 {
        let response = e.mem.u32(field(this, CURRENT_RESPONSE));
        let text = typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(response))
        )
        .addr();
        let chars = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(file),
                crate::word_as(0x200u32),
                crate::word_as(chars)
            )
        );
        let talking = e.mem.u32(field(this, TALKING_ACTOR));
        if talking != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x0093_4250,
                crate::ai::mobile_object_dialogue::stop_current_dialogue(
                    e,
                    crate::word_as(talking)
                )
            );
            e.mem.set_u32(field(this, TALKING_ACTOR), 0);
        }
        let response = e.mem.u32(field(this, CURRENT_RESPONSE));
        let text = typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(response))
        )
        .addr();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0043_8470,
            crate::extra_data::object_templates::bs_string_t_set(
                e,
                crate::word_as(string),
                crate::word_as(text)
            )
        );
        if e.mem.u32(field(this, TALKING_ACTIVATOR)) != 0 {
            let activator = e.mem.u32(field(this, TALKING_ACTIVATOR));
            // The activator's reference is fetched into a local nothing reads.
            typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, activator));
            set_speaking(e, this, activator);
            let activator = e.mem.u32(field(this, TALKING_ACTIVATOR));
            e.mem.set_u32(field(this, TALKING_ACTOR), activator);
            let target = e.mem.u32(field(this, TARGET_ACTOR));
            say(e, this, activator, string, target, [0, 0, 0, 1, 1]);
            let activator = e.mem.u32(field(this, TALKING_ACTIVATOR));
            completion_callback(e, this, DIALOGUE_DONE_CALLBACK, activator);
            let activator = e.mem.u32(field(this, TALKING_ACTIVATOR));
            e.mem.set_u8(activator.wrapping_add(0x80), 0);
        } else {
            // The exe builds the flags as `0x104 | 2`.
            let flags = 0x104u32 | 2;
            let handle = ebp - 0x298;
            let audio = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            );
            let made = e
                .call(0x00ad_7480, &args![audio, handle, file, flags, 0u32])
                .u32();
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8900,
                crate::extra_data::access::sound_handle_copy(
                    e,
                    crate::word_as(field(this, HANDLE)),
                    crate::word_as(made)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
            );
            let position = e.vcall(speaker, 0x1f4, &args![]).u32();
            let point = [
                e.mem.u32(position),
                e.mem.u32(position.wrapping_add(4)),
                e.mem.u32(position.wrapping_add(8)),
            ];
            // `BSSoundHandle::SetMinMax` (engine map) gets `005790b0`'s
            // `float` first and `005790d0`'s second; `005790d0` runs first.
            let second = x87_store32(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_90d0,
                    crate::cell_refs::methods::tesobjectrefr_query_object_sound_range_max(e)
                ))
                .f64(),
            );
            let first = x87_store32(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_90b0,
                    crate::cell_refs::methods::tesobjectrefr_query_object_sound_range_min(e)
                ))
                .f64(),
            );
            typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8be0,
                crate::bs_audio::handle::set_min_max(
                    e,
                    crate::word_as(field(this, HANDLE)),
                    crate::word_as(first),
                    crate::word_as(second)
                )
            );
            e.call(
                0x00ad_8b60,
                &args![
                    field(this, HANDLE),
                    x87_quiet_bits(point[0]),
                    x87_quiet_bits(point[1]),
                    x87_quiet_bits(point[2])
                ],
            );
            let root = e.vcall(speaker, 0x1d0, &args![]).u32();
            typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8f20,
                crate::bs_audio::handle::set_object_to_follow(
                    e,
                    crate::word_as(field(this, HANDLE)),
                    crate::word_as(root)
                )
            );
            typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8870,
                crate::bs_audio::handle::play_after(
                    e,
                    crate::word_as(field(this, HANDLE)),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
        }
    }
    subtitle(e, this, speaker);
    let timer = e.mem.u32(field(this, LISTEN_TIMER));
    // `FCOMP` with the `double` 0, `TEST AH,0x41`/`JP`: an ordered "at
    // most" passes.
    if x87_load32(timer) <= e.global::<f64>(0x0101_2060)
        && e.mem.u32(field(this, TARGET_ACTOR)) != speaker
    {
        let timer = x87_quiet_bits(e.global::<u32>(LISTEN_DEFAULT));
        e.mem.set_u32(field(this, LISTEN_TIMER), timer);
    }
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(text_string))
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(string))
    );
}

/// The subtitle of [`other_speaks`]: for the player's dialogue package
/// (the player's +0x208) or with the byte at `011f122d`, when the
/// conversation's current item has a current response with text.
fn subtitle(e: &mut Engine, this: Ptr, speaker: u32) {
    let player = e.global::<u32>(PLAYER);
    let players = e.mem.u32(player.wrapping_add(0x208)) == this.addr();
    if !players && e.mem.u8(SHOW_SUBTITLES) == 0 {
        return;
    }
    let text = |e: &mut Engine, this: Ptr, depth: u32| {
        let conversation = e.mem.u32(field(this, CONVERSATION));
        let mut value = typed_call!(
            crate::interface::FAMILY,
            0x0083_c820,
            crate::interface::dialogue_item::dialogue_item_get_current_response(
                e,
                crate::word_as(conversation)
            )
        )
        .into_ret()
        .u32();
        for _ in 1..depth {
            value = typed_call!(
                crate::interface::FAMILY,
                0x0083_c820,
                crate::interface::dialogue_item::dialogue_item_get_current_response(
                    e,
                    crate::word_as(value)
                )
            )
            .into_ret()
            .u32();
        }
        value
    };
    if text(e, this, 1) == 0 || text(e, this, 2) == 0 {
        return;
    }
    let response = text(e, this, 2);
    let own = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, response));
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, own)) == 0 {
        return;
    }
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(ALL_SUBTITLES_SETTING))
    )
    .into_ret()
    .u32();
    let shown = e.mem.u8(value) != 0
        || (e.vcall(speaker, 0x100, &args![]).bool()
            && typed_call!(
                crate::ai::FAMILY,
                0x008c_1bc0,
                crate::ai::actor_p7::always_show_subtitles(e, crate::word_as(speaker))
            )
            .into_ret()
            .bool());
    if !shown {
        return;
    }
    let target = e.mem.u32(field(this, TARGET_ACTOR));
    let position = e.vcall(speaker, 0x1f4, &args![]).u32();
    let point = [
        e.mem.u32(position),
        e.mem.u32(position.wrapping_add(4)),
        e.mem.u32(position.wrapping_add(8)),
    ];
    e.with_stack(0xc, |e, copy| {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(copy),
                crate::word_as(field(this, HANDLE))
            )
        );
        let handle = [
            e.mem.u32(copy.addr()),
            e.mem.u32(copy.addr() + 4),
            e.mem.u32(copy.addr() + 8),
        ];
        let response = text(e, this, 2);
        let own = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, response));
        let chars = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, own));
        e.call(
            0x0070_5210,
            &args![
                chars, handle[0], handle[1], handle[2], point[0], point[1], point[2], target, 0u32
            ],
        );
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009e_e0a0, dialogue_package_speak(Ptr, u32))]
}
