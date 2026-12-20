//! `BSAudio/bsxenonaudio` (Xbox PDB source unit), subsystem `BSAudio`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! On PC the audio object of this unit is `BSWin32Audio` (RTTI `.?AVBSWin32Audio@@`, vtable
//! `010a39d8`, the global at `011f7080`); its listener is `BSWin32AudioListener` (RTTI
//! `.?AVBSWin32AudioListener@@`, vtable `010a3b7c`). Their DirectSound fields are PC-only and
//! are read at their offsets below, named by what the code does with them.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

use super::BSAudio;

/// `BSWin32Audio` +0x38: the `IDirectSound8*` that `DirectSoundCreate8` writes.
const DIRECT_SOUND: u32 = 0x38;
/// `BSWin32Audio` +0x3c: the primary `IDirectSoundBuffer*` that `CreateSoundBuffer` writes.
const PRIMARY_BUFFER: u32 = 0x3c;
/// `BSWin32Audio` +0x40: the 0x60-byte capabilities block `GetCaps` fills (its first word is
/// the block size, 0x60).
const CAPS: u32 = 0x40;
/// `BSWin32Audio` +0xa0: the window handle `Init` receives.
const WINDOW: u32 = 0xa0;

/// `CoInitialize` (import slot).
const CO_INITIALIZE: u32 = 0x00fd_f454;
/// The memory manager's allocation `00aa3e40` (`thiscall` on the manager, `RET 4`: size).
const ALLOCATE: u32 = 0x00aa_3e40;
/// The memory manager the code allocates through (`ECX` = `011f6238`).
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// The executable uses the value byte at offset four of a fixed, non-null setting.
const AUDIO_SETTING: u32 = 0x011f_6d9c;
const AUDIO_SETTING_VALUE: u32 = AUDIO_SETTING + 4;

/// The listener interface's IID, read from the exe at `01100fa4`; its bytes are
/// `279AFA84-4981-11CE-A521-0020AF0BE560` (the SDK's `IID_IDirectSound3DListener`).
const LISTENER_IID: u32 = 0x0110_0fa4;
/// The float the listener's position is filled with (`01016970`, `0x7f7fffff` in the exe).
const FAR_POSITION: u32 = 0x0101_6970;

/// "Unable to create DirectSound Interface. Audio will be disabled."
const MSG_CREATE: u32 = 0x010a_3b10;
/// "Unable to set DirectSound Cooperative Level."
const MSG_COOPERATIVE_LEVEL: u32 = 0x010a_3ae0;
/// "Unable to determine DirectSound interface capabilities. Some audio functionality may not
/// be available."
const MSG_CAPS: u32 = 0x010a_3a78;
/// "Unable to create Primary Sound Buffer. Audio will be disabled."
const MSG_PRIMARY_BUFFER: u32 = 0x010a_3a38;
/// "Unable to obtain Listener Interface. Audio will be disabled."
const MSG_LISTENER: u32 = 0x010a_39f8;
/// "Audio system could not be initialized."
const MSG_NOT_INITIALIZED: u32 = 0x010a_3b50;

/// `BSAudioListener`'s vtable (`010a3bb4`, RTTI `.?AVBSAudioListener@@`).
const LISTENER_BASE_VTABLE: u32 = 0x010a_3bb4;
/// `BSWin32AudioListener`'s vtable (`010a3b7c`, RTTI `.?AVBSWin32AudioListener@@`).
const WIN32_LISTENER_VTABLE: u32 = 0x010a_3b7c;

// Typed from 00aea590
/// Check the DirectSound initialization result.
pub fn fn_00aea590(e: &mut Engine, _this: Ptr, result: i32, _unused_message: u32) -> bool {
    if result >= 0 {
        return true;
    }
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words MSG_NOT_INITIALIZED);
    false
}

// Typed from 00aea730
/// Set up the Windows listener and its base fields.
pub fn fn_00aea730(e: &mut Engine, this: Ptr, listener: u32) -> Ptr {
    let at = this.addr();
    e.mem.set_u32(at, LISTENER_BASE_VTABLE);
    e.mem.set_u32(at, WIN32_LISTENER_VTABLE);
    e.mem.set_u32(at + 0x48, 0);
    // FLDZ; FSTP float: +0.0.
    e.mem.set_u32(at + 0x3c, 0);
    e.mem.set_u32(at + 0x48, listener);
    this
}

/// The dispatch object and the receiver are loaded separately for each audio call.
fn audio_method(e: &Engine, field: u32, offset: u32) -> (u32, u32) {
    let object = e.mem.u32(field);
    let receiver = e.mem.u32(field);
    let table = e.mem.u32(object);
    (e.mem.u32(table.wrapping_add(offset)), receiver)
}

// Typed from 00aea230
/// Save the window handle and skip repeated initialization.
// Translation incomplete: 00aea230 - C++ exception unwinding (SEH frame state around the listener's allocation) and the /GS stack cookie check (00ec408c) are not translated.
pub fn bs_xenon_audio_init(e: &mut Engine, this: Ptr<BSAudio>, window: u32) {
    let at = this.addr();
    e.mem.set_u32(at + WINDOW, window);
    if e.get(this, BSAudio::bInitialized) != 0 {
        return;
    }
    // Keep the description, listener output and position in the same frame.
    e.with_stack(0x40, |e, frame| {
        if e.mem.u8(AUDIO_SETTING_VALUE) != 0 {
            let listener_out = frame.addr() + 0x14;
            let description = frame.addr() + 0x1c;
            e.call(CO_INITIALIZE, &args![0u32]);
            let result = typed_call!(
                crate::dispatch::FAMILY, 0x00ee_81e0,
                crate::dispatch::forward::forward_76(e, 0, Ptr::new(at + DIRECT_SOUND), 0);
                registers 0u32, at + DIRECT_SOUND, 0u32
            )
            .u32();
            if !typed_call!(
                FAMILY,
                0x00ae_a590,
                fn_00aea590(e, this.cast(), result as i32, MSG_CREATE)
            ) {
                return;
            }
            let window = e.mem.u32(at + WINDOW);
            let (target, sound) = audio_method(e, at + DIRECT_SOUND, 0x18);
            let result = e.call(target, &args![sound, window, 2u32]).u32();
            typed_call!(
                FAMILY,
                0x00ae_a590,
                fn_00aea590(e, this.cast(), result as i32, MSG_COOPERATIVE_LEVEL)
            );
            e.mem.set_u32(at + CAPS, 0x60);
            let (target, sound) = audio_method(e, at + DIRECT_SOUND, 0x10);
            let result = e.call(target, &args![sound, at + CAPS]).u32();
            typed_call!(
                FAMILY,
                0x00ae_a590,
                fn_00aea590(e, this.cast(), result as i32, MSG_CAPS)
            );
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_61c0,
                crate::crt::mem::memset(
                    e,
                    crate::word_as(description),
                    crate::word_as(0u32),
                    crate::word_as(0x24u32)
                )
            );
            e.mem.set_u32(description, 0x24);
            e.mem.set_u32(description + 4, 0x91);
            let (target, sound) = audio_method(e, at + DIRECT_SOUND, 0xc);
            let result = e
                .call(
                    target,
                    &args![sound, description, at + PRIMARY_BUFFER, 0u32],
                )
                .u32();
            if !typed_call!(
                FAMILY,
                0x00ae_a590,
                fn_00aea590(e, this.cast(), result as i32, MSG_PRIMARY_BUFFER)
            ) {
                return;
            }
            let (target, buffer) = audio_method(e, at + PRIMARY_BUFFER, 0);
            let result = e
                .call(target, &args![buffer, LISTENER_IID, listener_out])
                .u32();
            if !typed_call!(
                FAMILY,
                0x00ae_a590,
                fn_00aea590(e, this.cast(), result as i32, MSG_LISTENER)
            ) {
                return;
            }
            let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 100u32]).u32();
            let listener = if block != 0 {
                let interface = e.mem.u32(listener_out);
                typed_call!(
                    FAMILY,
                    0x00ae_a730,
                    fn_00aea730(e, Ptr::new(block), interface)
                )
                .addr()
            } else {
                0
            };
            e.set(this, BSAudio::pListener, Ptr::new(listener));
        }
        if !e.get(this, BSAudio::pListener).is_null() {
            let p = frame.addr();
            for off in [0u32, 4, 8] {
                let far = x87_quiet_bits(e.global::<u32>(FAR_POSITION));
                e.mem.set_u32(p + off, far);
            }
            let field = at + BSAudio::pListener.off;
            let (target, listener) = audio_method(e, field, 8);
            e.call(target, &args![listener, p]);
            let (target, listener) = audio_method(e, field, 0x30);
            e.call(target, &args![listener, 1.0f32.to_bits()]);
        }
        e.set(this, BSAudio::bInitialized, 1);
        e.set(this, BSAudio::bAudioEnabled, 1);
        let manager = engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_9060,
            crate::audio::bsaudiomanager::bs_audio_manager_q_instance(e)
        )
        .addr();
        engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_9640,
            crate::audio::bsaudiomanager::bs_audio_manager_initialize(e, crate::word_as(manager))
        );
        engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_7020,
            crate::audio::bsaudio::bs_audio_init(e, crate::word_as(this), crate::word_as(0u32))
        );
    });
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ae_a590, fn_00aea590(Ptr, i32, u32)-> bool),
        entry!(0x00ae_a730, fn_00aea730(Ptr, u32)-> Ptr),
        entry!(0x00ae_a230, bs_xenon_audio_init(Ptr<BSAudio>, u32)),
    ]
}
