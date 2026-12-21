//! The radio: its station and receiver lists, its periodic update, the Pip-Boy radio, the station
//! update that plays the responses, the save/load of the radio, and the `RadioConvTask`.
//!
//! The audio family runs on the main thread and on the media threads, so the row is
//! [`Threads::Both`](engine_core::typed::Threads) and the x87 maths uses the control word or
//! [`Real`](crate::native::Real): it runs as `f32` on main and `f64` on the media threads, each
//! float store rounded as the exe rounds it.

use super::FAMILY;
use crate::native::{float_precision, Real};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_step;
use engine_core::x87::{x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, X87Ext};
use engine_core::{args, entry, typed_call, Engine};

// ---------------------------------------------------------------------------
// The radio's statics (`FalloutRadio`, Xbox PDB, has only statics). Which PDB
// static each address is is not confirmed; they are named by their use.

/// Set by `Shutdown`; every update stops while it is set.
const SHUTTING_DOWN: u32 = 0x011d_d436;
/// The station list (`BSSimpleList` of `FORadioStation *`, first node embedded).
const STATION_LIST: u32 = 0x011d_d554;
/// The receiver list (`BSSimpleList` of `FORadioReceiver *`).
const RECEIVER_LIST: u32 = 0x011d_d58c;
/// The list of stations already reported (references).
const DISCOVERED_LIST: u32 = 0x011d_d59c;
/// The time of the last periodic update.
const LAST_UPDATE: u32 = 0x011d_d424;
/// The setting with the periodic update interval.
const UPDATE_INTERVAL_SETTING: u32 = 0x011d_d5cc;
/// The timer object `00825c00` reads the time from.
const TIMER: u32 = 0x011f_6394;
/// A byte the update sets once the player's check (`00425fd0`) has passed.
const PLAYER_CHECK_SEEN: u32 = 0x011d_d435;
/// The queued and the current radio state flags.
const QUEUED_STATE: u32 = 0x011d_d438;
const RADIO_STATE: u32 = 0x011d_d43c;
/// The sound form the update looks up once (data handler `011c3f2c`).
const ATTENUATION_SOUND: u32 = 0x011d_d440;
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The Pip-Boy's current and lost stations.
const CURRENT_PIPBOY_STATION: u32 = 0x011d_d42c;
const LOST_PIPBOY_STATION: u32 = 0x011d_d430;
/// The other saved statics: a word, a byte and a string.
const SAVED_WORD: u32 = 0x011d_d428;
const SAVED_BYTE: u32 = 0x011d_d434;
const SAVED_STRING: u32 = 0x011d_d448;
/// A byte that suppresses the new-station message once.
const SKIP_DISCOVERY_MESSAGE: u32 = 0x011a_179c;
/// The setting `UpdateStations` scales signal strength with.
const SIGNAL_SETTING: u32 = 0x011d_d580;
/// The player (`PlayerCharacter *` global) and the task queue.
const PLAYER: u32 = 0x011d_ea3c;
const TASK_QUEUE: u32 = 0x0120_2d98;

/// The float list's clear and destructor bodies (`008373d0` builds one).
const FLOAT_LIST_CLEAR: u32 = 0x0083_7410;
/// `BGSTalkingActivator::GetRadioStationsInRangeOfRef` (cdecl: reference,
/// reference list, float list).
/// A setting's value address (`ECX` = the setting).
const SETTING_VALUE_ADDRESS: u32 = 0x0043_d4d0;
/// `TESDataHandler::GetSound_ov2` (`this`, editor id).
const GET_SOUND: u32 = 0x0046_16c0;
/// The display name of a reference (`this` only).
const REFERENCE_NAME: u32 = 0x0055_d520;
/// The message box shower (cdecl, six words).
const SHOW_MESSAGE: u32 = 0x0070_52f0;

/// The sound name and flags of the new-station message, its texts and
/// the message time.
const DISCOVERY_SOUND: u32 = 0x0107_ce94;
const DISCOVERY_SETTING: u32 = 0x011d_4348;
const DISCOVERY_TEXT: u32 = 0x0107_ce44;
const MESSAGE_TIME: u32 = 0x0101_62c0;
/// Constants of `UpdateStations`.
const ZERO_DOUBLE: u32 = 0x0101_2060;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
/// The editor id of the sound `Update` looks up.
const ATTENUATION_SOUND_ID: u32 = 0x0107_ce14;

/// The radio's critical section and its name in `UpdateStation`.
const RADIO_CRITICAL_SECTION: u32 = 0x011d_d5e8;
const UPDATE_STATION_NAME: u32 = 0x0107_ceb0;
const RUN_RESULT: u32 = 0x0061_f170;
/// The sound handle's validity, pause, duration and setters.
const SOUND_SET_VOLUME: u32 = 0x00ad_89e0;
const SOUND_SET_POSITION: u32 = 0x00ad_8b60;
const SOUND_SET_FLAG: u32 = 0x004f_15a0;
const AUDIO_SOUND_BY_FILE: u32 = 0x00ad_7480;
const VECTOR_SUBTRACT: u32 = 0x0043_9ef0;
/// The volume curve, the sound source cast and the RTTI cast.
const VOLUME_CURVE: u32 = 0x004d_d150;
/// The Pip-Boy's voice and static handles (`PipboyVoiceHndl`,
/// `PipboyStaticHndl` in the Xbox PDB; which is which is not confirmed).
const PIPBOY_HANDLE_5BC: u32 = 0x011d_d5bc;
const PIPBOY_HANDLE_638: u32 = 0x011d_d638;
/// Constants and settings of `00834260`.
const DEFAULT_RANGE: u32 = 0x0104_fca0;
const NO_POSITION: u32 = 0x011f_426c;
const LARGEST_FLOAT: u32 = 0x0101_6970;
const STATIC_SOUND: u32 = 0x0107_ce34;
const VOLUME_EXPONENT: u32 = 0x0101_6264;
const RANGE_SCALE: u32 = 0x0106_ebc8;
const ACTOR_RANGE_SETTING: u32 = 0x011d_d62c;
const ACTOR_RANGE_SCALE: u32 = 0x0102_90f8;
const MIN_RANGE_SETTING: u32 = 0x011d_d5b0;
const VOICE_SUFFIX: u32 = 0x0107_cea8;
const TYPE_FORM_BASE: u32 = 0x0118_3108;
const TYPE_SOUND_SOURCE: u32 = 0x0118_6584;
const COMPLETION_CALLBACK: u32 = 0x0083_57e0;
/// The byte `008325a0` stores (`011dd313`) and the byte `00833ce0` answers.
const MEDIA_HOLD_BYTE: u32 = 0x011d_d313;
const PIPBOY_STATE_BYTE: u32 = 0x011d_d437;
/// The byte `00833cf0` answers (`011dcfa4`).
const DIALOGUE_MENU_BYTE: u32 = 0x011d_cfa4;
/// `RadioConvTask`'s base constructor and vtable.
const RADIO_CONV_TASK_VTABLE: u32 = 0x0107_cf18;

/// The Pip-Boy update's texts, doubles and calls.
const SOUND_SIGNAL_LOST: u32 = 0x0107_ce80;
const TEXT_WAV: u32 = 0x0107_ce2c;
const TEXT_SOUND_PATH: u32 = 0x0107_ce20;
const TEXT_TWO_STRINGS: u32 = 0x0101_996c;
const DIALOGUE_VOLUME_FACTOR: u32 = 0x0101_ffa0;
const SETTING_SIGNAL_LOST: u32 = 0x011d_25f8;
const HUD: u32 = 0x011d_96c0;
const HUD_SHOW: u32 = 0x0077_5380;
const RTTI_TES_BOUND_OBJECT: u32 = 0x0118_3108;
/// The form's broadcast state setter and the two lock names.
const NAME_SET_BROADCAST_STATE: u32 = 0x0107_cecc;
const NAME_START_RADIO_CONVERSATION: u32 = 0x0107_ceec;
/// The import `EnableNPCRadio` calls for a station without a reference.
const RADIO_IMPORT: u32 = 0x00fd_f0c8;

/// The byte the Pip-Boy radio's on flag is stored in (`011dd434`).
const PIPBOY_RADIO_ON: u32 = SAVED_BYTE;
/// The RTTI type descriptors of `TESForm` and `TESObjectREFR`.
const RTTI_TES_FORM: u32 = 0x0118_3028;
const RTTI_TES_OBJECT_REFR: u32 = 0x0118_41cc;
/// The text `"Radio conversation task"` and the bounded format.
const TEXT_RADIO_CONVERSATION_TASK: u32 = 0x0107_cf4c;
const FORMAT_BOUNDED: u32 = 0x0040_6d00;

/// `FalloutRadio::FORadioReceiver` (Xbox PDB), 0x20 bytes.
pub struct FORadioReceiver;
/// `pRadio` (Xbox PDB): `TESObjectREFR *`.
pub const RECEIVER_RADIO: u32 = 0x00;
/// `bShouldBePlaying` (Xbox PDB).
pub const RECEIVER_SHOULD_PLAY: u32 = 0x1c;
/// `bJustStarted` (Xbox PDB).
pub const RECEIVER_JUST_STARTED: u32 = 0x1d;
/// `bInRange` (Xbox PDB).
pub const RECEIVER_IN_RANGE: u32 = 0x1e;
/// `bIsActor` (Xbox PDB).
pub const RECEIVER_IS_ACTOR: u32 = 0x1f;

/// `FalloutRadio::StationState` (Xbox PDB), 0x20 bytes.
pub struct StationState;
/// `pConvo` (Xbox PDB): `Conversation *`.
pub const STATE_CONVO: u32 = 0x00;
/// `pNextConvo` (Xbox PDB).
pub const STATE_NEXT_CONVO: u32 = 0x04;
/// `iCurrentItemStartTime` (Xbox PDB).
pub const STATE_ITEM_START: u32 = 0x08;
/// `iCurrentItemDuration` (Xbox PDB).
pub const STATE_ITEM_DURATION: u32 = 0x0c;
/// `cStationPower` (Xbox PDB).
pub const STATE_POWER: u32 = 0x10;
/// `cTargetPower` (Xbox PDB).
pub const STATE_TARGET_POWER: u32 = 0x11;
/// `iStationFlags` (Xbox PDB).
pub const STATE_FLAGS: u32 = 0x14;
/// `StationUsers` list of the `StationState` (at +0x18 of the state).
pub const STATE_USERS: u32 = 0x18;
/// `FalloutRadio::FORadioStation` (Xbox PDB), 0x24 bytes: the station
/// reference, then its `StationState` at +4.
pub const STATION_STATE: u32 = 4;
pub const STATION_USERS: u32 = 0x1c;

fn item_of(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(slot)
}

/// The radio reference of the receiver at a node.
fn radio_of(e: &mut Engine, node: u32) -> u32 {
    let receiver = item_of(e, node);
    e.mem.u32(receiver)
}

/// A flag byte of the receiver at a node.
fn receiver_byte(e: &mut Engine, node: u32, offset: u32) -> u8 {
    let receiver = item_of(e, node);
    e.mem.u8(receiver + offset)
}

/// Whether the reference is an actor (its slot `+0x100`).
fn is_actor(e: &mut Engine, reference: u32) -> bool {
    e.vcall(reference, 0x100, &args![]).bool()
}

fn next_of(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

fn is_empty(e: &mut Engine, node: u32) -> bool {
    typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
}

fn shutting_down(e: &Engine) -> bool {
    e.global::<u8>(SHUTTING_DOWN) != 0
}

/// Stops and releases a sound handle.
fn stop_and_release(e: &mut Engine, handle: u32) {
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_88f0,
        crate::bs_audio::handle::stop(e, crate::word_as(handle))
    );
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8d10,
        crate::bs_audio::handle::release(e, crate::word_as(handle))
    );
}

/// Deletes a conversation through its deleting destructor (when there is
/// one).
fn delete_conversation(e: &mut Engine, conversation: u32) {
    if conversation != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x0079_8450,
            crate::interface::map_menu_p2::fn_00798450(e, crate::word_as(conversation), 1u32)
        );
    }
}

/// Sets or clears `mask` in `iStationFlags`.
fn set_station_flag(e: &mut Engine, this: u32, mask: u32, on: u8) {
    let flags = e.mem.u32(this + STATE_FLAGS);
    let flags = if on != 0 { flags | mask } else { flags & !mask };
    e.mem.set_u32(this + STATE_FLAGS, flags);
}

fn station_flag(e: &Engine, this: u32, mask: u32) -> bool {
    e.mem.u32(this + STATE_FLAGS) & mask != 0
}

// Typed from 00832010
pub fn fallout_radio_shutdown(e: &mut Engine) {
    e.set_global(SHUTTING_DOWN, 1u8);
    typed_call!(
        FAMILY,
        0x0083_29a0,
        fallout_radio_clear_inactive_receivers(e, 1)
    );
    let mut node = STATION_LIST;
    while node != 0 && !is_empty(e, node) {
        let station = item_of(e, node);
        if e.mem.u32(station.wrapping_add(4)) != 0 {
            let next_conversation = item_of(e, node);
            let next_conversation = e.mem.u32(next_conversation.wrapping_add(4));
            delete_conversation(e, next_conversation);
            let station = item_of(e, node);
            e.mem.set_u32(station.wrapping_add(4), 0);
        }
        let station = item_of(e, node);
        if station != 0 {
            typed_call!(FAMILY, 0x0083_2160, fn_00832160(e, Ptr::new(station), 1));
        }
        node = next_of(e, node);
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(STATION_LIST))
    );
    let mut node = RECEIVER_LIST;
    while node != 0 && !is_empty(e, node) {
        let receiver = item_of(e, node);
        if receiver != 0 {
            typed_call!(FAMILY, 0x0083_2190, fn_00832190(e, Ptr::new(receiver), 1));
        }
        node = next_of(e, node);
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(RECEIVER_LIST))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(DISCOVERED_LIST))
    );
}

// Typed from 00832160
pub fn fn_00832160(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0083_21c0, fn_008321c0(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00832190
pub fn fn_00832190(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0083_21e0, fn_008321e0(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 008321c0
/// Thin wrapper: calls `00836030` with `ECX` = `this + 0x4`.
pub fn fn_008321c0(e: &mut Engine, this: Ptr) {
    typed_call!(
        FAMILY,
        0x0083_6030,
        fn_00836030(e, Ptr::new(this.addr().wrapping_add(4)))
    );
}

// Typed from 008321e0
pub fn fn_008321e0(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this.addr() + 0x10))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this.addr() + 4))
    );
}

// Typed from 00832240
pub fn fn_00832240(e: &mut Engine, reference: u32, keep: u32) -> bool {
    if e.global::<u8>(PIPBOY_RADIO_ON) == 0 || shutting_down(e) {
        return false;
    }
    let keep = low_byte(keep);
    let mut reference = reference;
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(SAVED_STRING),
            crate::word_as(0u32),
            0x104u32
        )
    );
    if reference == 0 {
        e.with_stack(8, |e, list| {
            typed_call!(
                crate::ai::FAMILY,
                0x0096_a2d0,
                crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(list))
            );
            let player = e.global::<u32>(PLAYER);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004ff1a0,
                crate::forms::forms_016::bgs_talking_activator_get_radio_stations_in_range_of_ref(
                    e,
                    crate::word_as(player),
                    crate::word_as(list),
                    crate::word_as(0u32)
                )
            );
            let node = list.addr();
            if node != 0 && item_of(e, node) != 0 {
                let first = item_of(e, node);
                if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, first)) != 0 {
                    reference = item_of(e, node);
                }
            }
            typed_call!(
                crate::scene::FAMILY,
                0x0046_ffb0,
                crate::scene::containers::list_destruct(e, crate::word_as(list))
            );
        });
    } else if keep != 0 {
        e.set_global(LOST_PIPBOY_STATION, 0u32);
        typed_call!(FAMILY, 0x0083_3d00, fallout_radio_update_stations(e, 1));
    }
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    let station = typed_call!(FAMILY, 0x0083_2830, fn_00832830(e, form));
    e.set_global(CURRENT_PIPBOY_STATION, station);
    if e.global::<u32>(CURRENT_PIPBOY_STATION) == 0 {
        let station = typed_call!(FAMILY, 0x0083_2cb0, fn_00832cb0(e, reference, 0));
        e.set_global(CURRENT_PIPBOY_STATION, station);
        if e.global::<u32>(CURRENT_PIPBOY_STATION) == 0 {
            typed_call!(FAMILY, 0x0083_24e0, fallout_radio_pipboy_radio_enable(e, 0));
        }
        if keep == 0 {
            typed_call!(FAMILY, 0x0083_3d00, fallout_radio_update_stations(e, 1));
        }
    } else {
        let station = e.global::<u32>(CURRENT_PIPBOY_STATION);
        let station_reference = e.mem.u32(station);
        let station_form = typed_call!(
            leaf::FAMILY,
            0x007a_f430,
            leaf::word_at_20(e, station_reference)
        );
        if station_form == typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference)) {
            let station = e.global::<u32>(CURRENT_PIPBOY_STATION);
            e.mem.set_u32(station, reference);
        }
    }
    let state = |e: &Engine| {
        Ptr::new(
            e.global::<u32>(CURRENT_PIPBOY_STATION)
                .wrapping_add(STATION_STATE),
        )
    };
    if typed_call!(FAMILY, 0x0083_2420, fn_00832420(e, state(e))) {
        let start = super::media::audio_clock(e).wrapping_add(0x32);
        let station = e.global::<u32>(CURRENT_PIPBOY_STATION);
        e.mem.set_u32(station.wrapping_add(0xc), start);
        typed_call!(FAMILY, 0x0083_2490, fn_00832490(e, state(e), 0));
    }
    typed_call!(FAMILY, 0x0083_2440, fn_00832440(e, state(e), 1));
    e.set_global(LOST_PIPBOY_STATION, 0u32);
    true
}

// Typed from 00832420
/// Whether flag `0x100` of `iStationFlags` is set.
pub fn fn_00832420(e: &mut Engine, this: Ptr) -> bool {
    station_flag(e, this.addr(), 0x100)
}

// Typed from 00832440
/// Sets (`on`) or clears flag 1 of `iStationFlags`.
pub fn fn_00832440(e: &mut Engine, this: Ptr, on: u8) {
    set_station_flag(e, this.addr(), 1, on);
}

// Typed from 00832490
/// Sets (`on`) or clears flag `0x100` of `iStationFlags` (`thiscall`, `RET 4`).
pub fn fn_00832490(e: &mut Engine, this: Ptr, on: u8) {
    set_station_flag(e, this.addr(), 0x100, on);
}

// Typed from 008324e0
/// `FalloutRadio::PipboyRadioEnable` (engine map; `cdecl`, one byte): false
/// while shutting down. On: unless the byte at `011dd437` is set, the media
/// is closed, `008325a0` gets 1, media 7 plays and `008304c0` runs. Off:
/// playing media is closed, both Pip-Boy sound handles stopped and released
/// and the current station cleared. The byte is stored at `011dd434` and
/// answered.
pub fn fallout_radio_pipboy_radio_enable(e: &mut Engine, on: u32) -> u8 {
    if shutting_down(e) {
        return 0;
    }
    let on = low_byte(on);
    if on != 0 {
        if e.global::<u8>(PIPBOY_STATE_BYTE) == 0 {
            typed_call!(
                FAMILY,
                0x0083_04a0,
                super::media::fallout_audio_media_media_close(e)
            );
            typed_call!(FAMILY, 0x0083_25a0, fn_008325a0(e, 1));
            typed_call!(
                FAMILY,
                0x0083_00c0,
                super::media::fn_008300c0(e, 7, Ptr::new(0), 0x3e8, 0, 0, 0.0f32, 0)
            );
            typed_call!(FAMILY, 0x0083_04c0, super::media::fn_008304c0(e));
        }
    } else {
        if typed_call!(FAMILY, 0x0083_0ad0, super::media::fn_00830ad0(e)) {
            typed_call!(
                FAMILY,
                0x0083_04a0,
                super::media::fallout_audio_media_media_close(e)
            );
            typed_call!(FAMILY, 0x0083_25a0, fn_008325a0(e, 0));
        }
        stop_and_release(e, PIPBOY_HANDLE_5BC);
        e.set_global(CURRENT_PIPBOY_STATION, 0u32);
        stop_and_release(e, PIPBOY_HANDLE_638);
    }
    e.set_global(PIPBOY_RADIO_ON, on);
    e.global::<u8>(PIPBOY_RADIO_ON)
}

// Typed from 008325a0
/// Unnamed in the engine map (`cdecl`, one word): stores its low byte at `011dd313`.
pub fn fn_008325a0(e: &mut Engine, value: u8) {
    e.set_global(MEDIA_HOLD_BYTE, value);
}

// Typed from 008325b0
/// Turns a radio reference on or off (cdecl). Nothing while shutting down,
/// when its receiver already is in the wanted state, or when the reference
/// is not a talking activator (`0x15`) with a radio station. On: finds or
/// creates the station, creates the receiver when there is none (added to
/// the receiver list), marks it playing and just started, adds it to the
/// station's users, sets the station's flag 1 and, with flag `0x100`,
/// restarts its item in 50 ms. Off: stops and releases both handles, marks
/// it not playing and clears the inactive receivers.
pub fn fn_008325b0(e: &mut Engine, radio: u32, on: u8) {
    if shutting_down(e) {
        return;
    }
    let receiver = typed_call!(
        FAMILY,
        0x0083_2930,
        fallout_radio_get_active_receiver(e, radio)
    );
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), receiver);
        let mut added = false;
        if receiver != 0 {
            let playing = e.mem.u8(receiver + RECEIVER_SHOULD_PLAY);
            if (on != 0 && playing != 0) || (on == 0 && playing == 0) {
                return;
            }
        }
        let mut station = 0u32;
        if radio != 0 {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, radio));
            if u32::from(typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
            )) == 0x15
            {
                let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, radio));
                station = typed_call!(
                    crate::forms::FAMILY,
                    0x004f_d3c0,
                    crate::forms::fields::read_u32_at_84(e, crate::word_as(base))
                );
            }
        }
        if station == 0 {
            return;
        }
        let mut entry = typed_call!(FAMILY, 0x0083_2830, fn_00832830(e, station));
        if on != 0 {
            if entry == 0 {
                entry = typed_call!(FAMILY, 0x0083_2cb0, fn_00832cb0(e, radio, 0));
                if entry == 0 {
                    return;
                }
            }
            if e.mem.u32(slot.addr()) == 0 {
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, 0x20u32)
                )
                .addr();
                let created = if block != 0 {
                    typed_call!(FAMILY, 0x0083_27d0, fn_008327d0(e, Ptr::new(block))).addr()
                } else {
                    0
                };
                e.mem.set_u32(slot.addr(), created);
                added = true;
            }
            let at = e.mem.u32(slot.addr());
            e.mem.set_u32(at + RECEIVER_RADIO, radio);
            e.mem.set_u8(at + RECEIVER_SHOULD_PLAY, 1);
            e.mem.set_u8(at + RECEIVER_JUST_STARTED, 1);
            e.mem.set_u8(at + RECEIVER_IS_ACTOR, 0);
            if added {
                crate::forms::unplaced_a_005::prepend(e, RECEIVER_LIST, slot);
            }
            crate::forms::unplaced_a_005::prepend(e, entry + STATION_USERS, slot);
            let state = Ptr::new(entry + STATION_STATE);
            typed_call!(FAMILY, 0x0083_2440, fn_00832440(e, state, 1));
            if typed_call!(FAMILY, 0x0083_2420, fn_00832420(e, state)) {
                let now = super::media::audio_clock(e);
                e.mem.set_u32(
                    entry + STATION_STATE + STATE_ITEM_START,
                    now.wrapping_add(0x32),
                );
                typed_call!(FAMILY, 0x0083_2490, fn_00832490(e, state, 0));
            }
        } else if receiver != 0 {
            stop_and_release(e, receiver + 4);
            stop_and_release(e, receiver + 0x10);
            e.mem.set_u8(receiver + RECEIVER_SHOULD_PLAY, 0);
            typed_call!(
                FAMILY,
                0x0083_29a0,
                fallout_radio_clear_inactive_receivers(e, 0)
            );
        }
    });
}

// Typed from 008327d0
/// The `FORadioReceiver` constructor: constructs the sound handle (+4) and
/// the static handle (+0x10). Returns `this`.
pub fn fn_008327d0(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(this.addr() + 4))
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(this.addr() + 0x10))
    );
    this
}

// Typed from 00832830
pub fn fn_00832830(e: &mut Engine, form: u32) -> u32 {
    let mut best = 0u32;
    let mut best_word = 0i32;
    if shutting_down(e) {
        return 0;
    }
    let mut node = STATION_LIST;
    while node != 0 && !is_empty(e, node) {
        let station = item_of(e, node);
        let reference = e.mem.u32(station);
        if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference)) == form {
            let take = best == 0 || {
                let best_reference = e.mem.u32(best);
                let replaces = typed_call!(
                    leaf::FAMILY,
                    0x0044_0da0,
                    leaf::form_flag_800(e, best_reference)
                ) && {
                    let station = item_of(e, node);
                    let reference = e.mem.u32(station);
                    !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, reference))
                };
                replaces
                    || (best_word == 0 && {
                        let station = item_of(e, node);
                        let reference = e.mem.u32(station);
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0056_b210,
                            crate::cell_refs::refr_members::radio_data_4(
                                e,
                                crate::word_as(reference)
                            )
                        ) != 0
                    })
                    || (best_word != 1 && {
                        let station = item_of(e, node);
                        let reference = e.mem.u32(station);
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0056_b210,
                            crate::cell_refs::refr_members::radio_data_4(
                                e,
                                crate::word_as(reference)
                            )
                        ) == 1
                    })
            };
            if take {
                best = item_of(e, node);
                let reference = e.mem.u32(best);
                best_word = engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_b210,
                    crate::cell_refs::refr_members::radio_data_4(e, crate::word_as(reference))
                ))
                .i32();
            }
        }
        node = next_of(e, node);
    }
    best
}

// Typed from 00832930
pub fn fallout_radio_get_active_receiver(e: &mut Engine, radio: u32) -> u32 {
    let mut found = 0u32;
    let mut done = false;
    let mut node = RECEIVER_LIST;
    while node != 0 && !is_empty(e, node) && !done {
        let receiver = item_of(e, node);
        if radio == e.mem.u32(receiver) {
            found = item_of(e, node);
            done = true;
        }
        node = next_of(e, node);
    }
    found
}

// Typed from 008329a0
pub fn fallout_radio_clear_inactive_receivers(e: &mut Engine, force: u8) {
    e.with_stack(4, |e, slot| {
        let mut node = RECEIVER_LIST;
        while node != 0 && !is_empty(e, node) {
            let receiver = item_of(e, node);
            let playing = e.mem.u8(receiver.wrapping_add(0x1c));
            if playing != 0 && force == 0 {
                node = next_of(e, node);
                continue;
            }
            let receiver = item_of(e, node);
            e.mem.set_u32(slot.addr(), receiver);
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(RECEIVER_LIST),
                    crate::word_as(item)
                )
            );
            node = RECEIVER_LIST;
            let mut station_node = STATION_LIST;
            while station_node != 0 && !is_empty(e, station_node) {
                let station = item_of(e, station_node);
                if station != 0 {
                    while engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x005f_65d0,
                        crate::forms::record_values::get_offset(
                            e,
                            crate::word_as(station + STATION_USERS),
                            crate::word_as(slot)
                        )
                    ))
                    .bool()
                    {
                        let receiver = e.mem.u32(slot.addr());
                        stop_and_release(e, receiver.wrapping_add(4));
                        engine_core::typed_call!(
                            crate::ai::FAMILY,
                            0x0090_5330,
                            crate::ai::combat_behavior::remove_list_item_by_pointer(
                                e,
                                crate::word_as(station + STATION_USERS),
                                crate::word_as(slot)
                            )
                        );
                    }
                }
                station_node = next_of(e, station_node);
            }
            let receiver = e.mem.u32(slot.addr());
            if receiver != 0 {
                typed_call!(FAMILY, 0x0083_2190, fn_00832190(e, Ptr::new(receiver), 1));
            }
        }
    });
}

// Typed from 00832ad0
/// `FalloutRadio::Update` (Xbox PDB, cdecl): decides whether the stations
/// get a full update (the update interval setting passed and no loading
/// menu; the player's check once, the first time it passes; or `force`),
/// applies the queued state flags (1 or 2) to the radio state, clears the
/// inactive receivers, looks up the sound `0107ce14` once, updates the
/// stations, clears the inactive receivers again and clears the radio
/// state. Answers true.
pub fn fallout_radio_update(e: &mut Engine, force: u8) -> bool {
    let mut full = false;
    if e.global::<u32>(LAST_UPDATE) == 0 {
        let now = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(TIMER))
        );
        e.set_global(LAST_UPDATE, now);
    }
    let elapsed = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(TIMER))
    )
    .wrapping_sub(e.global::<u32>(LAST_UPDATE));
    let interval = e
        .call(SETTING_VALUE_ADDRESS, &args![UPDATE_INTERVAL_SETTING])
        .u32();
    if elapsed > e.mem.u32(interval)
        && !(typed_call!(
            crate::interface::FAMILY,
            0x0070_5e80,
            crate::interface::interface_cpp_p2::interface_get_loading_menu_visible(e)
        ) != 0)
    {
        full = true;
        let now = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(TIMER))
        );
        e.set_global(LAST_UPDATE, now);
    }
    let player = e.global::<u32>(PLAYER);
    if player != 0
        && typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        ) != 0
    {
        let player = e.global::<u32>(PLAYER);
        let object = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        );
        if typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(object))
        ) {
            full = e.global::<u8>(PLAYER_CHECK_SEEN) == 0;
            e.set_global(PLAYER_CHECK_SEEN, 1u8);
        }
    }
    if force != 0 {
        full = true;
    }
    let queued = e.global::<u32>(QUEUED_STATE);
    if queued & 1 != 0 {
        let state = e.global::<u32>(RADIO_STATE) & !2;
        e.set_global(RADIO_STATE, state | 1);
    } else if queued & 2 != 0 {
        let state = e.global::<u32>(RADIO_STATE) & !1;
        e.set_global(RADIO_STATE, state | 2);
    }
    e.set_global(QUEUED_STATE, 0u32);
    typed_call!(
        FAMILY,
        0x0083_29a0,
        fallout_radio_clear_inactive_receivers(e, 0)
    );
    if e.global::<u32>(ATTENUATION_SOUND) == 0 {
        let handler = e.global::<u32>(DATA_HANDLER);
        let sound = e
            .call(GET_SOUND, &args![handler, ATTENUATION_SOUND_ID])
            .u32();
        e.set_global(ATTENUATION_SOUND, sound);
    }
    typed_call!(
        FAMILY,
        0x0083_3d00,
        fallout_radio_update_stations(e, u8::from(full))
    );
    typed_call!(
        FAMILY,
        0x0083_29a0,
        fallout_radio_clear_inactive_receivers(e, 0)
    );
    e.set_global(RADIO_STATE, 0u32);
    true
}

// Typed from 00832c40
/// Unnamed in the engine map (`cdecl`, no words): queued radio state bit 1
/// cleared and bit 0 set (two writes), then the current Pip-Boy station,
/// when there is one, updated (`00834260`).
pub fn fn_00832c40(e: &mut Engine) {
    let state = e.global::<u32>(QUEUED_STATE) & 0xffff_fffd;
    e.set_global(QUEUED_STATE, state);
    let state = e.global::<u32>(QUEUED_STATE) | 1;
    e.set_global(QUEUED_STATE, state);
    if e.global::<u32>(CURRENT_PIPBOY_STATION) != 0 {
        let station = e.global::<u32>(CURRENT_PIPBOY_STATION);
        typed_call!(FAMILY, 0x0083_4260, fn_00834260(e, station));
    }
}

// Typed from 00832c80
/// Unnamed in the engine map (`cdecl`, no words): queued radio state bit 0
/// cleared and bit 1 set (two writes).
pub fn fn_00832c80(e: &mut Engine) {
    let state = e.global::<u32>(QUEUED_STATE) & 0xffff_fffe;
    e.set_global(QUEUED_STATE, state);
    let state = e.global::<u32>(QUEUED_STATE) | 2;
    e.set_global(QUEUED_STATE, state);
}

// Typed from 00832cb0
pub fn fn_00832cb0(e: &mut Engine, reference: u32, other: u32) -> u32 {
    if reference == 0 {
        return 0;
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x24u32)
    )
    .addr();
    let entry = if block != 0 {
        typed_call!(FAMILY, 0x0083_3150, fn_00833150(e, Ptr::new(block))).addr()
    } else {
        0
    };
    let mut radio_kind = false;
    for kind in [0x15u32, 0x2a, 0x2b, 0x2c, 0x2d] {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        if u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
        )) == kind
        {
            radio_kind = true;
            break;
        }
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    let talker_kind = u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
    )) == 0x16;
    let delete_entry = |e: &mut Engine| {
        if entry != 0 {
            typed_call!(FAMILY, 0x0083_2160, fn_00832160(e, Ptr::new(entry), 1));
        }
    };
    let mut station = 0u32;
    if radio_kind && !e.vcall(reference, 0x100, &args![]).bool() {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        let form = typed_call!(
            crate::forms::FAMILY,
            0x004f_d3c0,
            crate::forms::fields::read_u32_at_84(e, crate::word_as(base))
        );
        if form == 0 {
            delete_entry(e);
            return 0;
        }
        station = typed_call!(FAMILY, 0x0083_56e0, fn_008356e0(e, form, reference));
        if station == 0 {
            delete_entry(e);
            return 0;
        }
    } else if radio_kind && e.vcall(reference, 0x100, &args![]).bool() && other != 0 {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, other));
        if form == 0 {
            delete_entry(e);
            return 0;
        }
        station = typed_call!(FAMILY, 0x0083_56e0, fn_008356e0(e, form, reference));
        if station == 0 {
            delete_entry(e);
            return 0;
        }
    } else if talker_kind {
        station = reference;
    }
    if station == 0 {
        delete_entry(e);
        return 0;
    }
    e.mem.set_u32(entry, station);
    let state = entry + STATION_STATE;
    e.mem.set_u32(state + STATE_CONVO, 0);
    e.mem.set_u32(state + STATE_NEXT_CONVO, 0);
    let now = super::media::audio_clock(e);
    let back = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::ai::FAMILY,
        0x0094_4460,
        crate::ai::operations::playercharacter_query_in_order(
            e,
            crate::word_as(0u32),
            crate::word_as(0x7530u32)
        )
    ))
    .u32();
    e.mem
        .set_u32(state + STATE_ITEM_START, now.wrapping_sub(back));
    e.mem.set_u32(state + STATE_ITEM_DURATION, 1);
    let form = typed_call!(
        leaf::FAMILY,
        0x007a_f430,
        leaf::word_at_20(e, e.mem.u32(entry))
    );
    let flag = e.vcall(form, 0xb4, &args![]).u8();
    typed_call!(FAMILY, 0x0083_3100, fn_00833100(e, Ptr::new(state), flag));
    let same = u8::from(typed_call!(
        FAMILY,
        0x0083_3040,
        fn_00833040(e, Ptr::new(state))
    ));
    typed_call!(FAMILY, 0x0083_30b0, fn_008330b0(e, Ptr::new(state), same));
    typed_call!(FAMILY, 0x0083_3060, fn_00833060(e, Ptr::new(state), 1));
    e.mem.set_u8(state + STATE_POWER, 100);
    e.mem.set_u8(state + STATE_TARGET_POWER, 100);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), entry);
        crate::forms::unplaced_a_005::prepend(e, STATION_LIST, slot);
    });
    entry
}

// Typed from 00833040
/// Whether flag `0x20` of `iStationFlags` is set.
pub fn fn_00833040(e: &mut Engine, this: Ptr) -> bool {
    station_flag(e, this.addr(), 0x20)
}

// Typed from 00833060
/// Sets (`on`) or clears flag 2 of `iStationFlags`.
pub fn fn_00833060(e: &mut Engine, this: Ptr, on: u8) {
    set_station_flag(e, this.addr(), 2, on);
}

// Typed from 008330b0
/// Sets (`on`) or clears flag `0x10` of `iStationFlags`.
pub fn fn_008330b0(e: &mut Engine, this: Ptr, on: u8) {
    set_station_flag(e, this.addr(), 0x10, on);
}

// Typed from 00833100
/// Sets (`on`) or clears flag `0x20` of `iStationFlags`.
pub fn fn_00833100(e: &mut Engine, this: Ptr, on: u8) {
    set_station_flag(e, this.addr(), 0x20, on);
}

// Typed from 00833150
pub fn fn_00833150(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x0083_3170,
        fn_00833170(e, Ptr::new(this.addr() + STATION_STATE))
    );
    this
}

// Typed from 00833170
pub fn fn_00833170(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this.addr() + STATE_USERS))
    );
    e.mem.set_u32(this.addr() + STATE_CONVO, 0);
    e.mem.set_u32(this.addr() + STATE_NEXT_CONVO, 0);
    e.mem.set_u32(this.addr() + STATE_ITEM_START, 0);
    e.mem.set_u32(this.addr() + STATE_ITEM_DURATION, 0);
    e.mem.set_u32(this.addr() + STATE_FLAGS, 0);
    this
}

/// The volume of a power byte, `power / 100.0` as `float`, at the running thread's precision.
fn power_volume(e: &Engine, power: u8) -> u32 {
    let value = x87_div(f64::from(power), e.global::<f64>(HUNDRED_DOUBLE));
    X87Ext::load64(value).store32()
}

/// The static's volume: `004dd150((100 - power) / 100, exponent)`, at the running thread's
/// precision.
fn static_volume(e: &mut Engine, power: u8) -> u32 {
    let exponent = x87_quiet_bits(e.global::<u32>(VOLUME_EXPONENT));
    let lost = 100i32 - i32::from(power);
    let base = X87Ext::load64(x87_div(f64::from(lost), e.global::<f64>(HUNDRED_DOUBLE))).store32();
    let value = e
        .call(VOLUME_CURVE, &args![x87_quiet_bits(base), exponent])
        .f64();
    X87Ext::load64(value).store32()
}

/// The `full` update's station power, from the range values, at the running thread's precision.
fn update_stations_power<R: Real>(
    e: &mut Engine,
    station: u32,
    range: u32,
    station_range: u32,
    falloff: &mut u32,
) -> u8 {
    let strength = f64::from(typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_b1d0,
        crate::cell_refs::refr_members::radio_data_8(e, crate::word_as(e.mem.u32(station)))
    ));
    if strength != e.global::<f64>(ZERO_DOUBLE) {
        let strength = f64::from(typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_b1d0,
            crate::cell_refs::refr_members::radio_data_8(e, crate::word_as(e.mem.u32(station)))
        ));
        let scaled = R::narrow(strength / e.global::<f64>(HUNDRED_DOUBLE)).wide();
        *falloff = (R::ONE - R::narrow(scaled)).store();
    }
    let mut power = 100u8;
    let zero = e.global::<f64>(ZERO_DOUBLE);
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_b210,
        crate::cell_refs::refr_members::radio_data_4(e, crate::word_as(e.mem.u32(station)))
    ) == 0
        && R::load(station_range).wide() > zero
        && R::load(range).wide() > zero
    {
        let ratio = (R::load(range) / R::load(station_range)).store();
        // FCOMPP; TEST AH,5; JP: only when the falloff is below the ratio.
        if R::load(*falloff).wide() < R::load(ratio).wide() {
            let over = R::load(ratio) - R::load(*falloff);
            let span = R::ONE - R::load(*falloff);
            let lost = (over / span) * R::narrow(e.global::<f64>(HUNDRED_DOUBLE));
            let lost = engine_core::x87::fistp_chop(lost.wide());
            power = 100u8.wrapping_sub(lost.to_le_bytes()[0]);
        }
    }
    power
}

/// The low 8 bits of a word.
#[allow(clippy::cast_possible_truncation)]
fn low_byte(word: u32) -> u8 {
    word as u8
}

/// The current Pip-Boy station's state (`011dd42c` read again, plus 4).
fn pipboy_state(e: &Engine) -> Ptr {
    Ptr::new(
        e.global::<u32>(CURRENT_PIPBOY_STATION)
            .wrapping_add(STATION_STATE),
    )
}

/// The current Pip-Boy station (`011dd42c`).
fn pipboy_station(e: &Engine) -> u32 {
    e.global::<u32>(CURRENT_PIPBOY_STATION)
}

/// The current response of `item` (`0083c820`).
fn current_response(e: &mut Engine, item: u32) -> u32 {
    typed_call!(
        crate::interface::FAMILY,
        0x0083_c820,
        crate::interface::dialogue_item::dialogue_item_get_current_response(
            e,
            crate::word_as(item)
        )
    )
}

/// Media 7 restarted for the Pip-Boy.
fn restart_media(e: &mut Engine) {
    typed_call!(
        FAMILY,
        0x0083_04a0,
        super::media::fallout_audio_media_media_close(e)
    );
    typed_call!(FAMILY, 0x0083_25a0, fn_008325a0(e, 1));
    typed_call!(
        FAMILY,
        0x0083_00c0,
        super::media::fn_008300c0(e, 7, Ptr::new(0), 0x3e8, 0, 0, 0.0f32, 0)
    );
    typed_call!(FAMILY, 0x0083_04c0, super::media::fn_008304c0(e));
}

/// The Pip-Boy's voice handle given the volume: the strength times the double
/// `0101ffa0` in dialogue (`00833cf0`), else the audio's volume times the strength, at the
/// running thread's precision.
fn set_voice_volume(e: &mut Engine, strength: u32) {
    let volume = if typed_call!(FAMILY, 0x0083_3cf0, fn_00833cf0(e)) != 0 {
        let factor = f64::from_bits(e.mem.u64(DIALOGUE_VOLUME_FACTOR));
        X87Ext::load64(x87_mul(x87_load32(strength), factor)).store32()
    } else {
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let volume = f64::from(typed_call!(
            crate::audio::FAMILY,
            0x00ad_7ae0,
            crate::audio::bsaudio::bs_audio_get_radio_volume(e, crate::word_as(audio))
        ));
        X87Ext::load64(x87_mul(volume, x87_m32(strength))).store32()
    };
    e.call(
        SOUND_SET_VOLUME,
        &args![PIPBOY_HANDLE_5BC, x87_quiet_bits(volume)],
    );
}

/// A sound by name into the handle at `handle`.
fn load_named_sound(e: &mut Engine, handle: u32, name: u32, flags: u32) {
    e.with_stack(0xc, |e, temporary| {
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let found = typed_call!(
            crate::audio::FAMILY,
            0x00ad_7550,
            crate::audio::bsaudio::bs_audio_get_sound_handle_by_name(
                e,
                crate::word_as(audio),
                crate::word_as(temporary),
                crate::word_as(name),
                crate::word_as(flags)
            )
        )
        .addr();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(handle),
                crate::word_as(found)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
        );
    });
}

/// A sound by file into the voice handle (flags `0x100101` and the form).
fn load_voice_file(e: &mut Engine, file: u32, form: u32) {
    e.with_stack(0xc, |e, temporary| {
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let found = e
            .call(
                AUDIO_SOUND_BY_FILE,
                &args![audio, temporary, file, 0x0010_0101u32, form],
            )
            .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(PIPBOY_HANDLE_5BC),
                crate::word_as(found)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
        );
    });
}

// Typed from 008331c0
/// `FalloutRadio::PipboyUpdate` (engine map; `cdecl`, one byte: force).
/// The strength is the current station's power over 100 (0 without a
/// station). A station that lost its signal (flag 4) plays
/// `"UIRadioSignalLost"`, becomes the lost station, turns the Pip-Boy radio
/// off, stops the static and shows the setting `011d25f8`'s message with
/// the station's name, and nothing else happens. Below full power the
/// static gets the curve volume of the missing power; at full power a valid
/// static stops. A station with no duration takes the voice's. With a
/// conversation, unless media 7 or the voice is playing (and not `force`):
/// the current item's response: a response with a form plays as news, a
/// response with a long enough text whose list passes `00700270`, or whose
/// sound file has `".wav"`, plays as music through the voice handle (a
/// subtitle when the voice is not valid), and news plays as media 7 from
/// the sound folder and the file. Without one, a station without flags
/// `0x20`, `0x80` and `0x10` and with the voice not playing plays the
/// static through the voice handle. The voice gets the volume unless music
/// started it.
pub fn fallout_radio_pipboy_update(e: &mut Engine, force: u32) {
    let force = low_byte(force);
    e.with_stack(0x1e0, |e, frame| {
        // The frame is EBP - 0x1e0.
        let f = frame.addr();
        let at = |offset: u32| f + 0x1e0 - offset;
        let strength = if pipboy_station(e) != 0 {
            let power = low_byte(typed_call!(
                FAMILY,
                0x0083_3c20,
                fn_00833c20(e, pipboy_state(e))
            ));
            power_volume(e, power)
        } else {
            0.0f32.to_bits()
        };
        let mut volume_set = false;
        if pipboy_station(e) != 0
            && typed_call!(FAMILY, 0x0083_3bc0, fn_00833bc0(e, pipboy_state(e)))
        {
            let message = at(0x1c);
            let temporary = at(0x28);
            typed_call!(
                crate::magic::FAMILY,
                0x0040_37b0,
                crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(message))
            );
            let audio = typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            );
            typed_call!(
                crate::audio::FAMILY,
                0x00ad_7550,
                crate::audio::bsaudio::bs_audio_get_sound_handle_by_name(
                    e,
                    crate::word_as(audio),
                    crate::word_as(temporary),
                    crate::word_as(SOUND_SIGNAL_LOST),
                    0x0010_0121u32
                )
            );
            engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8830, crate::bs_audio::handle::play(e,crate::word_as(temporary),crate::word_as(0u32)));
            let station = pipboy_station(e);
            let reference = e.mem.u32(station);
            let name = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_d520, crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(reference)));
            let format = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(SETTING_SIGNAL_LOST))
            );
            engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![message, format, name]); words message, format, name);
            let station = pipboy_station(e);
            e.set_global(LOST_PIPBOY_STATION, station);
            typed_call!(FAMILY, 0x0083_24e0, fallout_radio_pipboy_radio_enable(e, 0));
            stop_and_release(e, PIPBOY_HANDLE_638);
            let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, message));
            let hud = e.global::<u32>(HUD);
            let time = x87_quiet_bits(e.global::<u32>(MESSAGE_TIME));
            engine_core::typed_call!(crate::interface::FAMILY, 0x0077_5380, crate::interface::hud_main_menu::fn_00775380(e, crate::word_as(hud), crate::word_as(text), crate::word_as(0u32), crate::word_as(DISCOVERY_TEXT), crate::word_as(0u32), crate::word_as(time), crate::word_as(0u32)));
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0040_37d0,
                crate::magic::lifecycle::destruct(e, crate::word_as(message))
            );
            return;
        }
        if pipboy_station(e) != 0
            && (typed_call!(FAMILY, 0x0083_3c20, fn_00833c20(e, pipboy_state(e))) & 0xff) < 100
        {
            if engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8ce0, crate::bs_audio::handle::is_valid(e,crate::word_as(PIPBOY_HANDLE_638)); registers PIPBOY_HANDLE_638).u32() & 0xff == 0 {
                stop_and_release(e, PIPBOY_HANDLE_638);
                load_named_sound(e, PIPBOY_HANDLE_638, STATIC_SOUND, 0x0010_0031);
                engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8830, crate::bs_audio::handle::play(e,crate::word_as(PIPBOY_HANDLE_638),crate::word_as(0u32)));
            }
            let power = low_byte(typed_call!(
                FAMILY,
                0x0083_3c20,
                fn_00833c20(e, pipboy_state(e))
            ));
            let volume = static_volume(e, power);
            e.call(
                SOUND_SET_VOLUME,
                &args![PIPBOY_HANDLE_638, x87_quiet_bits(volume)],
            );
        } else if pipboy_station(e) != 0
            && typed_call!(FAMILY, 0x0083_3c20, fn_00833c20(e, pipboy_state(e))) & 0xff == 100
            && engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8ce0, crate::bs_audio::handle::is_valid(e,crate::word_as(PIPBOY_HANDLE_638)); registers PIPBOY_HANDLE_638).u32() & 0xff != 0
        {
            stop_and_release(e, PIPBOY_HANDLE_638);
        }
        if pipboy_station(e) != 0
            && e.mem.u32(pipboy_station(e) + 0x10) as i32 <= 0
            && engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8ce0, crate::bs_audio::handle::is_valid(e,crate::word_as(PIPBOY_HANDLE_5BC)); registers PIPBOY_HANDLE_5BC).u32() & 0xff != 0
            && engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8b30, crate::bs_audio::handle::get_duration(e,crate::word_as(PIPBOY_HANDLE_5BC)); registers PIPBOY_HANDLE_5BC).u32() != 0
        {
            let duration = engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8b30, crate::bs_audio::handle::get_duration(e,crate::word_as(PIPBOY_HANDLE_5BC)); registers PIPBOY_HANDLE_5BC).u32();
            let station = pipboy_station(e);
            e.mem.set_u32(station + 0x10, duration);
        }
        let talking = pipboy_station(e) != 0
            && e.mem.u32(pipboy_station(e) + 4) != 0
            && ((!typed_call!(
                FAMILY,
                0x0083_0750,
                super::media::fallout_audio_media_media_is_playing(e, 7, true)
            ) && engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8ce0, crate::bs_audio::handle::is_valid(e,crate::word_as(PIPBOY_HANDLE_5BC)); registers PIPBOY_HANDLE_5BC).u32() & 0xff == 0)
                || force != 0);
        if talking {
            let conversation = e.mem.u32(pipboy_station(e) + 4);
            let item = current_response(e, conversation);
            if item == 0 {
                return;
            }
            let mut news = false;
            let mut music = false;
            if current_response(e, item) == 0 {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0083_c7b0,
                    crate::interface::dialogue_item::dialogue_item_first_response(
                        e,
                        crate::word_as(item)
                    )
                );
            }
            let response = current_response(e, item);
            let with_form = response != 0 && {
                let response = current_response(e, item);
                typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response)) != 0
            };
            if with_form && typed_call!(FAMILY, 0x0083_3ce0, fn_00833ce0(e)) == 0 {
                news = true;
                if pipboy_station(e) != 0 {
                    typed_call!(FAMILY, 0x0083_3c40, fn_00833c40(e, pipboy_state(e), 1));
                }
            } else if pipboy_station(e) != 0 {
                typed_call!(FAMILY, 0x0083_3c40, fn_00833c40(e, pipboy_state(e), 0));
            }
            let has_text = current_response(e, item) != 0 && {
                let response = current_response(e, item);
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, response));
                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot)) != 0
            };
            if has_text {
                let response = current_response(e, item);
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, response));
                let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
                let length = typed_call!(
                    crate::forms::FAMILY,
                    0x0044_a670,
                    crate::forms::debug_string::text_length(e, crate::word_as(text))
                );
                music = length > 2 && {
                    let response = current_response(e, item);
                    let list = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0046_0140,
                        crate::dispatch::refs::at_10(e, crate::word_as(response))
                    )
                    .addr();
                    u32::from(typed_call!(
                        crate::interface::FAMILY,
                        0x0070_0270,
                        crate::interface::interface_ranges::fn_00700270(
                            e,
                            crate::word_as(list),
                            0u32
                        )
                    )) & 0xff
                        != 0
                };
                if !music {
                    let response = current_response(e, item);
                    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response)) != 0 {
                        let response = current_response(e, item);
                        let form =
                            typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response));
                        let file = typed_call!(
                            crate::dispatch::FAMILY,
                            0x0051_1840,
                            crate::dispatch::forward::forward_to_member_get_location_name(
                                e,
                                crate::word_as(form)
                            )
                        );
                        if (engine_core::typed_call!(
                            crate::crt::FAMILY,
                            0x00ec_7750,
                            crate::crt::unplaced_b_g5::strstr(
                                e,
                                crate::word_as(file),
                                crate::word_as(TEXT_WAV)
                            )
                        ))
                        .addr()
                            != 0
                        {
                            music = true;
                        }
                    }
                }
            }
            let _elapsed =
                super::media::audio_clock(e).wrapping_sub(e.mem.u32(pipboy_station(e) + 0xc));
            if music {
                let response = current_response(e, item);
                let has_form =
                    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response)) != 0;
                stop_and_release(e, PIPBOY_HANDLE_5BC);
                if has_form {
                    let response = current_response(e, item);
                    let form =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response));
                    let response = current_response(e, item);
                    let form_again =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response));
                    let file = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0051_1840,
                        crate::dispatch::forward::forward_to_member_get_location_name(
                            e,
                            crate::word_as(form_again)
                        )
                    );
                    load_voice_file(e, file, form);
                } else {
                    let response = current_response(e, item);
                    let list = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0046_0140,
                        crate::dispatch::refs::at_10(e, crate::word_as(response))
                    )
                    .addr();
                    let file = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
                    load_voice_file(e, file, 0);
                }
                let station = pipboy_station(e);
                engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8e60, crate::bs_audio::handle::set_completion_callback(e,crate::word_as(PIPBOY_HANDLE_5BC),crate::word_as(COMPLETION_CALLBACK),crate::word_as(station)));
                let start = e.mem.u32(pipboy_station(e) + 0xc);
                engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8fd0, crate::bs_audio::handle::set_synch_start_time(e,crate::word_as(PIPBOY_HANDLE_5BC),crate::word_as(start)));
                set_voice_volume(e, strength);
                volume_set = true;
                engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8830, crate::bs_audio::handle::play(e,crate::word_as(PIPBOY_HANDLE_5BC),crate::word_as(0u32)));
                if engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8ce0, crate::bs_audio::handle::is_valid(e,crate::word_as(PIPBOY_HANDLE_5BC)); registers PIPBOY_HANDLE_5BC).u32() & 0xff == 0 {
                    show_subtitle(e, item, at(0x184));
                }
            }
            if news && typed_call!(FAMILY, 0x0083_3ce0, fn_00833ce0(e)) == 0 {
                let buffer = at(0x154);
                let path = at(0x15c);
                let response = current_response(e, item);
                let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response));
                let file = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0051_1840,
                    crate::dispatch::forward::forward_to_member_get_location_name(
                        e,
                        crate::word_as(form)
                    )
                );
                e.call(
                    FORMAT_BOUNDED,
                    &args![buffer, 0x104u32, TEXT_TWO_STRINGS, TEXT_SOUND_PATH, file],
                );
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_c0e0,
                    crate::magic::lifecycle::construct(
                        e,
                        crate::word_as(path),
                        crate::word_as(buffer)
                    )
                );
                let start = e.mem.u32(pipboy_station(e) + 0xc);
                typed_call!(
                    FAMILY,
                    0x0083_00c0,
                    super::media::fn_008300c0(e, 7, Ptr::new(buffer), 0x1f4, 0, 1, 0.0f32, start)
                );
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(SAVED_STRING),
                        0x104u32,
                        crate::word_as(buffer)
                    )
                );
                typed_call!(FAMILY, 0x0083_3c40, fn_00833c40(e, pipboy_state(e), 1));
                if e.mem.u32(pipboy_station(e) + 0x10) as i32 <= 0
                    && typed_call!(FAMILY, 0x0083_08c0, super::media::fn_008308c0(e, 7)) != 0
                {
                    let duration =
                        typed_call!(FAMILY, 0x0083_08c0, super::media::fn_008308c0(e, 7));
                    let station = pipboy_station(e);
                    e.mem.set_u32(station + 0x10, duration);
                }
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37d0,
                    crate::magic::lifecycle::destruct(e, crate::word_as(path))
                );
            } else {
                typed_call!(FAMILY, 0x0083_3c40, fn_00833c40(e, pipboy_state(e), 0));
            }
            if !news && !music {
                let station = pipboy_station(e);
                e.mem.set_u32(station + 0x10, 1);
            }
        } else if !typed_call!(FAMILY, 0x0083_3040, fn_00833040(e, pipboy_state(e)))
            && !typed_call!(FAMILY, 0x0083_3c00, fn_00833c00(e, pipboy_state(e)))
            && !typed_call!(FAMILY, 0x0083_3be0, fn_00833be0(e, pipboy_state(e)))
            && engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8930, crate::bs_audio::handle::is_playing(e,crate::word_as(PIPBOY_HANDLE_5BC)); registers PIPBOY_HANDLE_5BC).u32() & 0xff == 0
        {
            stop_and_release(e, PIPBOY_HANDLE_5BC);
            load_named_sound(e, PIPBOY_HANDLE_5BC, STATIC_SOUND, 0x0010_0031);
            e.call(SOUND_SET_FLAG, &args![PIPBOY_HANDLE_5BC, 1u32]);
            engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8830, crate::bs_audio::handle::play(e,crate::word_as(PIPBOY_HANDLE_5BC),crate::word_as(0u32)));
            typed_call!(FAMILY, 0x0083_3c90, fn_00833c90(e, pipboy_state(e), 1));
            typed_call!(FAMILY, 0x0083_3c40, fn_00833c40(e, pipboy_state(e), 0));
        }
        if !volume_set {
            set_voice_volume(e, strength);
        }
    });
}

/// The subtitle of `PipboyUpdate` (`00705210`).
fn show_subtitle(e: &mut Engine, item: u32, handle_copy: u32) {
    let player = e.global::<u32>(PLAYER);
    let position = e.vcall(player, 0x1f4, &args![]).u32();
    let point: Vec<u32> = (0..3).map(|i| e.mem.u32(position + i * 4)).collect();
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8900,
        crate::extra_data::access::sound_handle_copy(
            e,
            crate::word_as(handle_copy),
            crate::word_as(PIPBOY_HANDLE_5BC)
        )
    );
    let handle: Vec<u32> = (0..3).map(|i| e.mem.u32(handle_copy + i * 4)).collect();
    let response = current_response(e, item);
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, response));
    let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
    typed_call!(
        crate::interface::FAMILY,
        0x0070_5210,
        crate::interface::interface_cpp::interface_show_subtitle(
            e,
            crate::word_as(text),
            crate::word_as(handle[0]),
            crate::word_as(handle[1]),
            crate::word_as(handle[2]),
            crate::word_as(point[0]),
            crate::word_as(point[1]),
            crate::word_as(point[2]),
            crate::word_as(player),
            0u8
        )
    );
}

// Typed from 00833bc0
/// Whether flag `4` of `iStationFlags` is set (`EAX` exactly 0 or 1).
pub fn fn_00833bc0(e: &mut Engine, this: Ptr) -> bool {
    station_flag(e, this.addr(), 4)
}

// Typed from 00833be0
/// Whether flag `0x10` of `iStationFlags` is set (`EAX` exactly 0 or 1).
pub fn fn_00833be0(e: &mut Engine, this: Ptr) -> bool {
    station_flag(e, this.addr(), 0x10)
}

// Typed from 00833c00
/// Whether flag `0x80` of `iStationFlags` is set (`EAX` exactly 0 or 1).
pub fn fn_00833c00(e: &mut Engine, this: Ptr) -> bool {
    station_flag(e, this.addr(), 0x80)
}

// Typed from 00833c20
pub fn fn_00833c20(e: &mut Engine, this: Ptr) -> u32 {
    let power = e.mem.u8(this.addr() + STATE_POWER);
    (this.addr() & !0xff) | u32::from(power)
}

// Typed from 00833c40
/// Sets (`on`) or clears flag 8 of `iStationFlags`.
pub fn fn_00833c40(e: &mut Engine, this: Ptr, on: u8) {
    set_station_flag(e, this.addr(), 8, on);
}

// Typed from 00833c90
/// Sets (`on`) or clears flag `0x40` of `iStationFlags` (`thiscall`, `RET 4`).
pub fn fn_00833c90(e: &mut Engine, this: Ptr, on: u8) {
    set_station_flag(e, this.addr(), 0x40, on);
}

// Typed from 00833ce0
/// Unnamed in the engine map (no arguments): the byte at `011dd437`, in `AL`.
pub fn fn_00833ce0(e: &mut Engine) -> u8 {
    e.global(PIPBOY_STATE_BYTE)
}

// Typed from 00833cf0
/// Unnamed in the engine map (no arguments): the byte at `011dcfa4`, in `AL`.
pub fn fn_00833cf0(e: &mut Engine) -> u8 {
    e.global(DIALOGUE_MENU_BYTE)
}

// Typed from 00833d00
pub fn fallout_radio_update_stations(e: &mut Engine, full: u8) {
    if float_precision() {
        update_stations_in::<f32>(e, full);
    } else {
        update_stations_in::<f64>(e, full);
    }
}

fn update_stations_in<R: Real>(e: &mut Engine, full: u8) {
    e.with_stack(0x10, |e, lists| {
        let references = lists.addr();
        let ranges = lists.addr() + 8;
        typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(references))
        );
        typed_call!(FAMILY, 0x0083_73d0, fn_008373d0(e, Ptr::new(ranges)));
        if shutting_down(e) {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0083_73f0,
                crate::dispatch::forward::forward_16(e, crate::word_as(ranges))
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0046_ffb0,
                crate::scene::containers::list_destruct(e, crate::word_as(references))
            );
            return;
        }
        if full != 0 {
            report_new_stations(e, references, ranges);
        }
        let signal = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SIGNAL_SETTING))
        );
        let mut falloff = (R::ONE - R::load(e.mem.u32(signal))).store();
        let mut node = STATION_LIST;
        while node != 0 && !is_empty(e, node) {
            let mut reference_node = references;
            let mut range_node = ranges;
            let mut found = false;
            let station = item_of(e, node);
            if station != 0 {
                while full != 0 && reference_node != 0 && range_node != 0 {
                    if item_of(e, reference_node) != e.mem.u32(station) {
                        reference_node = next_of(e, reference_node);
                        range_node = next_of(e, range_node);
                        continue;
                    }
                    found = true;
                    typed_call!(
                        FAMILY,
                        0x0083_4210,
                        fn_00834210(e, Ptr::new(station + STATION_STATE), 0)
                    );
                    let slot =
                        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, range_node));
                    let range = x87_quiet_bits(e.mem.u32(slot));
                    let value = f64::from(typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_b190,
                        crate::cell_refs::refr_members::radio_data_0(
                            e,
                            crate::word_as(e.mem.u32(station))
                        )
                    ));
                    let station_range = R::narrow(value).store();
                    let power =
                        update_stations_power::<R>(e, station, range, station_range, &mut falloff);
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0045_8b30,
                        crate::cell_refs::tes_p2::fn_00458b30(
                            e,
                            crate::word_as(station + STATION_STATE),
                            crate::word_as(u32::from(power))
                        )
                    );
                    reference_node = 0;
                    range_node = 0;
                }
                if full != 0 && !found {
                    typed_call!(
                        FAMILY,
                        0x0083_4210,
                        fn_00834210(e, Ptr::new(station + STATION_STATE), 1)
                    );
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0045_8b30,
                        crate::cell_refs::tes_p2::fn_00458b30(
                            e,
                            crate::word_as(station + STATION_STATE),
                            0u8
                        )
                    );
                }
                if found && e.global::<u32>(LOST_PIPBOY_STATION) == station {
                    e.with_stack(0x14, |e, locals| {
                        let text = locals.addr();
                        let handle = locals.addr() + 8;
                        typed_call!(
                            crate::magic::FAMILY,
                            0x0040_37b0,
                            crate::magic::lifecycle::calendar_get_date_string(
                                e,
                                crate::word_as(text)
                            )
                        );
                        play_discovery_sound(e, handle);
                        show_discovery(e, text, e.mem.u32(station));
                        typed_call!(
                            crate::audio::FAMILY,
                            0x0083_24e0,
                            crate::audio::radio::fallout_radio_pipboy_radio_enable(e, 1u32)
                        );
                        typed_call!(
                            crate::audio::FAMILY,
                            0x0083_2240,
                            crate::audio::radio::fn_00832240(
                                e,
                                crate::word_as(e.mem.u32(station)),
                                0u32
                            )
                        );
                        e.set_global(LOST_PIPBOY_STATION, 0u32);
                        typed_call!(
                            crate::dispatch::FAMILY,
                            0x0048_3710,
                            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
                        );
                        typed_call!(
                            crate::magic::FAMILY,
                            0x0040_37d0,
                            crate::magic::lifecycle::destruct(e, crate::word_as(text))
                        );
                    });
                }
                typed_call!(FAMILY, 0x0083_4260, fn_00834260(e, station));
            }
            node = next_of(e, node);
        }
        engine_core::typed_call!(
            crate::audio::FAMILY,
            0x0083_7410,
            crate::audio::run_008373f0::fn_00837410(e, crate::word_as(ranges))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(references))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0083_73f0,
            crate::dispatch::forward::forward_16(e, crate::word_as(ranges))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0046_ffb0,
            crate::scene::containers::list_destruct(e, crate::word_as(references))
        );
    });
}

/// Plays the new-station sound into the handle on the stack (flags
/// `0x100121`, `Play(0)` on the handle).
fn play_discovery_sound(e: &mut Engine, handle: u32) {
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    typed_call!(
        crate::audio::FAMILY,
        0x00ad_7550,
        crate::audio::bsaudio::bs_audio_get_sound_handle_by_name(
            e,
            crate::word_as(audio),
            crate::word_as(handle),
            crate::word_as(DISCOVERY_SOUND),
            0x0010_0121u32
        )
    );
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8830,
        crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
    );
}

/// Formats the station's name with the setting `011d4348` into the string
/// and shows it as a message.
fn show_discovery(e: &mut Engine, text: u32, reference: u32) {
    let name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(reference))
    );
    let format = typed_call!(
        crate::dispatch::FAMILY,
        0x004c_69f0,
        crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
            e,
            crate::word_as(DISCOVERY_SETTING)
        )
    );
    engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, format, name]); words text, format, name);
    let time = x87_quiet_bits(e.global::<u32>(MESSAGE_TIME));
    let c_str = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
    e.call(
        SHOW_MESSAGE,
        &args![c_str, 0u32, DISCOVERY_TEXT, 0u32, time, 0u32],
    );
}

/// The `full` part of [`fallout_radio_update_stations`] that reports the
/// stations newly in range.
fn report_new_stations(e: &mut Engine, references: u32, ranges: u32) {
    let player = e.global::<u32>(PLAYER);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004ff1a0,
        crate::forms::forms_016::bgs_talking_activator_get_radio_stations_in_range_of_ref(
            e,
            crate::word_as(player),
            crate::word_as(references),
            crate::word_as(ranges)
        )
    );
    let mut node = references;
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let reference = item_of(e, node);
        let skip = typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, reference)) && {
            let reference = item_of(e, node);
            !typed_call!(
                crate::scripts::FAMILY,
                0x005a_a680,
                crate::scripts::tesscript::script_is_pending_enabled_reference(
                    e,
                    crate::word_as(reference)
                )
            )
        };
        if !skip {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_65d0,
                crate::forms::record_values::get_offset(
                    e,
                    crate::word_as(DISCOVERED_LIST),
                    crate::word_as(slot)
                )
            ))
            .bool()
            {
                if e.global::<u8>(SKIP_DISCOVERY_MESSAGE) == 0 {
                    e.with_stack(0x14, |e, locals| {
                        let text = locals.addr();
                        let handle = locals.addr() + 8;
                        typed_call!(
                            crate::magic::FAMILY,
                            0x0040_37b0,
                            crate::magic::lifecycle::calendar_get_date_string(
                                e,
                                crate::word_as(text)
                            )
                        );
                        play_discovery_sound(e, handle);
                        let reference = item_of(e, node);
                        show_discovery(e, text, reference);
                        typed_call!(
                            crate::dispatch::FAMILY,
                            0x0048_3710,
                            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
                        );
                        typed_call!(
                            crate::magic::FAMILY,
                            0x0040_37d0,
                            crate::magic::lifecycle::destruct(e, crate::word_as(text))
                        );
                    });
                }
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                crate::forms::unplaced_a_005::prepend(e, DISCOVERED_LIST, slot);
            }
        }
        node = next_of(e, node);
    }
    e.set_global(SKIP_DISCOVERY_MESSAGE, 0u8);
}

// Typed from 00834210
/// Sets (`on`) or clears flag 4 of `iStationFlags`.
pub fn fn_00834210(e: &mut Engine, this: Ptr, on: u8) {
    set_station_flag(e, this.addr(), 4, on);
}

/// Runs the result script of the response's topic info unless its test
/// (`00579200`) passes, then starts its first response and restarts the
/// item in 50 ms.
fn start_response(e: &mut Engine, station: u32) {
    let conversation = e.mem.u32(station + 4);
    let response = typed_call!(
        crate::interface::FAMILY,
        0x0083_c820,
        crate::interface::dialogue_item::dialogue_item_get_current_response(
            e,
            crate::word_as(conversation)
        )
    );
    if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, response)) != 0 {
        let conversation = e.mem.u32(station + 4);
        let response = typed_call!(
            crate::interface::FAMILY,
            0x0083_c820,
            crate::interface::dialogue_item::dialogue_item_get_current_response(
                e,
                crate::word_as(conversation)
            )
        );
        let info = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, response));
        if !typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_9200,
            crate::cell_refs::fields::tesobjectrefr_test_bit_3_at_25(e, crate::word_as(info))
        ) {
            let reference = e.mem.u32(station);
            let conversation = e.mem.u32(station + 4);
            let response = typed_call!(
                crate::interface::FAMILY,
                0x0083_c820,
                crate::interface::dialogue_item::dialogue_item_get_current_response(
                    e,
                    crate::word_as(conversation)
                )
            );
            let info = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, response));
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0061_f170,
                crate::forms::topic_info::run_result(
                    e,
                    crate::word_as(info),
                    crate::word_as(0u32),
                    crate::word_as(reference)
                )
            );
        }
    }
    let conversation = e.mem.u32(station + 4);
    let response = typed_call!(
        crate::interface::FAMILY,
        0x0083_c820,
        crate::interface::dialogue_item::dialogue_item_get_current_response(
            e,
            crate::word_as(conversation)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0083_c7b0,
        crate::interface::dialogue_item::dialogue_item_first_response(e, crate::word_as(response))
    );
    let now = super::media::audio_clock(e);
    e.mem.set_u32(station + 0xc, now.wrapping_add(0x32));
    e.mem.set_u32(station + 0x10, 0);
}

/// Stops and releases every user's sound handle.
fn stop_users(e: &mut Engine, station: u32) {
    let mut node = station + STATION_USERS;
    while node != 0 && !is_empty(e, node) {
        let receiver = item_of(e, node);
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_88f0,
            crate::bs_audio::handle::stop(e, crate::word_as(receiver + 4))
        );
        let receiver = item_of(e, node);
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8d10,
            crate::bs_audio::handle::release(e, crate::word_as(receiver + 4))
        );
        node = next_of(e, node);
    }
}

// Typed from 00834260
/// Updates one station (cdecl; `FalloutRadio::UpdateStation` by the name
/// it enters the radio's critical section `011dd5e8` with). Nothing for a
/// null station or reference. The body is [`update_station`]: it pauses or
/// stops the users when the station is disabled or the radio paused or
/// resumed, moves the conversation on when the item is over, and otherwise
/// gives each playing user its position, static and voice, leaving the
/// critical section at the end.
pub fn fn_00834260(e: &mut Engine, station: u32) {
    if station == 0 || e.mem.u32(station) == 0 {
        return;
    }
    e.with_stack(0x210, |e, frame| {
        let ebp = frame.addr() + 0x210;
        if float_precision() {
            update_station_in::<f32>(e, station, ebp);
        } else {
            update_station_in::<f64>(e, station, ebp);
        }
    });
}

/// The body of [`fn_00834260`]; `ebp` is the end of the modelled frame
/// (the address-taken locals sit below it at the exe's offsets).
fn update_station_in<R: Real>(e: &mut Engine, station: u32, ebp: u32) {
    let listener = ebp - 0x24;
    let position = ebp - 0x5c;
    let path = ebp - 0x17c;
    let extension = ebp - 0x184;
    let difference = ebp - 0x1a8;
    let state = station + STATION_STATE;
    let mut has_voice_file = false;
    let mut has_alternative = false;
    let mut pipboy_updated = false;
    let disabled = typed_call!(
        leaf::FAMILY,
        0x0044_0da0,
        leaf::form_flag_800(e, e.mem.u32(station))
    );
    let paused = e.global::<u32>(RADIO_STATE) & 1 != 0;
    let resumed = e.global::<u32>(RADIO_STATE) & 2 != 0;
    let is_pipboy = station == e.global::<u32>(CURRENT_PIPBOY_STATION);
    let mut range = x87_quiet_bits(e.global::<u32>(DEFAULT_RANGE));
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    typed_call!(
        crate::audio::FAMILY,
        0x00ad_78e0,
        crate::audio::bsaudio::fn_00ad78e0(e, crate::word_as(audio), crate::word_as(listener))
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(
            e,
            crate::word_as(RADIO_CRITICAL_SECTION),
            crate::word_as(UPDATE_STATION_NAME)
        )
    );
    let mut response = if e.mem.u32(station + 4) != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x0083_c820,
            crate::interface::dialogue_item::dialogue_item_get_current_response(
                e,
                crate::word_as(e.mem.u32(station + 4))
            )
        )
    } else {
        0
    };
    if shutting_down(e) {
        return;
    }
    if !is_pipboy && is_empty(e, station + STATION_USERS) {
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_38c0,
            crate::game_update::tes_helpers::leave_lock(e, crate::word_as(RADIO_CRITICAL_SECTION))
        );
        return;
    }
    let mut sound = e.global::<u32>(ATTENUATION_SOUND);
    if e.mem.u32(station) != 0 {
        let form = typed_call!(
            leaf::FAMILY,
            0x007a_f430,
            leaf::word_at_20(e, e.mem.u32(station))
        );
        let source = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                crate::word_as(0i32),
                crate::word_as(TYPE_FORM_BASE),
                crate::word_as(TYPE_SOUND_SOURCE),
                crate::word_as(0i32)
            )
        );
        if source != 0
            && typed_call!(
                crate::magic::FAMILY,
                0x0040_7840,
                crate::magic::effect_setting::enchant_effect(e, crate::word_as(source))
            ) != 0
        {
            sound = typed_call!(
                crate::magic::FAMILY,
                0x0040_7840,
                crate::magic::effect_setting::enchant_effect(e, crate::word_as(source))
            );
        }
    }
    if disabled || paused || resumed {
        pause_or_stop(e, station, disabled, paused, resumed, is_pipboy);
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_38c0,
            crate::game_update::tes_helpers::leave_lock(e, crate::word_as(RADIO_CRITICAL_SECTION))
        );
        return;
    }
    if e.mem.i32(state + STATE_ITEM_DURATION) <= 0 && is_pipboy {
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8ce0,
            crate::bs_audio::handle::is_valid(e, crate::word_as(PIPBOY_HANDLE_5BC))
        ))
        .bool()
        {
            let duration = engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8b30, crate::bs_audio::handle::get_duration(e,crate::word_as(PIPBOY_HANDLE_5BC)); registers PIPBOY_HANDLE_5BC).u32();
            e.mem.set_u32(station + 0x10, duration);
        } else if response != 0 {
            let current = typed_call!(
                crate::interface::FAMILY,
                0x0083_c820,
                crate::interface::dialogue_item::dialogue_item_get_current_response(
                    e,
                    crate::word_as(response)
                )
            );
            if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, current)) != 0
                && typed_call!(FAMILY, 0x0083_08c0, super::media::fn_008308c0(e, 7)) != 0
            {
                let duration = typed_call!(FAMILY, 0x0083_08c0, super::media::fn_008308c0(e, 7));
                e.mem.set_u32(station + 0x10, duration);
            }
        }
    }
    let now = super::media::audio_clock(e);
    if e.mem.u32(station + 0xc) > now.wrapping_add(100) {
        e.mem.set_u32(station + 0xc, now);
    }
    if e.mem.i32(station + 0x10) > 0
        && e.mem
            .u32(station + 0xc)
            .wrapping_add(e.mem.u32(station + 0x10))
            < now
    {
        if e.mem.u32(station + 4) != 0
            && typed_call!(
                crate::interface::FAMILY,
                0x0083_c820,
                crate::interface::dialogue_item::dialogue_item_get_current_response(
                    e,
                    crate::word_as(e.mem.u32(station + 4))
                )
            ) != 0
        {
            if typed_call!(
                crate::interface::FAMILY,
                0x0083_b9f0,
                crate::interface::conversation::conversation_next_item(
                    e,
                    crate::word_as(e.mem.u32(station + 4))
                )
            ) {
                start_response(e, station);
                if is_empty(e, station + STATION_USERS)
                    && e.global::<u32>(CURRENT_PIPBOY_STATION) == 0
                {
                    typed_call!(FAMILY, 0x0083_2490, fn_00832490(e, Ptr::new(state), 1));
                }
            } else {
                let conversation = e.mem.u32(station + 4);
                delete_conversation(e, conversation);
                e.mem.set_u32(station + 4, 0);
                response = 0;
                e.mem.set_u32(station + 0xc, 0);
                e.mem.set_u32(station + 0x10, 0);
                if typed_call!(FAMILY, 0x0083_3c00, fn_00833c00(e, Ptr::new(state))) {
                    typed_call!(FAMILY, 0x0083_5690, fn_00835690(e, Ptr::new(state), 0));
                }
            }
            stop_users(e, station);
            if station == e.global::<u32>(CURRENT_PIPBOY_STATION) {
                stop_and_release(e, PIPBOY_HANDLE_5BC);
                if typed_call!(FAMILY, 0x0083_3ce0, fn_00833ce0(e)) == 0 {
                    typed_call!(
                        FAMILY,
                        0x0083_04a0,
                        super::media::fallout_audio_media_media_close(e)
                    );
                    typed_call!(FAMILY, 0x0083_25a0, fn_008325a0(e, 1));
                    typed_call!(
                        FAMILY,
                        0x0083_00c0,
                        super::media::fn_008300c0(e, 7, Ptr::new(0), 0x3e8, 0, 0, 0.0f32, 0)
                    );
                    typed_call!(FAMILY, 0x0083_04c0, super::media::fn_008304c0(e));
                }
            }
        }
        if e.mem.u32(station + 4) == 0
            || typed_call!(
                crate::interface::FAMILY,
                0x0083_c820,
                crate::interface::dialogue_item::dialogue_item_get_current_response(
                    e,
                    crate::word_as(e.mem.u32(station + 4))
                )
            ) == 0
        {
            if typed_call!(FAMILY, 0x0083_3040, fn_00833040(e, Ptr::new(state))) {
                typed_call!(FAMILY, 0x0083_30b0, fn_008330b0(e, Ptr::new(state), 1));
                typed_call!(FAMILY, 0x0083_7060, fn_00837060(e, station, 0));
                typed_call!(
                    crate::interface::FAMILY,
                    0x0083_c470,
                    crate::interface::conversation::conversation_precache_sounds(
                        e,
                        crate::word_as(e.mem.u32(station + 4))
                    )
                );
                typed_call!(
                    crate::interface::FAMILY,
                    0x0083_b9a0,
                    crate::interface::conversation::conversation_first_item(
                        e,
                        crate::word_as(e.mem.u32(station + 4))
                    )
                );
                if typed_call!(
                    crate::interface::FAMILY,
                    0x0083_c820,
                    crate::interface::dialogue_item::dialogue_item_get_current_response(
                        e,
                        crate::word_as(e.mem.u32(station + 4))
                    )
                ) != 0
                {
                    response = typed_call!(
                        crate::interface::FAMILY,
                        0x0083_c820,
                        crate::interface::dialogue_item::dialogue_item_get_current_response(
                            e,
                            crate::word_as(e.mem.u32(station + 4))
                        )
                    );
                    start_response(e, station);
                    stop_users(e, station);
                    if station == e.global::<u32>(CURRENT_PIPBOY_STATION) {
                        stop_and_release(e, PIPBOY_HANDLE_5BC);
                    }
                }
            } else {
                typed_call!(FAMILY, 0x0083_30b0, fn_008330b0(e, Ptr::new(state), 0));
            }
        }
    }
    if e.mem.u32(station + 4) != 0
        && typed_call!(
            crate::interface::FAMILY,
            0x0083_c820,
            crate::interface::dialogue_item::dialogue_item_get_current_response(
                e,
                crate::word_as(e.mem.u32(station + 4))
            )
        ) != 0
    {
        response = typed_call!(
            crate::interface::FAMILY,
            0x0083_c820,
            crate::interface::dialogue_item::dialogue_item_get_current_response(
                e,
                crate::word_as(e.mem.u32(station + 4))
            )
        );
        if typed_call!(
            crate::interface::FAMILY,
            0x0083_c820,
            crate::interface::dialogue_item::dialogue_item_get_current_response(
                e,
                crate::word_as(response)
            )
        ) == 0
            && !typed_call!(
                crate::interface::FAMILY,
                0x0083_c7e0,
                crate::interface::dialogue_item::dialogue_item_next_response(
                    e,
                    crate::word_as(response)
                )
            )
        {
            let now = super::media::audio_clock(e);
            e.mem.set_u32(station + 0xc, now.wrapping_add(0x32));
            e.mem.set_u32(station + 0x10, 1);
        }
    }
    let byte = typed_call!(
        crate::dispatch::FAMILY,
        0x0082_4060,
        crate::dispatch::lifecycle::get_field_11(e, crate::word_as(state)); registers state)
    .u32()
        & 0xff;
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0063_2d20,
        crate::env::cast::set_pick_mode(e, crate::word_as(state), crate::word_as(byte))
    );
    let power = low_byte(typed_call!(
        FAMILY,
        0x0083_3c20,
        fn_00833c20(e, Ptr::new(state))
    ));
    let static_on = power < 100;
    let mut node = station + STATION_USERS;
    while node != 0 && !is_empty(e, node) {
        let receiver = item_of(e, node);
        if e.mem.u8(receiver + 0x1c) == 0 {
            node = next_of(e, node);
            continue;
        }
        if e.mem.i32(station + 0x10) <= 0 {
            let receiver = item_of(e, node);
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8ce0,
                crate::bs_audio::handle::is_valid(e, crate::word_as(receiver + 4))
            ))
            .bool()
            {
                let receiver = item_of(e, node);
                if engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8b30, crate::bs_audio::handle::get_duration(e,crate::word_as(receiver + 4)); registers receiver + 4).u32() != 0 {
                    let receiver = item_of(e, node);
                    let duration = engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8b30, crate::bs_audio::handle::get_duration(e,crate::word_as(receiver + 4)); registers receiver + 4).u32();
                    e.mem.set_u32(station + 0x10, duration);
                }
            }
        }
        for i in 0..3 {
            let word = e.mem.u32(NO_POSITION + 4 * i);
            e.mem.set_u32(position + 4 * i, word);
        }
        for i in 0..3 {
            let largest = x87_quiet_bits(e.global::<u32>(LARGEST_FLOAT));
            e.mem.set_u32(position + 4 * i, largest);
        }
        let receiver = item_of(e, node);
        if receiver != 0 && e.mem.u32(receiver) != 0 {
            let radio = radio_of(e, node);
            let at = e.vcall(radio, 0x1f4, &args![]).u32();
            for i in 0..3 {
                let word = e.mem.u32(at + 4 * i);
                e.mem.set_u32(position + 4 * i, word);
            }
        } else if receiver != 0 {
            let receiver = item_of(e, node);
            e.mem.set_u8(receiver + 0x1c, 0);
            node = next_of(e, node);
            continue;
        }
        if out_of_reach(e, node) {
            let receiver = item_of(e, node);
            e.call(SOUND_SET_VOLUME, &args![receiver + 4, 0.0f32]);
            let receiver = item_of(e, node);
            e.mem.set_u8(receiver + 0x1c, 0);
        }
        if item_of(e, node) != 0 {
            let receiver = item_of(e, node);
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8ce0,
                crate::bs_audio::handle::is_valid(e, crate::word_as(receiver + 4))
            ))
            .bool()
            {
                let handle = item_of(e, node) + 4;
                set_position(e, handle, position);
            }
        }
        update_static(e, node, power, static_on, position);
        let receiver = item_of(e, node);
        let can_start = response != 0
            && !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8ce0,
                crate::bs_audio::handle::is_valid(e, crate::word_as(receiver + 4))
            ))
            .bool()
            && typed_call!(FAMILY, 0x0083_5650, fn_00835650(e, Ptr::new(state)))
            && receiver_byte(e, node, 0x1c) != 0
            && radio_of(e, node) != 0;
        if !can_start {
            let receiver = item_of(e, node);
            if e.mem.u32(receiver) == 0 {
                e.mem.set_u8(receiver + 0x1c, 0);
            }
            node = next_of(e, node);
            continue;
        }
        if typed_call!(
            crate::interface::FAMILY,
            0x0083_c820,
            crate::interface::dialogue_item::dialogue_item_get_current_response(
                e,
                crate::word_as(response)
            )
        ) == 0
        {
            if !typed_call!(
                crate::interface::FAMILY,
                0x0083_c7e0,
                crate::interface::dialogue_item::dialogue_item_next_response(
                    e,
                    crate::word_as(response)
                )
            ) && !typed_call!(
                crate::interface::FAMILY,
                0x0083_c7b0,
                crate::interface::dialogue_item::dialogue_item_first_response(
                    e,
                    crate::word_as(response)
                )
            ) {
                let now = super::media::audio_clock(e);
                e.mem.set_u32(station + 0xc, now.wrapping_add(0x32));
                e.mem.set_u32(station + 0x10, 1);
            }
            node = next_of(e, node);
            continue;
        }
        let current = typed_call!(
            crate::interface::FAMILY,
            0x0083_c820,
            crate::interface::dialogue_item::dialogue_item_get_current_response(
                e,
                crate::word_as(response)
            )
        );
        if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, current)) != 0 {
            has_voice_file = true;
        }
        let current = typed_call!(
            crate::interface::FAMILY,
            0x0083_c820,
            crate::interface::dialogue_item::dialogue_item_get_current_response(
                e,
                crate::word_as(response)
            )
        );
        if current != 0 {
            let current = typed_call!(
                crate::interface::FAMILY,
                0x0083_c820,
                crate::interface::dialogue_item::dialogue_item_get_current_response(
                    e,
                    crate::word_as(response)
                )
            );
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, current));
            if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot)) != 0 {
                let current = typed_call!(
                    crate::interface::FAMILY,
                    0x0083_c820,
                    crate::interface::dialogue_item::dialogue_item_get_current_response(
                        e,
                        crate::word_as(response)
                    )
                );
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, current));
                let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
                let count = typed_call!(
                    crate::forms::FAMILY,
                    0x0044_a670,
                    crate::forms::debug_string::text_length(e, crate::word_as(list))
                );
                has_alternative = count > 1 && {
                    let current = typed_call!(
                        crate::interface::FAMILY,
                        0x0083_c820,
                        crate::interface::dialogue_item::dialogue_item_get_current_response(
                            e,
                            crate::word_as(response)
                        )
                    );
                    let alternatives = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0046_0140,
                        crate::dispatch::refs::at_10(e, crate::word_as(current))
                    )
                    .addr();
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, alternatives)) != 0
                };
            }
        }
        if has_voice_file {
            let current = typed_call!(
                crate::interface::FAMILY,
                0x0083_c820,
                crate::interface::dialogue_item::dialogue_item_get_current_response(
                    e,
                    crate::word_as(response)
                )
            );
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, current));
            let name = typed_call!(
                crate::dispatch::FAMILY,
                0x0051_1840,
                crate::dispatch::forward::forward_to_member_get_location_name(
                    e,
                    crate::word_as(form)
                )
            );
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(path),
                    0x104u32,
                    crate::word_as(name)
                )
            );
            if typed_call!(
                crate::forms::FAMILY,
                0x0048_12f0,
                crate::forms::component_members::find_substring(
                    e,
                    crate::word_as(path),
                    crate::word_as(VOICE_SUFFIX)
                )
            ) == 0
            {
                let dot = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b9d0,
                    crate::dispatch::forward::modelloader_forward_strchr(
                        e,
                        crate::word_as(path),
                        crate::word_as(0x2ei32)
                    )
                )
                .addr();
                if dot != 0 {
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d30,
                        crate::crt::game_wrappers::strcpy_s(
                            e,
                            crate::word_as(extension),
                            4u32,
                            crate::word_as(dot + 1)
                        )
                    );
                    e.mem.set_u8(dot, 0);
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d50,
                        crate::crt::game_wrappers::strcat_s(
                            e,
                            crate::word_as(path),
                            0x104u32,
                            crate::word_as(VOICE_SUFFIX)
                        )
                    );
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d50,
                        crate::crt::game_wrappers::strcat_s(
                            e,
                            crate::word_as(path),
                            0x104u32,
                            crate::word_as(extension)
                        )
                    );
                }
            }
            typed_call!(FAMILY, 0x0083_3c40, fn_00833c40(e, Ptr::new(state), 1));
        } else if has_alternative {
            let current = typed_call!(
                crate::interface::FAMILY,
                0x0083_c820,
                crate::interface::dialogue_item::dialogue_item_get_current_response(
                    e,
                    crate::word_as(response)
                )
            );
            let alternatives = typed_call!(
                crate::dispatch::FAMILY,
                0x0046_0140,
                crate::dispatch::refs::at_10(e, crate::word_as(current))
            )
            .addr();
            let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, alternatives));
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(path),
                    0x104u32,
                    crate::word_as(text)
                )
            );
            typed_call!(FAMILY, 0x0083_3c40, fn_00833c40(e, Ptr::new(state), 0));
        } else {
            e.mem.set_u32(station + 0x10, 1);
            node = next_of(e, node);
            typed_call!(FAMILY, 0x0083_3c40, fn_00833c40(e, Ptr::new(state), 0));
            continue;
        }
        let mut voice_match = false;
        let mut is_actor_speaker = false;
        let mut actor = 0u32;
        let radio = radio_of(e, node);
        if radio != 0 && is_actor(e, radio) {
            actor = radio_of(e, node);
            if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, response)) != 0 {
                let voice = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_81e0,
                    crate::extra_data::access::save_form(e, crate::word_as(actor))
                );
                let info = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, response));
                if voice
                    == typed_call!(
                        crate::sky::FAMILY,
                        0x0063_9b40,
                        crate::sky::precipitation::word_at_3c(e, crate::word_as(info))
                    )
                {
                    voice_match = true;
                }
            }
            if e.vcall(actor, 0x21c, &args![]).bool() {
                is_actor_speaker = true;
            }
        }
        if sound != 0 && !is_actor_speaker {
            let byte = typed_call!(
                crate::game_update::FAMILY,
                0x0055_3b90,
                crate::game_update::cells::sound_range(e, crate::word_as(sound))
            );
            range = R::narrow((x87_step(f64::from(byte)) * e.global::<f64>(RANGE_SCALE)).value())
                .store();
        } else if is_actor_speaker {
            let setting = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, crate::word_as(ACTOR_RANGE_SETTING))
            );
            range =
                R::narrow(R::load(e.mem.u32(setting)).wide() * e.global::<f64>(ACTOR_RANGE_SCALE))
                    .store();
        }
        let away = e
            .call(VECTOR_SUBTRACT, &args![listener, difference, position])
            .u32();
        let distance = f64::from(typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(away))
        ));
        // FCOMPP; TEST AH,5; JP: a user beyond the range (the range below
        // the distance) is skipped; NaN is not.
        if R::load(range).wide() < distance {
            node = next_of(e, node);
            continue;
        }
        super::media::audio_clock(e);
        if actor != 0 && voice_match {
            speak_with_actor(e, actor, node, response, path);
        } else {
            let voice = Voice {
                station,
                sound,
                is_actor_speaker,
                power,
                position,
                path,
                ebp,
            };
            play_voice_file(e, node, &voice);
        }
        if is_pipboy && receiver_byte(e, node, 0x1d) == 0 && !pipboy_updated {
            pipboy_updated = true;
            typed_call!(FAMILY, 0x0083_31c0, fallout_radio_pipboy_update(e, 1));
        }
        if receiver_byte(e, node, 0x1d) != 0 {
            let receiver = item_of(e, node);
            e.mem.set_u8(receiver + 0x1d, 0);
        }
        node = next_of(e, node);
    }
    if station == e.global::<u32>(CURRENT_PIPBOY_STATION) && !pipboy_updated {
        typed_call!(FAMILY, 0x0083_31c0, fallout_radio_pipboy_update(e, 0));
    }
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(RADIO_CRITICAL_SECTION))
    );
}

/// Whether a user's radio is out of the player's reach: another
/// worldspace (when the player has one), or, when the player's object
/// passes `00425fd0`, another object (`008d6f30`).
fn out_of_reach(e: &mut Engine, node: u32) -> bool {
    let player = e.global::<u32>(PLAYER);
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(player)
        )
    ) != 0
    {
        let player = e.global::<u32>(PLAYER);
        let mine = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(player)
            )
        );
        let radio = radio_of(e, node);
        if mine
            != engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5d70,
                crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                    e,
                    crate::word_as(radio)
                )
            )
        {
            return true;
        }
    }
    let player = e.global::<u32>(PLAYER);
    let object = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
    );
    if !typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(object))
    ) {
        return false;
    }
    let radio = radio_of(e, node);
    let theirs = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(radio))
    );
    let player = e.global::<u32>(PLAYER);
    theirs
        != typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        )
}

/// Sets a handle's position from the three floats at `position` (each
/// copied as an `FLD`/`FSTP` copy).
fn set_position(e: &mut Engine, handle: u32, position: u32) {
    let x = x87_quiet_bits(e.mem.u32(position));
    let y = x87_quiet_bits(e.mem.u32(position + 4));
    let z = x87_quiet_bits(e.mem.u32(position + 8));
    e.call(SOUND_SET_POSITION, &args![handle, x, y, z]);
}

/// The disabled / paused / resumed part of [`fn_00834260`].
fn pause_or_stop(
    e: &mut Engine,
    station: u32,
    disabled: bool,
    paused: bool,
    resumed: bool,
    is_pipboy: bool,
) {
    let mut node = station + STATION_USERS;
    while node != 0 && !is_empty(e, node) {
        let receiver = item_of(e, node);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8ce0,
            crate::bs_audio::handle::is_valid(e, crate::word_as(receiver + 4))
        ))
        .bool()
        {
            if disabled {
                for offset in [4u32, 0x10] {
                    let receiver = item_of(e, node);
                    engine_core::typed_call!(
                        crate::bs_audio::FAMILY,
                        0x00ad_88f0,
                        crate::bs_audio::handle::stop(e, crate::word_as(receiver + offset))
                    );
                    let receiver = item_of(e, node);
                    engine_core::typed_call!(
                        crate::bs_audio::FAMILY,
                        0x00ad_8d10,
                        crate::bs_audio::handle::release(e, crate::word_as(receiver + offset))
                    );
                }
            } else if paused {
                for offset in [4u32, 0x10] {
                    let receiver = item_of(e, node);
                    engine_core::typed_call!(
                        crate::bs_audio::FAMILY,
                        0x00ad_88b0,
                        crate::bs_audio::handle::pause(e, crate::word_as(receiver + offset))
                    );
                }
            } else if resumed && receiver_byte(e, node, 0x1c) != 0 {
                for offset in [4u32, 0x10] {
                    let receiver = item_of(e, node);
                    engine_core::typed_call!(
                        crate::bs_audio::FAMILY,
                        0x00ad_8830,
                        crate::bs_audio::handle::play(
                            e,
                            crate::word_as(receiver + offset),
                            crate::word_as(0u32)
                        )
                    );
                }
            }
        }
        node = next_of(e, node);
    }
    if !is_pipboy {
        return;
    }
    if disabled {
        typed_call!(FAMILY, 0x0083_24e0, fallout_radio_pipboy_radio_enable(e, 0));
    }
    let current = e.global::<u32>(CURRENT_PIPBOY_STATION);
    if current != 0
        && typed_call!(
            FAMILY,
            0x0083_5670,
            fn_00835670(e, Ptr::new(current + STATION_STATE))
        )
    {
        if paused {
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_88b0,
                crate::bs_audio::handle::pause(e, crate::word_as(PIPBOY_HANDLE_638))
            );
            typed_call!(
                FAMILY,
                0x0083_05e0,
                super::media::fallout_audio_media_media_pause(e)
            );
        } else if resumed {
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8830,
                crate::bs_audio::handle::play(
                    e,
                    crate::word_as(PIPBOY_HANDLE_638),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                FAMILY,
                0x0083_0610,
                super::media::fallout_audio_media_media_un_pause(e)
            );
        }
    } else if paused {
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_88b0,
            crate::bs_audio::handle::pause(e, crate::word_as(PIPBOY_HANDLE_638))
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_88b0,
            crate::bs_audio::handle::pause(e, crate::word_as(PIPBOY_HANDLE_5BC))
        );
    } else if resumed {
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(
                e,
                crate::word_as(PIPBOY_HANDLE_638),
                crate::word_as(0u32)
            )
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(
                e,
                crate::word_as(PIPBOY_HANDLE_5BC),
                crate::word_as(0u32)
            )
        );
    }
}

/// The static of a user in [`fn_00834260`]: started (`0107ce34`) when the
/// power is below 100 and none plays, kept at the power's volume and the
/// position while it plays, stopped when the power is back to 100.
fn update_static(e: &mut Engine, node: u32, power: u8, static_on: bool, position: u32) {
    let handle = item_of(e, node) + 0x10;
    if static_on
        && !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8ce0,
            crate::bs_audio::handle::is_valid(e, crate::word_as(handle))
        ))
        .bool()
    {
        let handle = item_of(e, node) + 0x10;
        stop_and_release(e, handle);
        e.with_stack(0xc, |e, temporary| {
            let audio = typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            );
            let created = typed_call!(
                crate::audio::FAMILY,
                0x00ad_7550,
                crate::audio::bsaudio::bs_audio_get_sound_handle_by_name(
                    e,
                    crate::word_as(audio),
                    crate::word_as(temporary),
                    crate::word_as(STATIC_SOUND),
                    0x0010_0012u32
                )
            )
            .addr();
            let handle = item_of(e, node) + 0x10;
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8900,
                crate::extra_data::access::sound_handle_copy(
                    e,
                    crate::word_as(handle),
                    crate::word_as(created)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
            );
        });
        let handle = item_of(e, node) + 0x10;
        e.call(SOUND_SET_FLAG, &args![handle, 1u32]);
        let handle = item_of(e, node) + 0x10;
        set_position(e, handle, position);
        let volume = static_volume(e, power);
        let handle = item_of(e, node) + 0x10;
        e.call(SOUND_SET_VOLUME, &args![handle, volume]);
        let handle = item_of(e, node) + 0x10;
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
        );
    } else if static_on {
        let volume = static_volume(e, power);
        let handle = item_of(e, node) + 0x10;
        e.call(SOUND_SET_VOLUME, &args![handle, volume]);
        let handle = item_of(e, node) + 0x10;
        set_position(e, handle, position);
    } else {
        let handle = item_of(e, node) + 0x10;
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8ce0,
            crate::bs_audio::handle::is_valid(e, crate::word_as(handle))
        ))
        .bool()
        {
            let handle = item_of(e, node) + 0x10;
            stop_and_release(e, handle);
        }
    }
}

/// An NPC speaking the response itself (its slot `+0x284`, the float
/// result dropped).
fn speak_with_actor(e: &mut Engine, actor: u32, node: u32, response: u32, path: u32) {
    let radio = radio_of(e, node);
    let current = typed_call!(
        crate::interface::FAMILY,
        0x0083_c820,
        crate::interface::dialogue_item::dialogue_item_get_current_response(
            e,
            crate::word_as(response)
        )
    );
    let location = typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(current))
    );
    let current = typed_call!(
        crate::interface::FAMILY,
        0x0083_c820,
        crate::interface::dialogue_item::dialogue_item_get_current_response(
            e,
            crate::word_as(response)
        )
    );
    let parent = typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(current))
    );
    let current = typed_call!(
        crate::interface::FAMILY,
        0x0083_c820,
        crate::interface::dialogue_item::dialogue_item_get_current_response(
            e,
            crate::word_as(response)
        )
    );
    let info = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, current));
    let current = typed_call!(
        crate::interface::FAMILY,
        0x0083_c820,
        crate::interface::dialogue_item::dialogue_item_get_current_response(
            e,
            crate::word_as(response)
        )
    );
    let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, current));
    let handle = item_of(e, node) + 4;
    e.vcall(
        actor,
        0x284,
        &args![
            path, handle, object, info, 0x96u32, parent, location, radio, 0u32, 0u32, 0u32, 1u32,
            1u32
        ],
    );
}

/// What [`play_voice_file`] plays and where.
struct Voice {
    station: u32,
    sound: u32,
    is_actor_speaker: bool,
    power: u8,
    position: u32,
    path: u32,
    ebp: u32,
}

/// Starts the voice file at `path` on a user's handle with the completion
/// callback, start time, position and the power's volume (an actor
/// speaker's handle also gets the two range settings).
fn play_voice_file(e: &mut Engine, node: u32, voice: &Voice) {
    let flags = 0x0050_0102u32;
    let temporary = if voice.is_actor_speaker {
        voice.ebp - 0x1b4
    } else {
        voice.ebp - 0x1c0
    };
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    let form = if voice.is_actor_speaker {
        0
    } else {
        voice.sound
    };
    let created = e
        .call(
            AUDIO_SOUND_BY_FILE,
            &args![audio, temporary, voice.path, flags, form],
        )
        .u32();
    let handle = item_of(e, node) + 4;
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8900,
        crate::extra_data::access::sound_handle_copy(
            e,
            crate::word_as(handle),
            crate::word_as(created)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
    );
    if voice.is_actor_speaker {
        let far = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(ACTOR_RANGE_SETTING))
        );
        let far = x87_quiet_bits(e.mem.u32(far));
        let near = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(MIN_RANGE_SETTING))
        );
        let near = x87_quiet_bits(e.mem.u32(near));
        let handle = item_of(e, node) + 4;
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8be0,
            crate::bs_audio::handle::set_min_max(
                e,
                crate::word_as(handle),
                crate::word_as(near),
                crate::word_as(far)
            )
        );
    }
    let handle = item_of(e, node) + 4;
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8e60,
        crate::bs_audio::handle::set_completion_callback(
            e,
            crate::word_as(handle),
            crate::word_as(COMPLETION_CALLBACK),
            crate::word_as(voice.station)
        )
    );
    let handle = item_of(e, node) + 4;
    let start = e.mem.u32(voice.station + 0xc);
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8fd0,
        crate::bs_audio::handle::set_synch_start_time(
            e,
            crate::word_as(handle),
            crate::word_as(start)
        )
    );
    let handle = item_of(e, node) + 4;
    set_position(e, handle, voice.position);
    let volume = power_volume(e, voice.power);
    let handle = item_of(e, node) + 4;
    e.call(SOUND_SET_VOLUME, &args![handle, volume]);
    let handle = item_of(e, node) + 4;
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8830,
        crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
    );
}

// Typed from 00835650
/// Whether flag 1 of `iStationFlags` is set.
pub fn fn_00835650(e: &mut Engine, this: Ptr) -> bool {
    station_flag(e, this.addr(), 1)
}

// Typed from 00835670
/// Whether flag `8` of `iStationFlags` is set (`EAX` exactly 0 or 1).
pub fn fn_00835670(e: &mut Engine, this: Ptr) -> bool {
    station_flag(e, this.addr(), 8)
}

// Typed from 00835690
/// Sets (`on`) or clears flag `0x80` of `iStationFlags` (`thiscall`, `RET 4`).
pub fn fn_00835690(e: &mut Engine, this: Ptr, on: u8) {
    set_station_flag(e, this.addr(), 0x80, on);
}

// Typed from 008356e0
pub fn fn_008356e0(e: &mut Engine, form: u32, reference: u32) -> u32 {
    e.with_stack(8, |e, list| {
        typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(list))
        );
        let center = if reference == 0 {
            e.global::<u32>(PLAYER)
        } else {
            reference
        };
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004ff1a0,
            crate::forms::forms_016::bgs_talking_activator_get_radio_stations_in_range_of_ref(
                e,
                crate::word_as(center),
                crate::word_as(list),
                crate::word_as(0u32)
            )
        );
        let mut found = 0u32;
        let mut done = false;
        let mut node = list.addr();
        while !done && node != 0 {
            let candidate = item_of(e, node);
            if candidate == 0 {
                break;
            }
            let candidate = item_of(e, node);
            if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, candidate)) == 0 {
                break;
            }
            let candidate = item_of(e, node);
            if form == typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, candidate)) {
                found = item_of(e, node);
                done = true;
            }
            node = next_of(e, node);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0046_ffb0,
            crate::scene::containers::list_destruct(e, crate::word_as(list))
        );
        found
    })
}

// Typed from 008357e0
pub fn fn_008357e0(e: &mut Engine, object: u32, skip: u8) {
    if skip == 0 && object != 0 {
        e.mem.set_u32(object + 0x10, 1);
    }
}

// Typed from 00835810
pub fn fallout_radio_enable_npc_radio(e: &mut Engine, radio: u32, station_reference: u32) {
    e.with_stack(4, |e, slot| {
        let receiver = typed_call!(
            FAMILY,
            0x0083_2930,
            fallout_radio_get_active_receiver(e, radio)
        );
        e.mem.set_u32(slot.addr(), receiver);
        if shutting_down(e) {
            return;
        }
        let form = typed_call!(
            leaf::FAMILY,
            0x007a_f430,
            leaf::word_at_20(e, station_reference)
        );
        let mut station = typed_call!(FAMILY, 0x0083_2830, fn_00832830(e, form));
        if station != 0 {
            let _age = super::media::audio_clock(e).wrapping_sub(e.mem.u32(station + 0xc));
        } else {
            station = typed_call!(
                FAMILY,
                0x0083_2cb0,
                fn_00832cb0(e, radio, station_reference)
            );
            if station != 0 && e.mem.u32(station) == 0 {
                e.call(RADIO_IMPORT, &[]);
            }
            if station == 0 {
                return;
            }
        }
        let mut created = false;
        if e.mem.u32(slot.addr()) == 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0x20u32)
            )
            .addr();
            let receiver = if block != 0 {
                typed_call!(FAMILY, 0x0083_27d0, fn_008327d0(e, Ptr::new(block))).addr()
            } else {
                0
            };
            e.mem.set_u32(slot.addr(), receiver);
            created = true;
        }
        let receiver = e.mem.u32(slot.addr());
        e.mem.set_u32(receiver, radio);
        e.mem.set_u8(receiver + 0x1c, 1);
        e.mem.set_u8(receiver + 0x1d, 1);
        e.mem.set_u8(receiver + 0x1f, 1);
        if created {
            crate::forms::unplaced_a_005::prepend(e, RECEIVER_LIST, slot);
        }
        crate::forms::unplaced_a_005::prepend(e, station + STATION_USERS, slot);
        typed_call!(
            FAMILY,
            0x0083_2440,
            fn_00832440(e, Ptr::new(station + STATION_STATE), 1)
        );
    });
}

// Typed from 00835980
pub fn fallout_radio_disable_npc_radio(e: &mut Engine, actor: u32) {
    if !e.vcall(actor, 0x100, &args![]).bool() {
        return;
    }
    let receiver = typed_call!(
        FAMILY,
        0x0083_2930,
        fallout_radio_get_active_receiver(e, actor)
    );
    if receiver == 0 {
        return;
    }
    stop_and_release(e, receiver + 4);
    e.mem.set_u8(receiver + 0x1c, 0);
    e.mem.set_u32(receiver, 0);
}

// Typed from 008359e0
pub fn fn_008359e0(e: &mut Engine, station_reference: u32, on: u32) {
    if shutting_down(e) {
        return;
    }
    let on = low_byte(on);
    let form = typed_call!(
        leaf::FAMILY,
        0x007a_f430,
        leaf::word_at_20(e, station_reference)
    );
    let station = typed_call!(FAMILY, 0x0083_2830, fn_00832830(e, form));
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(
            e,
            crate::word_as(RADIO_CRITICAL_SECTION),
            crate::word_as(NAME_SET_BROADCAST_STATE)
        )
    );
    let form = typed_call!(
        leaf::FAMILY,
        0x007a_f430,
        leaf::word_at_20(e, station_reference)
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0051_1370, crate::forms::file_records::invoke_set_form_flags(e, crate::word_as(form), crate::word_as(u32::from(on))); words form, u32::from(on));
    if station != 0 {
        let state = Ptr::new(station + STATION_STATE);
        if typed_call!(FAMILY, 0x0083_3040, fn_00833040(e, state)) && on == 0 {
            let mut node = station + STATION_USERS;
            while node != 0 && !is_empty(e, node) {
                let receiver = item_of(e, node);
                if engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8ce0, crate::bs_audio::handle::is_valid(e,crate::word_as(receiver + 4)); registers receiver + 4).u32() & 0xff != 0 {
                    let receiver = item_of(e, node);
                    engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_88f0, crate::bs_audio::handle::stop(e,crate::word_as(receiver + 4)));
                    let receiver = item_of(e, node);
                    engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8d10, crate::bs_audio::handle::release(e,crate::word_as(receiver + 4)));
                }
                node = next_of(e, node);
            }
            if pipboy_station(e) == station && e.global::<u8>(PIPBOY_RADIO_ON) != 0 {
                stop_and_release(e, PIPBOY_HANDLE_5BC);
                if typed_call!(FAMILY, 0x0083_3ce0, fn_00833ce0(e)) == 0 {
                    restart_media(e);
                }
            }
            typed_call!(FAMILY, 0x0083_30b0, fn_008330b0(e, state, 0));
            let next = e.mem.u32(station + 4);
            delete_conversation(e, next);
            e.mem.set_u32(station + 4, 0);
        }
        typed_call!(FAMILY, 0x0083_3100, fn_00833100(e, state, on));
    }
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(RADIO_CRITICAL_SECTION))
    );
}

// Typed from 00835b90
pub fn fn_00835b90(e: &mut Engine, reference: u32) -> u8 {
    if shutting_down(e) {
        return 0;
    }
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    let station = typed_call!(FAMILY, 0x0083_2830, fn_00832830(e, form));
    if station == 0 {
        return 0;
    }
    u8::from(typed_call!(
        FAMILY,
        0x0083_3040,
        fn_00833040(e, Ptr::new(station.wrapping_add(STATION_STATE)))
    ))
}

// Typed from 00835be0
pub fn fallout_radio_start_radio_conversation(e: &mut Engine, station_reference: u32, topic: u32) {
    if shutting_down(e) {
        return;
    }
    let mut station = 0u32;
    let mut node = STATION_LIST;
    while node != 0 && item_of(e, node) != 0 {
        let entry = item_of(e, node);
        if e.mem.u32(entry) == station_reference {
            station = item_of(e, node);
            break;
        }
        node = next_of(e, node);
    }
    if station == 0 {
        station = typed_call!(FAMILY, 0x0083_2cb0, fn_00832cb0(e, station_reference, 0));
    }
    let topic = if topic != 0 {
        topic
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_a2d0,
            crate::forms::record_values::tes_topic_get_topic(
                e,
                crate::word_as(7u32),
                crate::word_as(0u32)
            )
        ))
        .u32()
    };
    if station == 0 {
        return;
    }
    let reference = e.mem.u32(station);
    if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, reference)) {
        return;
    }
    let state = Ptr::new(station + STATION_STATE);
    let old = u8::from(typed_call!(FAMILY, 0x0083_3040, fn_00833040(e, state)));
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(
            e,
            crate::word_as(RADIO_CRITICAL_SECTION),
            crate::word_as(NAME_START_RADIO_CONVERSATION)
        )
    );
    if e.mem.u32(station + 4) != 0 {
        loop {
            let conversation = e.mem.u32(station + 4);
            if u32::from(typed_call!(
                crate::interface::FAMILY,
                0x0083_b9f0,
                crate::interface::conversation::conversation_next_item(
                    e,
                    crate::word_as(conversation)
                )
            )) & 0xff
                == 0
            {
                break;
            }
        }
    }
    if typed_call!(FAMILY, 0x0083_3be0, fn_00833be0(e, state)) {
        typed_call!(FAMILY, 0x0083_3100, fn_00833100(e, state, 0));
        e.mem.set_u32(station + 0x10, 1);
        typed_call!(FAMILY, 0x0083_4260, fn_00834260(e, station));
    }
    if pipboy_station(e) == station && e.global::<u8>(PIPBOY_RADIO_ON) != 0 {
        stop_and_release(e, PIPBOY_HANDLE_5BC);
        if typed_call!(FAMILY, 0x0083_3ce0, fn_00833ce0(e)) != 0 {
            restart_media(e);
        }
    }
    let mut node = station + STATION_USERS;
    while node != 0 && item_of(e, node) != 0 {
        let receiver = item_of(e, node);
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_88f0,
            crate::bs_audio::handle::stop(e, crate::word_as(receiver + 4))
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8d10,
            crate::bs_audio::handle::release(e, crate::word_as(receiver + 4))
        );
        node = next_of(e, node);
    }
    typed_call!(FAMILY, 0x0083_7060, fn_00837060(e, station, topic));
    e.mem.set_u32(station + 0x10, 0);
    let conversation = e.mem.u32(station + 4);
    typed_call!(
        crate::interface::FAMILY,
        0x0083_c470,
        crate::interface::conversation::conversation_precache_sounds(
            e,
            crate::word_as(conversation)
        )
    );
    let conversation = e.mem.u32(station + 4);
    typed_call!(
        crate::interface::FAMILY,
        0x0083_b9a0,
        crate::interface::conversation::conversation_first_item(e, crate::word_as(conversation))
    );
    let conversation = e.mem.u32(station + 4);
    if current_response(e, conversation) == 0 {
        let conversation = e.mem.u32(station + 4);
        delete_conversation(e, conversation);
        e.mem.set_u32(station + 4, 0);
        e.mem.set_u32(station + 0x10, 1);
    } else {
        if pipboy_station(e) == station && e.global::<u8>(PIPBOY_RADIO_ON) != 0 {
            stop_and_release(e, PIPBOY_HANDLE_5BC);
            if typed_call!(FAMILY, 0x0083_3ce0, fn_00833ce0(e)) != 0 {
                restart_media(e);
            }
        }
        let conversation = e.mem.u32(station + 4);
        let response = current_response(e, conversation);
        typed_call!(
            crate::interface::FAMILY,
            0x0083_c7b0,
            crate::interface::dialogue_item::dialogue_item_first_response(
                e,
                crate::word_as(response)
            )
        );
    }
    if e.mem.u32(station + 0x10) as i32 > 1 {
        e.mem.set_u32(station + 0x10, 0);
    }
    let start = super::media::audio_clock(e).wrapping_add(0x32);
    e.mem.set_u32(station + 0xc, start);
    typed_call!(FAMILY, 0x0083_5690, fn_00835690(e, state, 1));
    typed_call!(FAMILY, 0x0083_3100, fn_00833100(e, state, old));
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(RADIO_CRITICAL_SECTION))
    );
}

// Typed from 00835f10
/// Saves a receiver: its radio's form id and its four flag bytes.
pub fn fn_00835f10(e: &mut Engine, this: Ptr, buffer: u32) {
    let radio = e.mem.u32(this.addr() + RECEIVER_RADIO);
    typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(radio), 0u32)
    );
    for offset in [0x1cu32, 0x1d, 0x1e, 0x1f] {
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr() + offset),
                1u32,
                0u32
            )
        );
    }
}

// Typed from 00835f80
pub fn fn_00835f80(e: &mut Engine, this: Ptr, buffer: u32) {
    typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(this)
        )
    );
    for offset in 0x1c..0x20u32 {
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr() + offset),
                1u32
            )
        );
    }
}

// Typed from 00835fe0
pub fn fn_00835fe0(e: &mut Engine, this: Ptr, _unused_1: u32) {
    resolve_reference(e, this.addr());
}

// Typed from 00836030
pub fn fn_00836030(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + STATE_NEXT_CONVO) != e.mem.u32(base + STATE_CONVO) {
        let next = e.mem.u32(base + STATE_NEXT_CONVO);
        delete_conversation(e, next);
        e.mem.set_u32(base + STATE_NEXT_CONVO, 0);
    }
    e.mem.set_u32(base + STATE_NEXT_CONVO, 0);
    if e.mem.u32(base + STATE_CONVO) != 0 {
        let current = e.mem.u32(base + STATE_CONVO);
        delete_conversation(e, current);
        e.mem.set_u32(base + STATE_CONVO, 0);
    }
    e.mem.set_u32(base + STATE_CONVO, 0);
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(base + STATE_USERS))
    );
}

// Typed from 00836110
pub fn fn_00836110(e: &mut Engine, this: Ptr, buffer: u32) {
    let base = this.addr();
    e.with_stack(8, |e, locals| {
        let elapsed = locals.addr();
        let has_conversation = locals.addr() + 4;
        let now = super::media::audio_clock(e);
        let start = e.mem.u32(base + STATE_ITEM_START);
        e.mem.set_u32(elapsed, now.wrapping_sub(start));
        if e.mem.i32(base + STATE_ITEM_DURATION) <= 0 {
            e.mem.set_u32(elapsed, 0);
        }
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(elapsed),
                4u32,
                0u32
            )
        );
        for (offset, size) in [(0xcu32, 4u32), (0x10, 1), (0x11, 1), (0x14, 4)] {
            typed_call!(
                crate::save::FAMILY,
                0x0086_5e50,
                crate::save::savegame_buffer::save_bytes(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(base + offset),
                    crate::word_as(size),
                    0u32
                )
            );
        }
        let mut count = 0u32;
        let mark = typed_call!(
            crate::save::FAMILY,
            0x0086_5f20,
            crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
        );
        let mut node = base + STATE_USERS;
        while node != 0 {
            let receiver = item_of(e, node);
            if receiver != 0 {
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_5df0,
                    crate::save::refs::save_form_id(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(e.mem.u32(receiver)),
                        0u32
                    )
                );
                count = count.wrapping_add(1);
            }
            node = next_of(e, node);
        }
        typed_call!(
            crate::save::FAMILY,
            0x0086_5ff0,
            crate::save::savegame_buffer::finish_variable_value(
                e,
                crate::word_as(buffer),
                crate::word_as(count),
                crate::word_as(mark)
            )
        );
        let has = u8::from(e.mem.u32(base + STATE_CONVO) != 0);
        e.mem.set_u8(has_conversation, has);
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(has_conversation),
                1u32,
                0u32
            )
        );
        if has != 0 {
            let conversation = e.mem.u32(base + STATE_CONVO);
            typed_call!(
                crate::interface::FAMILY,
                0x0083_c270,
                crate::interface::conversation::conversation_save_game(
                    e,
                    crate::word_as(conversation),
                    crate::word_as(buffer)
                )
            );
        }
    });
}

// Typed from 00836240
pub fn fn_00836240(e: &mut Engine, this: Ptr, buffer: u32) {
    let base = this.addr();
    for (offset, size) in [(8u32, 4u32), (0xc, 4), (0x10, 1), (0x11, 1), (0x14, 4)] {
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(base + offset),
                crate::word_as(size)
            )
        );
    }
    e.with_stack(0xc, |e, locals| {
        let id = locals.addr();
        let receiver = locals.addr() + 4;
        let flag = locals.addr() + 8;
        let users = typed_call!(
            crate::save::FAMILY,
            0x0086_4a60,
            crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
        );
        for _ in 0..users {
            e.mem.set_u32(id, 0);
            typed_call!(
                crate::save::FAMILY,
                0x0086_48e0,
                crate::save::load_game_buffer::load_form_id_into(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(id)
                )
            );
            let radio = e.mem.u32(id);
            let found = typed_call!(
                FAMILY,
                0x0083_2930,
                fallout_radio_get_active_receiver(e, radio)
            );
            e.mem.set_u32(receiver, found);
            if found != 0 {
                crate::forms::unplaced_a_005::prepend(e, base + 0x18, receiver);
            }
        }
        e.mem.set_u8(flag, 0);
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(flag),
                1u32
            )
        );
        if e.mem.u8(flag) != 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0xcu32)
            )
            .addr();
            let conversation = if block != 0 {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0083_b830,
                    crate::interface::conversation::conversation_conversation(
                        e,
                        crate::word_as(block)
                    )
                )
                .addr()
            } else {
                0
            };
            e.mem.set_u32(base, conversation);
            let conversation = e.mem.u32(base);
            typed_call!(
                crate::interface::FAMILY,
                0x0083_c330,
                crate::interface::conversation::conversation_load_game_ov2(
                    e,
                    crate::word_as(conversation),
                    crate::word_as(buffer)
                )
            );
        }
    });
}

// Typed from 008363a0
pub fn fn_008363a0(e: &mut Engine, this: Ptr, value: u32) {
    let base = this.addr();
    if e.mem.u32(base) != 0 {
        let conversation = e.mem.u32(base);
        typed_call!(
            crate::interface::FAMILY,
            0x0083_c420,
            crate::interface::conversation::fn_0083c420(
                e,
                crate::word_as(conversation),
                crate::word_as(value)
            )
        );
    }
    let mut node = base + 0x18;
    let mut previous = 0u32;
    while node != 0 && !is_empty(e, node) {
        let receiver = item_of(e, node);
        let remove = receiver == 0 || e.mem.u32(receiver) == 0;
        if remove {
            if previous != 0 {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5330,
                    crate::ai::combat_behavior::remove_list_item_by_pointer(
                        e,
                        crate::word_as(previous),
                        crate::word_as(slot)
                    )
                );
                node = next_of(e, previous);
            } else {
                typed_call!(
                    crate::sky::FAMILY,
                    0x0063_f7b0,
                    crate::sky::runs::pop_first_node(e, crate::word_as(node))
                );
            }
        } else {
            previous = node;
            node = next_of(e, node);
        }
    }
}

// Typed from 00836470
pub fn fn_00836470(e: &mut Engine, this: Ptr, _unused_1: u32) {
    let base = this.addr();
    let now = super::media::audio_clock(e);
    if now < e.mem.u32(base + 8) || e.mem.u32(base + 0xc) as i32 <= 0 {
        e.mem.set_u32(base + 8, 0);
        e.mem.set_u32(base + 0xc, 1);
        let conversation = e.mem.u32(base);
        delete_conversation(e, conversation);
        e.mem.set_u32(base, 0);
    } else {
        let start = super::media::audio_clock(e).wrapping_sub(e.mem.u32(base + 8));
        e.mem.set_u32(base + 8, start);
    }
    let mut node = base + 0x18;
    while node != 0 && !is_empty(e, node) && item_of(e, node) != 0 {
        let stop = if radio_of(e, node) == 0 {
            true
        } else {
            let radio = radio_of(e, node);
            if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, radio)) == 0 {
                true
            } else {
                let radio = radio_of(e, node);
                let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, radio));
                if u32::from(typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_1170,
                    crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
                )) == 0x15
                {
                    let radio = radio_of(e, node);
                    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, radio));
                    typed_call!(
                        crate::forms::FAMILY,
                        0x004f_d3c0,
                        crate::forms::fields::read_u32_at_84(e, crate::word_as(form))
                    ) == 0
                } else {
                    false
                }
            }
        };
        if stop {
            for offset in [4u32, 0x10] {
                let receiver = item_of(e, node);
                engine_core::typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_88f0,
                    crate::bs_audio::handle::stop(e, crate::word_as(receiver + offset))
                );
                let receiver = item_of(e, node);
                engine_core::typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8d10,
                    crate::bs_audio::handle::release(e, crate::word_as(receiver + offset))
                );
            }
            let receiver = item_of(e, node);
            e.mem.set_u8(receiver + 0x1c, 0);
        }
        node = next_of(e, node);
    }
}

// Typed from 00836600
/// Saves a station: its reference's form id, then its state.
pub fn fn_00836600(e: &mut Engine, this: Ptr, buffer: u32) {
    let reference = e.mem.u32(this.addr());
    typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(reference), 0u32)
    );
    typed_call!(
        FAMILY,
        0x0083_6110,
        fn_00836110(e, Ptr::new(this.addr() + STATION_STATE), buffer)
    );
}

// Typed from 00836630
pub fn fn_00836630(e: &mut Engine, this: Ptr, buffer: u32) {
    typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(this)
        )
    );
    typed_call!(
        FAMILY,
        0x0083_6240,
        fn_00836240(e, Ptr::new(this.addr() + STATION_STATE), buffer)
    );
}

// Typed from 00836660
pub fn fn_00836660(e: &mut Engine, this: Ptr, value: u32) {
    resolve_reference(e, this.addr());
    typed_call!(
        FAMILY,
        0x0083_63a0,
        fn_008363a0(e, Ptr::new(this.addr() + STATION_STATE), value)
    );
}

// Typed from 008366c0
pub fn fn_008366c0(e: &mut Engine, this: Ptr, value: u32) {
    typed_call!(
        FAMILY,
        0x0083_6470,
        fn_00836470(e, Ptr::new(this.addr() + STATION_STATE), value)
    );
}

// Typed from 008366e0
pub fn fn_008366e0(e: &mut Engine, buffer: u32) {
    typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(SAVED_WORD),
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
            crate::word_as(SAVED_BYTE),
            1u32,
            0u32
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_5e70,
        crate::save::savegame_buffer::save_string(
            e,
            crate::word_as(buffer),
            crate::word_as(SAVED_STRING),
            0u32
        )
    );
    let mut count = 0u32;
    let mark = typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    );
    let mut node = RECEIVER_LIST;
    while node != 0 {
        let receiver = item_of(e, node);
        if receiver != 0 {
            typed_call!(
                FAMILY,
                0x0083_5f10,
                fn_00835f10(e, Ptr::new(receiver), buffer)
            );
            count = count.wrapping_add(1);
        }
        node = next_of(e, node);
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count),
            crate::word_as(mark)
        )
    );
    let mut count = 0u32;
    let mark = typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    );
    let mut node = STATION_LIST;
    while node != 0 {
        let station = item_of(e, node);
        if station != 0 {
            typed_call!(
                FAMILY,
                0x0083_6600,
                fn_00836600(e, Ptr::new(station), buffer)
            );
            count = count.wrapping_add(1);
        }
        node = next_of(e, node);
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count),
            crate::word_as(mark)
        )
    );
    for global in [CURRENT_PIPBOY_STATION, LOST_PIPBOY_STATION] {
        let station = e.global::<u32>(global);
        let form = if station != 0 {
            typed_call!(
                leaf::FAMILY,
                0x007a_f430,
                leaf::word_at_20(e, e.mem.u32(station))
            )
        } else {
            0
        };
        typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(form), 0u32)
        );
    }
    let mut count = 0u32;
    let mark = typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    );
    let mut node = DISCOVERED_LIST;
    while node != 0 {
        let reference = item_of(e, node);
        if reference != 0 {
            typed_call!(
                crate::save::FAMILY,
                0x0086_5df0,
                crate::save::refs::save_form_id(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(reference),
                    0u32
                )
            );
            count = count.wrapping_add(1);
        }
        node = next_of(e, node);
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count),
            crate::word_as(mark)
        )
    );
}

/// A form id read from the buffer (`008648a0`) resolved to a
/// `TESBoundObject` (`004839c0`, `__RTDynamicCast` from `TESForm`).
fn read_bound_object(e: &mut Engine, buffer: u32) -> u32 {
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
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(RTTI_TES_FORM),
            crate::word_as(RTTI_TES_BOUND_OBJECT),
            0u32
        )
    )
}

// Typed from 008368b0
pub fn fallout_radio_load_game(e: &mut Engine, buffer: u32) {
    typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(SAVED_WORD),
            4u32
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(SAVED_BYTE),
            1u32
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_49a0,
        crate::save::load_game_buffer::bgs_load_game_buffer_load_string(
            e,
            crate::word_as(buffer),
            crate::word_as(SAVED_STRING)
        )
    );
    e.with_stack(4, |e, slot| {
        let receivers = typed_call!(
            crate::save::FAMILY,
            0x0086_4a60,
            crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
        );
        for _ in 0..receivers {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0x20u32)
            )
            .addr();
            let receiver = if block != 0 {
                typed_call!(FAMILY, 0x0083_27d0, fn_008327d0(e, Ptr::new(block))).addr()
            } else {
                0
            };
            e.mem.set_u32(slot.addr(), receiver);
            typed_call!(
                FAMILY,
                0x0083_5f80,
                fn_00835f80(e, Ptr::new(receiver), buffer)
            );
            crate::forms::unplaced_a_005::prepend(e, RECEIVER_LIST, slot);
        }
        let stations = typed_call!(
            crate::save::FAMILY,
            0x0086_4a60,
            crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
        );
        for _ in 0..stations {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0x24u32)
            )
            .addr();
            let station = if block != 0 {
                typed_call!(FAMILY, 0x0083_3150, fn_00833150(e, Ptr::new(block))).addr()
            } else {
                0
            };
            e.mem.set_u32(slot.addr(), station);
            typed_call!(
                FAMILY,
                0x0083_6630,
                fn_00836630(e, Ptr::new(station), buffer)
            );
            crate::forms::unplaced_a_005::prepend(e, STATION_LIST, slot);
        }
    });
    let current = read_bound_object(e, buffer);
    e.set_global(CURRENT_PIPBOY_STATION, current);
    let lost = read_bound_object(e, buffer);
    e.set_global(LOST_PIPBOY_STATION, lost);
    if e.vcall(buffer, 0, &[]).u32() & 0xff >= 10 {
        let count = typed_call!(
            crate::save::FAMILY,
            0x0086_4a60,
            crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
        );
        e.with_stack(4, |e, slot| {
            for _ in 0..count {
                e.mem.set_u32(slot.addr(), 0);
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_48e0,
                    crate::save::load_game_buffer::load_form_id_into(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(slot)
                    )
                );
                crate::forms::unplaced_a_005::prepend(e, DISCOVERED_LIST, slot);
            }
        });
    }
}

/// The pruning walk of `InitLoadGame` and `FinishLoadGame`: `keep` decides
/// for each entry (until an empty node) whether it stays; a dropped one is
/// removed after the previous node (`00905330`) or as the head
/// (`0063f7b0`).
fn prune(e: &mut Engine, list: u32, keep: &mut dyn FnMut(&mut Engine, u32) -> bool) {
    let mut node = list;
    let mut previous = 0u32;
    while node != 0 && !is_empty(e, node) {
        if keep(e, node) {
            previous = node;
            node = next_of(e, node);
        } else if previous != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(previous),
                    crate::word_as(slot)
                )
            );
            node = next_of(e, previous);
        } else {
            typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(node))
            );
        }
    }
}

// Typed from 00836af0
pub fn fallout_radio_init_load_game(e: &mut Engine, buffer: u32) {
    let mut node = RECEIVER_LIST;
    while node != 0 {
        let receiver = item_of(e, node);
        if receiver != 0 {
            typed_call!(
                FAMILY,
                0x0083_5fe0,
                fn_00835fe0(e, Ptr::new(receiver), buffer)
            );
        }
        node = next_of(e, node);
    }
    prune(e, STATION_LIST, &mut |e, node| {
        let station = item_of(e, node);
        if station == 0 {
            return false;
        }
        typed_call!(
            FAMILY,
            0x0083_6660,
            fn_00836660(e, Ptr::new(station), buffer)
        );
        if e.mem.u32(station) == 0 {
            typed_call!(FAMILY, 0x0083_2160, fn_00832160(e, Ptr::new(station), 1));
            return false;
        }
        true
    });
    prune(e, RECEIVER_LIST, &mut |e, node| {
        let receiver = item_of(e, node);
        if receiver == 0 {
            return false;
        }
        if e.mem.u32(receiver) == 0 {
            typed_call!(FAMILY, 0x0083_2190, fn_00832190(e, Ptr::new(receiver), 1));
            return false;
        }
        true
    });
    if e.global::<u32>(CURRENT_PIPBOY_STATION) != 0 {
        let object = e.global::<u32>(CURRENT_PIPBOY_STATION);
        let station = typed_call!(FAMILY, 0x0083_2830, fn_00832830(e, object));
        e.set_global(CURRENT_PIPBOY_STATION, station);
    }
    if e.global::<u32>(LOST_PIPBOY_STATION) != 0 {
        let object = e.global::<u32>(LOST_PIPBOY_STATION);
        let station = typed_call!(FAMILY, 0x0083_2830, fn_00832830(e, object));
        e.set_global(LOST_PIPBOY_STATION, station);
    }
    if e.vcall(buffer, 0, &[]).u32() & 0xff >= 10 {
        e.with_stack(4, |e, slot| {
            prune(e, DISCOVERED_LIST, &mut |e, node| {
                let id = item_of(e, node);
                e.mem.set_u32(slot.addr(), id);
                if id == 0 {
                    return false;
                }
                resolve_reference(e, slot.addr());
                if e.mem.u32(slot.addr()) == 0 {
                    return false;
                }
                typed_call!(
                    crate::interface::FAMILY,
                    0x0072_6c60,
                    crate::interface::small_units::fn_00726c60(
                        e,
                        crate::word_as(node),
                        crate::word_as(slot)
                    )
                );
                true
            });
        });
    }
}

// Typed from 00836e20
pub fn fallout_radio_finish_load_game(e: &mut Engine, value: u32) {
    prune(e, STATION_LIST, &mut |e, node| {
        let station = item_of(e, node);
        if station == 0 {
            return false;
        }
        typed_call!(
            FAMILY,
            0x0083_66c0,
            fn_008366c0(e, Ptr::new(station), value)
        );
        true
    });
    let on = e.global::<u8>(PIPBOY_RADIO_ON);
    typed_call!(
        FAMILY,
        0x0083_24e0,
        fallout_radio_pipboy_radio_enable(e, u32::from(on))
    );
    if e.global::<u32>(CURRENT_PIPBOY_STATION) != 0 {
        typed_call!(FAMILY, 0x0083_31c0, fallout_radio_pipboy_update(e, 1));
    }
}

// Typed from 00836ef0
/// `FalloutRadio::Revert` (engine map; `cdecl`): no current or lost
/// station, last update 1, saved word 0, radio off, the discovery message
/// shown again, empty saved string; every station deleted and every
/// receiver (its valid sound stopped and released) with their list heads
/// removed; the discovered list cleared; both Pip-Boy handles stopped and
/// released when valid.
pub fn fallout_radio_revert(e: &mut Engine) {
    e.set_global(CURRENT_PIPBOY_STATION, 0u32);
    e.set_global(LOST_PIPBOY_STATION, 0u32);
    e.set_global(LAST_UPDATE, 1u32);
    e.set_global(SAVED_WORD, 0u32);
    e.set_global(PIPBOY_RADIO_ON, 0u8);
    e.set_global(SKIP_DISCOVERY_MESSAGE, 1u8);
    e.set_global(SAVED_STRING, 0u8);
    while !is_empty(e, STATION_LIST) {
        let station = item_of(e, STATION_LIST);
        if station != 0 {
            typed_call!(FAMILY, 0x0083_2160, fn_00832160(e, Ptr::new(station), 1));
        }
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(STATION_LIST))
        );
    }
    while !is_empty(e, RECEIVER_LIST) {
        let receiver = item_of(e, RECEIVER_LIST);
        if engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8ce0, crate::bs_audio::handle::is_valid(e,crate::word_as(receiver + 4)); registers receiver + 4).u32() & 0xff != 0 {
            engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_88f0, crate::bs_audio::handle::stop(e,crate::word_as(receiver + 4)));
            engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8d10, crate::bs_audio::handle::release(e,crate::word_as(receiver + 4)));
        }
        if receiver != 0 {
            typed_call!(FAMILY, 0x0083_2190, fn_00832190(e, Ptr::new(receiver), 1));
        }
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(RECEIVER_LIST))
        );
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(DISCOVERED_LIST))
    );
    for handle in [PIPBOY_HANDLE_5BC, PIPBOY_HANDLE_638] {
        if engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8ce0, crate::bs_audio::handle::is_valid(e,crate::word_as(handle)); registers handle).u32() & 0xff != 0 {
            stop_and_release(e, handle);
        }
    }
}

// Typed from 00837060
pub fn fn_00837060(e: &mut Engine, station: u32, topic: u32) -> bool {
    let topic = if topic == 0 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_a2d0,
            crate::forms::record_values::tes_topic_get_topic(
                e,
                crate::word_as(7u32),
                crate::word_as(0u32)
            )
        ))
        .u32()
    } else {
        topic
    };
    // The station's words: +4 the current conversation (`pConvo` of its
    // state), +8 the next one.
    if e.mem.u32(station + 8) != 0 {
        if e.mem.u32(station + 4) != 0 {
            let old = e.mem.u32(station + 4);
            delete_conversation(e, old);
            e.mem.set_u32(station + 4, 0);
        }
        let next = e.mem.u32(station + 8);
        e.mem.set_u32(station + 4, next);
        let next = e.mem.u32(station + 8);
        delete_conversation(e, next);
        e.mem.set_u32(station + 8, 0);
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x38u32)
        )
        .addr();
        let task = if block != 0 {
            typed_call!(
                FAMILY,
                0x0083_7250,
                fn_00837250(e, Ptr::new(block), station)
            )
            .addr()
        } else {
            0
        };
        let queue = e.global::<u32>(TASK_QUEUE);
        e.vcall(queue, 0x48, &args![task]);
        return true;
    }
    if e.mem.u32(station + 4) != 0 {
        let old = e.mem.u32(station + 4);
        delete_conversation(e, old);
        e.mem.set_u32(station + 4, 0);
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0xcu32)
    )
    .addr();
    let conversation = if block != 0 {
        let reference = e.mem.u32(station);
        typed_call!(
            crate::interface::FAMILY,
            0x0083_b850,
            crate::interface::conversation::conversation_conversation_ov2(
                e,
                crate::word_as(block),
                crate::word_as(reference),
                crate::word_as(reference),
                crate::word_as(topic)
            )
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(station + 4, conversation);
    false
}

// Typed from 00837250
/// `RadioConvTask`'s constructor (`thiscall`, `RET 4`): the base
/// (`00c3ce60` with 0), the vtable, the station at +0x30. Returns `this`.
pub fn fn_00837250(e: &mut Engine, this: Ptr, station: u32) -> Ptr {
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_ce60,
        crate::lockfree::queued_files::construct_entry(e, crate::word_as(this), 0u32)
    );
    e.mem.set_u32(this.addr(), RADIO_CONV_TASK_VTABLE);
    e.mem.set_u32(this.addr() + 0x30, station);
    this
}

// Typed from 00837280
pub fn fn_00837280(_e: &mut Engine, _this: Ptr) -> u8 {
    3
}

// Typed from 00837290
pub fn radio_conv_task_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0083_72c0, fn_008372c0(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 008372c0
/// Stores the vtable `0107cf18` (RTTI `.?AVRadioConvTask@@`) at `+0` of
/// `this` (`ECX`), then hands `this` to `00c3cea0`.
pub fn fn_008372c0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), RADIO_CONV_TASK_VTABLE);
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cea0,
        crate::lockfree::queued_files::destroy_entry(e, crate::word_as(this))
    );
}

// Typed from 008372e0
pub fn radio_conv_task_run(e: &mut Engine, this: Ptr) {
    let station = e.mem.u32(this.addr() + 0x30);
    if station == 0 || e.mem.u32(station + 8) != 0 {
        return;
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0xcu32)
    )
    .addr();
    let conversation = if block != 0 {
        let topic = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_a2d0,
            crate::forms::record_values::tes_topic_get_topic(
                e,
                crate::word_as(7u32),
                crate::word_as(0u32)
            )
        ))
        .u32();
        let station = e.mem.u32(this.addr() + 0x30);
        let reference = e.mem.u32(station);
        let station = e.mem.u32(this.addr() + 0x30);
        let speaker = e.mem.u32(station);
        typed_call!(
            crate::interface::FAMILY,
            0x0083_b850,
            crate::interface::conversation::conversation_conversation_ov2(
                e,
                crate::word_as(block),
                crate::word_as(speaker),
                crate::word_as(reference),
                crate::word_as(topic)
            )
        )
        .addr()
    } else {
        0
    };
    let station = e.mem.u32(this.addr() + 0x30);
    e.mem.set_u32(station + 8, conversation);
}

// Typed from 008373a0
pub fn radio_conv_task_get_description(e: &mut Engine, _this: Ptr, buffer: u32, size: u32) -> bool {
    e.call(
        FORMAT_BOUNDED,
        &args![buffer, size, TEXT_RADIO_CONVERSATION_TASK],
    );
    true
}

// Typed from 008373d0
pub fn fn_008373d0(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + 4, 0);
    this
}

/// Resolves a form id at `slot` to a reference (`004839c0`, then
/// `__RTDynamicCast` from `TESForm` to `TESObjectREFR`), or null for 0.
fn resolve_reference(e: &mut Engine, slot: u32) {
    let reference = if e.mem.u32(slot) != 0 {
        let id = e.mem.u32(slot);
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(RTTI_TES_FORM),
                crate::word_as(RTTI_TES_OBJECT_REFR),
                0u32
            )
        )
    } else {
        0
    };
    e.mem.set_u32(slot, reference);
}

/// The family's functions in this file, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    vec![
        entry!(0x0083_2010, fallout_radio_shutdown()),
        entry!(0x0083_2160, fn_00832160(Ptr, u32) -> Ptr),
        entry!(0x0083_2190, fn_00832190(Ptr, u32) -> Ptr),
        entry!(0x0083_21c0, fn_008321c0(Ptr)),
        entry!(0x0083_21e0, fn_008321e0(Ptr)),
        entry!(0x0083_2240, fn_00832240(u32, u32) -> bool),
        entry!(0x0083_2420, fn_00832420(Ptr) -> bool),
        entry!(0x0083_2440, fn_00832440(Ptr, u8)),
        entry!(0x0083_2490, fn_00832490(Ptr, u8)),
        entry!(0x0083_24e0, fallout_radio_pipboy_radio_enable(u32) -> u8),
        entry!(0x0083_25a0, fn_008325a0(u8)),
        entry!(0x0083_25b0, fn_008325b0(u32, u8)),
        entry!(0x0083_27d0, fn_008327d0(Ptr) -> Ptr),
        entry!(0x0083_2830, fn_00832830(u32) -> u32),
        entry!(0x0083_2930, fallout_radio_get_active_receiver(u32) -> u32),
        entry!(0x0083_29a0, fallout_radio_clear_inactive_receivers(u8)),
        entry!(0x0083_2ad0, fallout_radio_update(u8) -> bool),
        entry!(0x0083_2c40, fn_00832c40()),
        entry!(0x0083_2c80, fn_00832c80()),
        entry!(0x0083_2cb0, fn_00832cb0(u32, u32) -> u32),
        entry!(0x0083_3040, fn_00833040(Ptr) -> bool),
        entry!(0x0083_3060, fn_00833060(Ptr, u8)),
        entry!(0x0083_30b0, fn_008330b0(Ptr, u8)),
        entry!(0x0083_3100, fn_00833100(Ptr, u8)),
        entry!(0x0083_3150, fn_00833150(Ptr) -> Ptr),
        entry!(0x0083_3170, fn_00833170(Ptr) -> Ptr),
        entry!(0x0083_31c0, fallout_radio_pipboy_update(u32)),
        entry!(0x0083_3bc0, fn_00833bc0(Ptr) -> bool),
        entry!(0x0083_3be0, fn_00833be0(Ptr) -> bool),
        entry!(0x0083_3c00, fn_00833c00(Ptr) -> bool),
        entry!(0x0083_3c20, fn_00833c20(Ptr) -> u32),
        entry!(0x0083_3c40, fn_00833c40(Ptr, u8)),
        entry!(0x0083_3c90, fn_00833c90(Ptr, u8)),
        entry!(0x0083_3ce0, fn_00833ce0() -> u8),
        entry!(0x0083_3cf0, fn_00833cf0() -> u8),
        entry!(0x0083_3d00, fallout_radio_update_stations(u8)),
        entry!(0x0083_4210, fn_00834210(Ptr, u8)),
        entry!(0x0083_4260, fn_00834260(u32)),
        entry!(0x0083_5650, fn_00835650(Ptr) -> bool),
        entry!(0x0083_5670, fn_00835670(Ptr) -> bool),
        entry!(0x0083_5690, fn_00835690(Ptr, u8)),
        entry!(0x0083_56e0, fn_008356e0(u32, u32) -> u32),
        entry!(0x0083_57e0, fn_008357e0(u32, u8)),
        entry!(0x0083_5810, fallout_radio_enable_npc_radio(u32, u32)),
        entry!(0x0083_5980, fallout_radio_disable_npc_radio(u32)),
        entry!(0x0083_59e0, fn_008359e0(u32, u32)),
        entry!(0x0083_5b90, fn_00835b90(u32) -> u8),
        entry!(
            0x0083_5be0,
            fallout_radio_start_radio_conversation(u32, u32)
        ),
        entry!(0x0083_5f10, fn_00835f10(Ptr, u32)),
        entry!(0x0083_5f80, fn_00835f80(Ptr, u32)),
        entry!(0x0083_5fe0, fn_00835fe0(Ptr, u32)),
        entry!(0x0083_6030, fn_00836030(Ptr)),
        entry!(0x0083_6110, fn_00836110(Ptr, u32)),
        entry!(0x0083_6240, fn_00836240(Ptr, u32)),
        entry!(0x0083_63a0, fn_008363a0(Ptr, u32)),
        entry!(0x0083_6470, fn_00836470(Ptr, u32)),
        entry!(0x0083_6600, fn_00836600(Ptr, u32)),
        entry!(0x0083_6630, fn_00836630(Ptr, u32)),
        entry!(0x0083_6660, fn_00836660(Ptr, u32)),
        entry!(0x0083_66c0, fn_008366c0(Ptr, u32)),
        entry!(0x0083_66e0, fn_008366e0(u32)),
        entry!(0x0083_68b0, fallout_radio_load_game(u32)),
        entry!(0x0083_6af0, fallout_radio_init_load_game(u32)),
        entry!(0x0083_6e20, fallout_radio_finish_load_game(u32)),
        entry!(0x0083_6ef0, fallout_radio_revert()),
        entry!(0x0083_7060, fn_00837060(u32, u32) -> bool),
        entry!(0x0083_7250, fn_00837250(Ptr, u32) -> Ptr),
        entry!(0x0083_7280, fn_00837280(Ptr) -> u8),
        entry!(
            0x0083_7290,
            radio_conv_task_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x0083_72c0, fn_008372c0(Ptr)),
        entry!(0x0083_72e0, radio_conv_task_run(Ptr)),
        entry!(0x0083_73a0, radio_conv_task_get_description(Ptr, u32, u32) -> bool),
        entry!(0x0083_73d0, fn_008373d0(Ptr) -> Ptr),
    ]
}
