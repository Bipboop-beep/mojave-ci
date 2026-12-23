//! `BSDevices/xcontrols.obj` (Xbox PDB source unit), subsystem `BSDevices`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! The game's `Controls` object reading its devices each frame. Its device calls go through the
//! `IDirectInputDevice8A` vtables (the platform's DirectInput 8 layer,
//! `engine-platform`'s `dinput`) and `XInputGetState`.

use engine_core::prelude::*;

/// `Controls` fields (offsets as `00a23010` uses them): the joystick devices (`+0xc`, one word
/// each), the joystick states (`+0x34`, 0xa0 bytes apart: this frame's 0x50 bytes, the last
/// frame's at `+0x50` after it), the keyboard (`+0x2c`) and mouse (`+0x30`) devices, the joystick
/// count (`+0x18f4`), the keyboard state (`+0x18f8`, the last frame's at `+0x19f8`), the mouse
/// state (`+0x1b24`, the last frame's at `+0x1b38`) and the 8 bytes cleared each poll at
/// `+0x1b58`.
const JOYSTICK_DEVICES: u32 = 0xc;
const JOYSTICK_STATES: u32 = 0x34;
const JOYSTICK_STRIDE: u32 = 0xa0;
const JOYSTICK_STATE_SIZE: u32 = 0x50;
const KEYBOARD: u32 = 0x2c;
const MOUSE: u32 = 0x30;
const JOYSTICK_COUNT: u32 = 0x18f4;
const KEYBOARD_STATE: u32 = 0x18f8;
const KEYBOARD_LAST: u32 = 0x19f8;
const KEYBOARD_STATE_SIZE: u32 = 0x100;
const MOUSE_STATE: u32 = 0x1b24;
const MOUSE_LAST: u32 = 0x1b38;
const MOUSE_STATE_SIZE: u32 = 0x14;
const MOUSE_CLEARED: u32 = 0x1b58;
/// The pad state `XInputGetState` fills (`011f35a8`, 16 bytes), last frame's copy (`011f35b8`)
/// and the "pad connected" byte (`011f35c8`).
const PAD_STATE: u32 = 0x011f_35a8;
const PAD_LAST: u32 = 0x011f_35b8;
const PAD_CONNECTED: u32 = 0x011f_35c8;
/// The `XInputGetState` thunk (`009f996e`), `memcpy` and `memset` (CRT, `cdecl`).
const XINPUT_GET_STATE: u32 = 0x009f_996e;
/// `IDirectInputDevice8A` slots: `Acquire`, `GetDeviceState`, `Poll`.
const ACQUIRE: u32 = 0x1c;
const GET_DEVICE_STATE: u32 = 0x24;
const POLL: u32 = 0x64;

/// One device: acquire it; on `DI_OK` or `S_FALSE` (already acquired) poll it and read its
/// state into `state` (`size` bytes); otherwise clear `state`.
fn read_device(e: &mut Engine, slot: u32, state: u32, size: u32) {
    // Each callback can replace the device for the next operation.
    let device = e.mem.u32(slot);
    let result = e.vcall(device, ACQUIRE, &args![]).u32();
    if result == 0 || result == 1 {
        let device = e.mem.u32(slot);
        e.vcall(device, POLL, &args![]);
        let device = e.mem.u32(slot);
        e.vcall(device, GET_DEVICE_STATE, &args![size, state]);
    } else {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(
                e,
                crate::word_as(state),
                crate::word_as(0u32),
                crate::word_as(size)
            )
        );
    }
}

// Typed from 00a23010
/// Poll the controller and update the pad snapshot.
pub fn controls_poll(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for i in 0..4 {
        let word = e.mem.u32(PAD_STATE + 4 * i);
        e.mem.set_u32(PAD_LAST + 4 * i, word);
    }
    let result = e.call(XINPUT_GET_STATE, &args![0u32, PAD_STATE]).u32();
    let connected = result == 0 && e.mem.u8(base) == 0;
    e.mem.set_u8(PAD_CONNECTED, u8::from(connected));
    let mut i: i32 = 0;
    while i < e.mem.i32(base + JOYSTICK_COUNT) {
        let at = base + (u32::try_from(i).unwrap()).wrapping_mul(JOYSTICK_STRIDE);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(at + JOYSTICK_STATES + JOYSTICK_STATE_SIZE),
                crate::word_as(at + JOYSTICK_STATES),
                crate::word_as(JOYSTICK_STATE_SIZE)
            )
        );
        let slot = base + JOYSTICK_DEVICES + 4 * u32::try_from(i).unwrap();
        read_device(e, slot, at + JOYSTICK_STATES, JOYSTICK_STATE_SIZE);
        i += 1;
    }
    if e.mem.u32(base + KEYBOARD) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(base + KEYBOARD_LAST),
                crate::word_as(base + KEYBOARD_STATE),
                crate::word_as(KEYBOARD_STATE_SIZE)
            )
        );
        read_device(
            e,
            base + KEYBOARD,
            base + KEYBOARD_STATE,
            KEYBOARD_STATE_SIZE,
        );
    }
    if e.mem.u32(base + MOUSE) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(base + MOUSE_LAST),
                crate::word_as(base + MOUSE_STATE),
                crate::word_as(MOUSE_STATE_SIZE)
            )
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(
                e,
                crate::word_as(base + MOUSE_CLEARED),
                crate::word_as(0u32),
                crate::word_as(8u32)
            )
        );
        read_device(e, base + MOUSE, base + MOUSE_STATE, MOUSE_STATE_SIZE);
        engine_core::typed_call!(
            crate::bs_core::FAMILY,
            0x00a2_32c0,
            crate::bs_core::xcontrols::fn_00a232c0(e, crate::word_as(this))
        );
    }
}

// Typed from 00a232c0
/// Leave controller state unchanged.
pub fn fn_00a232c0(_e: &mut Engine, _this: Ptr) {}

const USER_ACTION_COUNT: i32 = 0x1c;

// Typed from 00a253d0
/// Reset the complete set of user actions.
pub fn controls_clear_user_actions(e: &mut Engine, this: Ptr) {
    let mut i: i32 = 0;
    while i < USER_ACTION_COUNT {
        engine_core::typed_call!(
            crate::bs_core::FAMILY,
            0x00a2_5410,
            crate::bs_core::xcontrols::controls_clear_user_action(
                e,
                crate::word_as(this),
                crate::word_as(u32::try_from(i).unwrap())
            )
        );
        i += 1;
    }
}

/// `Controls` fields of the action clear and the rumble: the button bound to each action per
/// device (`+0x1b94`, 0x1c bytes a device, one byte an action, 0xff for none), the
/// keyboard's current bytes (`+0x18f8`), the mouse's buttons (`+0x1b30`), the joystick's
/// buttons (`+0x64`) and words (`+0x54`); the rumble's "enabled" byte (`+0x1b88`) and its
/// queue (`+0x1b80`).
const ACTION_BINDINGS: u32 = 0x1b94;
const ACTION_STRIDE: u32 = 0x1c;
const MOUSE_BUTTONS: u32 = 0x1b30;
const JOYSTICK_BUTTONS: u32 = 0x64;
const JOYSTICK_WORDS: u32 = 0x54;
const RUMBLE_ENABLED: u32 = 0x1b88;
const RUMBLE_QUEUE: u32 = 0x1b80;
/// The pad bytes and words cleared after an action clear (`011f35ac` .. `011f35b7`; part of the
/// pad state at `011f35a8`).
const PAD_LEFT_TRIGGER: u32 = 0x011f_35ae;
const PAD_RIGHT_TRIGGER: u32 = 0x011f_35af;
const PAD_THUMB_WORDS: [u32; 4] = [0x011f_35b0, 0x011f_35b2, 0x011f_35b4, 0x011f_35b6];
const PAD_BUTTONS: u32 = 0x011f_35ac;
/// The memory manager's allocation (`00aa3e40`, `thiscall` on `011f6238`, one word: the size),
/// the queue's add (`00a26310`, `thiscall`, two words: a channel and the effect), the
/// `XInputSetState` thunk (`00ee820a`, two words: the pad and the vibration) and the double
/// the strengths are scaled by (`010217d0`, read from the executable's data).
const ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const XINPUT_SET_STATE: u32 = 0x00ee_820a;
const STRENGTH_SCALE: u32 = 0x0102_17d0;
/// The import slot of KERNEL32 `WaitForSingleObject`.
const WAIT_FOR_SINGLE_OBJECT: u32 = 0x00fd_f1c8;

// Typed from 00a25410
/// Clear the action at the specified index.
pub fn controls_clear_user_action(e: &mut Engine, this: Ptr, action: u32) {
    let base = this.addr();
    let mut device: i32 = 0;
    while device < 4 {
        let at = (device as u32)
            .wrapping_mul(ACTION_STRIDE)
            .wrapping_add(action)
            .wrapping_add(base)
            .wrapping_add(ACTION_BINDINGS);
        let button = u32::from(e.mem.u8(at));
        if button != 0xff {
            match device {
                0 => e
                    .mem
                    .set_u8(base.wrapping_add(button).wrapping_add(KEYBOARD_STATE), 0),
                1 => e
                    .mem
                    .set_u8(base.wrapping_add(button).wrapping_add(MOUSE_BUTTONS), 0),
                2 => {
                    if (button as i32) < 0x20 {
                        e.mem
                            .set_u8(base.wrapping_add(button).wrapping_add(JOYSTICK_BUTTONS), 0);
                    } else {
                        let word = (button >> 16) & 0xffff;
                        e.mem
                            .set_u32(base.wrapping_add(word * 4).wrapping_add(JOYSTICK_WORDS), 0);
                    }
                }
                _ => {}
            }
        }
        device += 1;
    }
    e.mem.set_u8(PAD_LEFT_TRIGGER, 0);
    e.mem.set_u8(PAD_RIGHT_TRIGGER, 0);
    for word in PAD_THUMB_WORDS {
        e.mem.set_u16(word, 0);
    }
    e.mem.set_u16(PAD_BUTTONS, 0);
}

#[allow(clippy::cast_possible_truncation)]
fn low_word(value: u32) -> u16 {
    value as u16
}
fn motor_speed(e: &Engine, strength: f64) -> u16 {
    use engine_core::x87::fistp_chop;
    if low_word(u32::from_ne_bytes(fistp_chop(strength).to_ne_bytes())) > 1 {
        u16::MAX
    } else {
        low_word(u32::from_ne_bytes(
            fistp_chop(x87_mul(strength, e.mem.f64(STRENGTH_SCALE))).to_ne_bytes(),
        ))
    }
}
fn queue_level(strength: f64, scale: f64) -> u32 {
    let bytes = engine_core::x87::fistp_chop64(x87_mul(strength, scale)).to_le_bytes();
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}
// Typed from 00a255b0
/// Configure the timing and strengths of both rumble motors.
#[allow(clippy::too_many_arguments)]
pub fn controls_rumble(
    e: &mut Engine,
    this: Ptr,
    left: u32,
    right: u32,
    word_8: u32,
    word_c: u32,
    word_4: u32,
    byte_10: u32,
    forced: u32,
) {
    let base = this.addr();
    if e.mem.u8(base + RUMBLE_ENABLED) == 0 {
        return;
    }
    if forced.to_le_bytes()[0] == 0 {
        let queue = e.mem.u32(base + RUMBLE_QUEUE);
        let pending = e
            .mem
            .u32(queue.wrapping_add(0xc))
            .wrapping_add(e.mem.u32(queue.wrapping_add(0x20)));
        if pending != 0 {
            return;
        }
    }
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x24u32]).u32();
    let effect = if block != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(
                e,
                crate::word_as(block),
                crate::word_as(0u32),
                crate::word_as(0x24u32)
            )
        );
        block
    } else {
        0
    };
    e.mem.set_u32(effect.wrapping_add(8), word_8);
    e.mem.set_u32(effect.wrapping_add(0xc), word_c);
    e.mem.set_u32(effect.wrapping_add(4), word_4);
    e.mem
        .set_u8(effect.wrapping_add(0x10), byte_10.to_le_bytes()[0]);
    e.mem.set_u32(effect.wrapping_add(0x14), 0);
    e.mem.set_u32(effect.wrapping_add(0x1c), 0);
    let scale = |e: &Engine| e.mem.f64(STRENGTH_SCALE);
    let right = f64::from(f32::from_bits(right));
    let left = f64::from(f32::from_bits(left));
    let level = queue_level(right, scale(e));
    e.mem.set_u32(effect, level);
    let queue = e.mem.u32(base + RUMBLE_QUEUE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_6310,
        crate::dispatch::unplaced_b_g1::input_rumble::rumble_attach_channel(e, queue, 1u32, effect)
    );
    let level = queue_level(left, scale(e));
    e.mem.set_u32(effect, level);
    let queue = e.mem.u32(base + RUMBLE_QUEUE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_6310,
        crate::dispatch::unplaced_b_g1::input_rumble::rumble_attach_channel(e, queue, 0u32, effect)
    );
    let left_speed = motor_speed(e, left);
    let right_speed = motor_speed(e, right);
    e.with_stack(4, |e, vibration| {
        e.mem.set_u16(vibration.addr(), left_speed);
        e.mem.set_u16(vibration.addr() + 2, right_speed);
        e.call(XINPUT_SET_STATE, &args![0u32, vibration.addr()]);
    });
}

// Typed from 00ec1800
/// Signal and wait for an existing controller handle.
pub fn wait_for_handle(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 8) == 0 {
        return;
    }
    e.mem.set_u8(base + 0x20, 1);
    let handle = e.mem.u32(base + 8);
    e.call(WAIT_FOR_SINGLE_OBJECT, &args![handle, 0xffff_ffffu32]);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u8(base + 0x20, 0);
}

const PAD_WORD: u32 = PAD_STATE + 4;
const PAD_LAST_WORD: u32 = PAD_LAST + 4;

// Typed from 00a25560
/// Refresh selected bits of the previous pad sample.
pub fn fn_00a25560(e: &mut Engine, this: Ptr, word: u32) {
    let mask = engine_core::typed_call!(crate::game_update::FAMILY, 0x00a2_4080, crate::game_update::controls::button_mask(e,crate::word_as(this),crate::word_as(word)); registers this, word).u32();
    let kept = u32::from(e.mem.u16(PAD_LAST_WORD)) & !mask;
    e.mem.set_u16(PAD_LAST_WORD, low_word(kept));
    let taken = u32::from(e.mem.u16(PAD_WORD)) & mask;
    let last = u32::from(e.mem.u16(PAD_LAST_WORD)) | taken;
    e.mem.set_u16(PAD_LAST_WORD, low_word(last));
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a2_5560, fn_00a25560(Ptr, u32)),
        entry!(0x00a2_3010, controls_poll(Ptr)),
        entry!(0x00a2_32c0, fn_00a232c0(Ptr)),
        entry!(0x00a2_53d0, controls_clear_user_actions(Ptr)),
        entry!(0x00a2_5410, controls_clear_user_action(Ptr, u32)),
        entry!(
            0x00a2_55b0,
            controls_rumble(Ptr, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x00ec_1800, wait_for_handle(Ptr)),
    ]
}
