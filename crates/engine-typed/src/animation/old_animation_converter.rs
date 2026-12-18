//! `NiOldAnimationConverter` (an Xbox PDB NiAnimation source unit): converts an old
//! `NiPathController` into an `NiPathInterpolator` on an `NiTransformController`. This module
//! covers `ConvertPathController`: the interpolator's flags, words and floats copied from the
//! old controller, the transform controller reused when it has no interpolator or made anew and
//! linked into the target's controller list, and the old controller removed and released.
//!
//! The family runs on both kinds of thread; this function's floats only cross the x87 (a load
//! and a store), so each word is quieted with [`x87_quiet_bits`] exactly where the exe moves one.
//!
//! Fields as the code reads them (Xbox PDB): the old `NiPathController`'s target (+0x2c), next
//! controller (+0x30), flags byte (+0x34), path and percent data (+0x40, +0x44), two floats
//! (+0x50, +0x54), a 16-bit word (+0x58) and a word (+0x60); the path interpolator's 16-bit
//! flags (+0xc) and the fields they go to (+0x28, +0x2c, +0x30, +0x38). Callees already native
//! in this family go through `typed_call!`; every other one goes by address.

use super::{
    float_data, frustum_fov, interp, look_at, path_controller, path_interp, point3_interp,
    pos_data, transform_controller, transform_data, FAMILY,
};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `NiTransformController::ms_RTTI` (`011f36ec`), `NiTransformInterpolator::ms_RTTI`,
/// `NiLookAtInterpolator::ms_RTTI`, `NiObjectNET::ms_RTTI`, `NiAVObject::ms_RTTI`,
/// `NiRollController::ms_RTTI`, `NiLookAtController::ms_RTTI`, `NiPathController::ms_RTTI`.
const NI_TRANSFORM_CONTROLLER_RTTI: u32 = 0x011f_36ec;
const TRANSFORM_INTERPOLATOR_RTTI: u32 = 0x011f_3e50;
const LOOK_AT_INTERPOLATOR_RTTI: u32 = 0x011f_3f90;
const NI_OBJECT_NET_RTTI: u32 = 0x011f_4304;
const AV_OBJECT_RTTI: u32 = 0x011f_4280;
const ROLL_CONTROLLER_RTTI: u32 = 0x011f_3f58;
const LOOK_AT_CONTROLLER_RTTI: u32 = 0x011f_3f98;
const PATH_CONTROLLER_RTTI: u32 = 0x011f_3f80;
/// `NiObjectNET::GetController` (`00a5c570`, thiscall, an `NiRTTI` record),
/// `NiObjectNET::RemoveController` (`00a5c480`, thiscall, the controller) and `00a5c000`
/// (thiscall: sets the object's controller list head, +0xc, counted).
const GET_CONTROLLER: u32 = 0x00a5_c570;
const SET_CONTROLLERS: u32 = 0x00a5_c000;
/// Vtables of `NiFloatData` (`0102dabc`) and `NiPosData` (`0109717c`).
const FLOAT_DATA_VTABLE: u32 = 0x0102_dabc;
const POS_DATA_VTABLE: u32 = 0x0109_717c;
/// `NiLookAtInterpolator` default-string setup argument (`011f49e0`).
const LOOK_AT_SETUP_ARGUMENT: u32 = 0x011f_49e0;
/// `NiStream::m_uiNifFileVersion` (+0xd8) and the first version exempt from old-controller conversion.
const STREAM_FILE_VERSION: u32 = 0xd8;
const CONVERSION_END_VERSION: u32 = 0x0a01_0068;
/// `InterlockedIncrement` / `InterlockedDecrement` (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// Virtual slots: `DeleteThis` (`0x04`); on the controller `GetInterpolator` (`0xc4`, an
/// index), `SetInterpolator` (`0xc8`, interpolator and index) and `SetTarget` (`0x98`); on the
/// interpolator `Collapse` (`0xbc`).
const SLOT_DELETE_THIS: u32 = 0x04;
const SLOT_GET_INTERPOLATOR: u32 = 0xc4;
const SLOT_SET_INTERPOLATOR: u32 = 0xc8;
const SLOT_SET_TARGET: u32 = 0x98;
const SLOT_COLLAPSE: u32 = 0xbc;
/// The old controller's fields as the code reads them.
const OLD_TARGET: u32 = 0x2c;
const NEXT_CONTROLLER: u32 = 0x30;
const OLD_FLAGS: u32 = 0x34;
const OLD_PATH_DATA: u32 = 0x40;
const OLD_PERCENT_DATA: u32 = 0x44;
/// The path interpolator's 16-bit flags.
const INTERPOLATOR_FLAGS: u32 = 0x0c;

/// The inline `NiPointer` release: `InterlockedDecrement` of the count at +4 and, when it
/// reaches zero, the object's `DeleteThis`.
pub(crate) fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, SLOT_DELETE_THIS, &args![]);
    }
}

/// Sets or clears `mask` in the interpolator's 16-bit flags by bit `bit` of the old
/// controller's flags byte (read again each time, as the exe does).
fn copy_flag(e: &mut Engine, old: u32, interpolator: u32, bit: u32, mask: u16) {
    let set = (e.mem.u8(old.wrapping_add(OLD_FLAGS)) >> bit) & 1 != 0;
    let at = interpolator.wrapping_add(INTERPOLATOR_FLAGS);
    let flags = e.mem.u16(at);
    e.mem
        .set_u16(at, if set { flags | mask } else { flags & !mask });
}

// Typed from 00a42900
/// `NiOldAnimationConverter::ConvertPathController` (Xbox PDB; cdecl, the old controller): an
/// `NiPathInterpolator` (0x5c bytes, `00a3f060` on the old path and percent data; a failed
/// allocation leaves a null interpolator the exe then writes through) takes the old
/// controller's flag bits 2, 3, 4 (also running `00a3ea40`), 5, 6 and 1 as its flag bits
/// 0x4, 0x8, 0x10, 0x20, 0x40 and 0x2, its word +0x38 (from +0x60), floats +0x28/+0x2c (from
/// +0x50/+0x54) and 16-bit word +0x30 (from +0x58). When the target already has an
/// `NiTransformController` (`GetController`, counted) whose interpolator 0 is empty, the
/// interpolator goes there (`SetInterpolator(.., 0)`) and the settings are copied
/// (`00a424e0`). Otherwise a new `NiTransformController` (0x38 bytes) replaces it (counted;
/// the old reference released), gets the interpolator, the target (`SetTarget`) and the
/// settings, and is moved behind the old controller in the target's list (`00a5c000` with
/// the new controller's next, then the new one's next becomes the old one's and the old
/// one's next the new one, all counted). Then the interpolator collapses (slot `0xbc`), the
/// old controller is removed from the target (when there is one) and the controller
/// reference is dropped (`DeleteThis` at zero).
pub fn convert_path_controller(e: &mut Engine, old: Ptr) {
    let old = old.addr();
    let target = e.mem.u32(old.wrapping_add(OLD_TARGET));
    let mut controller = e
        .call(GET_CONTROLLER, &args![target, NI_TRANSFORM_CONTROLLER_RTTI])
        .u32();
    if controller != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![controller.wrapping_add(4)]);
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x5cu32)
    );
    let interpolator = if block != 0 {
        let path = e.mem.u32(old.wrapping_add(OLD_PATH_DATA));
        let percent = e.mem.u32(old.wrapping_add(OLD_PERCENT_DATA));
        typed_call!(
            FAMILY,
            0x00a3_f060,
            path_interp::construct(e, Ptr::new(block), Ptr::new(path), Ptr::new(percent))
        )
        .addr()
    } else {
        0
    };
    copy_flag(e, old, interpolator, 2, 0x4);
    copy_flag(e, old, interpolator, 3, 0x8);
    let word = e.mem.u32(old.wrapping_add(0x60));
    e.mem.set_u32(interpolator.wrapping_add(0x38), word);
    if (e.mem.u8(old.wrapping_add(OLD_FLAGS)) >> 4) & 1 != 0 {
        let at = interpolator.wrapping_add(INTERPOLATOR_FLAGS);
        e.mem.set_u16(at, e.mem.u16(at) | 0x10);
        typed_call!(
            FAMILY,
            0x00a3_ea40,
            path_interp::refresh_total_length(e, Ptr::new(interpolator))
        );
    } else {
        let at = interpolator.wrapping_add(INTERPOLATOR_FLAGS);
        e.mem.set_u16(at, e.mem.u16(at) & 0xffef);
    }
    copy_flag(e, old, interpolator, 5, 0x20);
    let value = x87_quiet_bits(e.mem.u32(old.wrapping_add(0x50)));
    e.mem.set_u32(interpolator.wrapping_add(0x28), value);
    let value = x87_quiet_bits(e.mem.u32(old.wrapping_add(0x54)));
    e.mem.set_u32(interpolator.wrapping_add(0x2c), value);
    let half = e.mem.u16(old.wrapping_add(0x58));
    e.mem.set_u16(interpolator.wrapping_add(0x30), half);
    copy_flag(e, old, interpolator, 6, 0x40);
    copy_flag(e, old, interpolator, 1, 0x2);
    let reuse = controller != 0
        && e.vcall(controller, SLOT_GET_INTERPOLATOR, &args![0u32])
            .u32()
            == 0;
    if reuse {
        e.vcall(
            controller,
            SLOT_SET_INTERPOLATOR,
            &args![interpolator, 0u32],
        );
        typed_call!(
            FAMILY,
            0x00a4_24e0,
            copy_controller_settings(e, Ptr::new(old), Ptr::new(controller))
        );
    } else {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x38u32)
        );
        let made = if block != 0 {
            typed_call!(
                FAMILY,
                0x00a3_6560,
                transform_controller::fn_00a36560(e, Ptr::new(block))
            )
            .addr()
        } else {
            0
        };
        if controller != made {
            if controller != 0 {
                release(e, controller);
            }
            controller = made;
            if made != 0 {
                e.call(INTERLOCKED_INCREMENT, &args![made.wrapping_add(4)]);
            }
        }
        e.vcall(
            controller,
            SLOT_SET_INTERPOLATOR,
            &args![interpolator, 0u32],
        );
        e.vcall(controller, SLOT_SET_TARGET, &args![target]);
        typed_call!(
            FAMILY,
            0x00a4_24e0,
            copy_controller_settings(e, Ptr::new(old), Ptr::new(controller))
        );
        let next = e.mem.u32(controller.wrapping_add(NEXT_CONTROLLER));
        e.call(SET_CONTROLLERS, &args![target, next]);
        let old_next = e.mem.u32(old.wrapping_add(NEXT_CONTROLLER));
        let new_next = e.mem.u32(controller.wrapping_add(NEXT_CONTROLLER));
        if new_next != old_next {
            if new_next != 0 {
                release(e, new_next);
            }
            e.mem
                .set_u32(controller.wrapping_add(NEXT_CONTROLLER), old_next);
            if old_next != 0 {
                e.call(INTERLOCKED_INCREMENT, &args![old_next.wrapping_add(4)]);
            }
        }
        let current = e.mem.u32(old.wrapping_add(NEXT_CONTROLLER));
        if current != controller {
            if current != 0 {
                release(e, current);
            }
            e.mem.set_u32(old.wrapping_add(NEXT_CONTROLLER), controller);
            e.call(INTERLOCKED_INCREMENT, &args![controller.wrapping_add(4)]);
        }
    }
    e.vcall(interpolator, SLOT_COLLAPSE, &args![]);
    if target != 0 {
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_c480, crate::nimain::object_net::remove_controller(e, crate::word_as(target), crate::word_as(old)); registers target, old);
    }
    release(e, controller);
}

#[derive(Clone, Copy)]
enum KeyDataKind {
    Float,
    Pos,
}

fn set_keys(e: &mut Engine, this: u32, kind_tag: KeyDataKind, keys: u32, count: u32, kind: u32) {
    let (offset, vtable) = match kind_tag {
        KeyDataKind::Float => (0x10u32, FLOAT_DATA_VTABLE),
        KeyDataKind::Pos => (0x18u32, POS_DATA_VTABLE),
    };
    let replace = |e: &mut Engine, data: u32, k: u32, c: u32, t: u32| match kind_tag {
        KeyDataKind::Float => typed_call!(
            FAMILY,
            0x00a3_ccb0,
            float_data::fn_00a3ccb0(e, Ptr::new(data), k, c, t)
        ),
        KeyDataKind::Pos => typed_call!(
            FAMILY,
            0x00a4_8fe0,
            pos_data::set_anim_keys(e, Ptr::new(data), k, c, t)
        ),
    };
    let slot = this.wrapping_add(offset);
    if count == 0 {
        let data = e.mem.u32(slot);
        if data != 0 {
            replace(e, data, 0, 0, 0);
        }
        return;
    }
    if e.mem.u32(slot) == 0 {
        let object = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x18u32)
        );
        let data = if object != 0 {
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_d3a0,
                crate::nimain::object::construct(e, Ptr::new(object))
            );
            e.mem.set_u32(object, vtable);
            e.mem.set_u32(object.wrapping_add(8), 0);
            e.mem.set_u32(object.wrapping_add(0xc), 0);
            e.mem.set_u32(object.wrapping_add(0x10), 0);
            e.mem.set_u8(object.wrapping_add(0x14), 0);
            object
        } else {
            0
        };
        match kind_tag {
            KeyDataKind::Float => {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0066_b0d0,
                    crate::scene::helpers::pointer_assign(e, Ptr::new(slot), Ptr::new(data))
                );
            }
            KeyDataKind::Pos => {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a5_f860,
                    crate::dispatch::methods::interlocked_decrement_initialize(
                        e,
                        Ptr::new(slot),
                        Ptr::new(data)
                    )
                );
            }
        }
    }
    let data = e.mem.u32(slot);
    replace(e, data, keys, count, kind);
    e.mem.set_u32(slot.wrapping_add(4), 0);
}

// Typed from 00a42290
/// Replaces the `NiFloatData` keys on an `NiFloatInterpolator` (`+0x10`), creating the data
/// object when needed and clearing `+0x14`.
pub fn set_float_keys(e: &mut Engine, this: Ptr, keys: u32, count: u32, kind: u32) {
    set_keys(e, this.addr(), KeyDataKind::Float, keys, count, kind);
}

// Typed from 00a42310
/// Smart-pointer store for the `NiLookAtInterpolator` translation interpolator at `+0x38`.
pub fn set_look_at_translate_interpolator(e: &mut Engine, this: Ptr, object: u32) {
    path_controller::assign_counted(e, this.addr().wrapping_add(0x38), object);
}

// Typed from 00a42380
/// Smart-pointer store for the `NiLookAtInterpolator` roll interpolator at `+0x3c`.
pub fn set_look_at_roll_interpolator(e: &mut Engine, this: Ptr, object: u32) {
    path_controller::assign_counted(e, this.addr().wrapping_add(0x3c), object);
}

// Typed from 00a423f0
/// Smart-pointer store for the `NiLookAtInterpolator` scale interpolator at `+0x40`.
pub fn set_look_at_scale_interpolator(e: &mut Engine, this: Ptr, object: u32) {
    path_controller::assign_counted(e, this.addr().wrapping_add(0x40), object);
}

// Typed from 00a42460
/// Replaces the `NiPosData` keys on an `NiPoint3Interpolator` (`+0x18`), creating the data object
/// when needed and clearing `+0x1c`.
pub fn set_pos_keys(e: &mut Engine, this: Ptr, keys: u32, count: u32, kind: u32) {
    set_keys(e, this.addr(), KeyDataKind::Pos, keys, count, kind);
}

// Typed from 00a424e0
/// Copies the `NiTimeController` flags (bits 0..=4) and timing floats (`+0xc`, `+0x14`, `+0x18`,
/// quieted as x87 loads/stores do) from `source` to `dest`.
pub fn copy_controller_settings(e: &mut Engine, source: Ptr, dest: Ptr) {
    let (s, d) = (source.addr(), dest.addr());
    let mut flags = e.mem.u16(d.wrapping_add(8));
    let bit0 = e.mem.u16(s.wrapping_add(8)) & 1;
    flags = (flags & 0xfffe) | bit0;
    e.mem.set_u16(d.wrapping_add(8), flags);
    flags = if bit0 == 0 { flags | 8 } else { flags & 0xfff7 };
    e.mem.set_u16(d.wrapping_add(8), flags);
    let mask = (flags ^ e.mem.u16(s.wrapping_add(8))) & 6;
    let flags = e.mem.u16(d.wrapping_add(8)) ^ mask;
    e.mem.set_u16(d.wrapping_add(8), flags);
    let flags = if (e.mem.u8(s.wrapping_add(8)) >> 4) & 1 != 0 {
        e.mem.u16(d.wrapping_add(8)) | 0x10
    } else {
        e.mem.u16(d.wrapping_add(8)) & 0xffef
    };
    e.mem.set_u16(d.wrapping_add(8), flags);
    for offset in [0xcu32, 0x14, 0x18] {
        let value = x87_quiet_bits(e.mem.u32(s.wrapping_add(offset)));
        e.mem.set_u32(d.wrapping_add(offset), value);
    }
    let flags = if (e.mem.u8(s.wrapping_add(8)) >> 3) & 1 != 0 {
        e.mem.u16(d.wrapping_add(8)) | 8
    } else {
        e.mem.u16(d.wrapping_add(8)) & 0xfff7
    };
    e.mem.set_u16(d.wrapping_add(8), flags);
}

// Typed from 00a42570
/// `NiOldAnimationConverter::ConvertLookAtController`: converts an old `NiLookAtController` into
/// an `NiLookAtInterpolator` on an `NiTransformController`, migrating position and scale keys
/// from an existing `NiTransformInterpolator` when present.
pub fn convert_look_at_controller(e: &mut Engine, old: Ptr) {
    let o = old.addr();
    let target = e.mem.u32(o.wrapping_add(OLD_TARGET));
    e.with_stack(0x10, |e, local| {
        let l = local.addr();
        let (created_at, size_at, word_8, word_c) = (l + 2, l + 3, l + 8, l + 0xc);
        e.mem.set_u32(l + 4, target);
        e.mem.set_u8(created_at, 0);
        let mut controller = typed_call!(
            crate::scene::FAMILY,
            0x00a5_c570,
            crate::scene::passes::get_controller(
                e,
                Ptr::new(target),
                Ptr::new(NI_TRANSFORM_CONTROLLER_RTTI)
            )
        )
        .addr();
        let mut keep = false;
        if controller != 0 {
            let interpolator = e
                .vcall(controller, SLOT_GET_INTERPOLATOR, &args![0u32])
                .u32();
            if interpolator != 0 {
                keep = frustum_fov::is_kind_of(e, interpolator, TRANSFORM_INTERPOLATOR_RTTI);
            }
        }
        if !keep {
            e.mem.set_u8(created_at, 1);
            let object = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0x38u32)
            );
            controller = if object != 0 {
                typed_call!(
                    FAMILY,
                    0x00a3_6560,
                    transform_controller::fn_00a36560(e, Ptr::new(object))
                )
                .addr()
            } else {
                0
            };
            typed_call!(
                FAMILY,
                0x00a4_24e0,
                copy_controller_settings(e, old, Ptr::new(controller))
            );
        }
        let object = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x44u32)
        );
        let look_at = if object != 0 {
            typed_call!(
                FAMILY,
                0x00a4_bcf0,
                look_at::construct(e, Ptr::new(object), 0u32, 0u32, 0u32)
            )
            .addr()
        } else {
            0
        };
        let look_at_target = e.mem.u32(o.wrapping_add(0x38));
        e.mem.set_u32(look_at.wrapping_add(0x10), look_at_target);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00ee_a6d0,
            crate::dispatch::object_callbacks::ni_fixed_string_update_argument_3(
                e,
                Ptr::new(look_at),
                Ptr::new(LOOK_AT_SETUP_ARGUMENT)
            )
        );
        let flags = if e.mem.u8(o.wrapping_add(OLD_FLAGS)) & 1 != 0 {
            e.mem.u16(look_at.wrapping_add(INTERPOLATOR_FLAGS)) | 1
        } else {
            e.mem.u16(look_at.wrapping_add(INTERPOLATOR_FLAGS)) & 0xfffe
        };
        e.mem
            .set_u16(look_at.wrapping_add(INTERPOLATOR_FLAGS), flags);
        let mask = (e.mem.u16(look_at.wrapping_add(INTERPOLATOR_FLAGS))
            ^ e.mem.u16(o.wrapping_add(OLD_FLAGS)))
            & 6;
        let flags = e.mem.u16(look_at.wrapping_add(INTERPOLATOR_FLAGS)) ^ mask;
        e.mem
            .set_u16(look_at.wrapping_add(INTERPOLATOR_FLAGS), flags);
        let interpolator = e
            .vcall(controller, SLOT_GET_INTERPOLATOR, &args![0u32])
            .u32();
        if interpolator != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![interpolator.wrapping_add(4)]);
            if frustum_fov::is_kind_of(e, interpolator, TRANSFORM_INTERPOLATOR_RTTI) {
                let data = e.mem.u32(interpolator.wrapping_add(0x2c));
                if data != 0 && e.mem.u16(data.wrapping_add(0xa)) != 0 {
                    let object = typed_call!(
                        crate::crt::FAMILY,
                        0x00aa_13e0,
                        crate::crt::ni_file::allocate(e, 0x20u32)
                    );
                    let point = if object != 0 {
                        typed_call!(
                            FAMILY,
                            0x00a4_95f0,
                            point3_interp::construct_with_data(e, Ptr::new(object), 0u32)
                        )
                        .addr()
                    } else {
                        0
                    };
                    let keys = typed_call!(
                        FAMILY,
                        0x00a3_f990,
                        interp::translate_keys(
                            e,
                            Ptr::new(interpolator),
                            Ptr::new(word_c),
                            Ptr::new(word_8),
                            Ptr::new(size_at)
                        )
                    );
                    let (count, kind) = (e.mem.u32(word_c), e.mem.u32(word_8));
                    typed_call!(
                        FAMILY,
                        0x00a4_2460,
                        set_pos_keys(e, Ptr::new(point), keys, count, kind)
                    );
                    let data = e.mem.u32(interpolator.wrapping_add(0x2c));
                    typed_call!(
                        FAMILY,
                        0x00a4_e0b0,
                        transform_data::take_position_keys(e, Ptr::new(data), 0u32, 0u32, 0u32)
                    );
                    typed_call!(
                        FAMILY,
                        0x00a4_2310,
                        set_look_at_translate_interpolator(e, Ptr::new(look_at), point)
                    );
                }
                let data = e.mem.u32(interpolator.wrapping_add(0x2c));
                if data != 0 && e.mem.u16(data.wrapping_add(0xc)) != 0 {
                    let object = typed_call!(
                        crate::crt::FAMILY,
                        0x00aa_13e0,
                        crate::crt::ni_file::allocate(e, 0x18u32)
                    );
                    let float = if object != 0 {
                        typed_call!(
                            FAMILY,
                            0x00a3_c340,
                            super::float_interpolator::construct_with_data(
                                e,
                                Ptr::new(object),
                                Ptr::NULL
                            )
                        )
                        .addr()
                    } else {
                        0
                    };
                    let keys = typed_call!(
                        FAMILY,
                        0x00a3_f9e0,
                        interp::scale_keys(
                            e,
                            Ptr::new(interpolator),
                            Ptr::new(word_8),
                            Ptr::new(word_c),
                            Ptr::new(size_at)
                        )
                    );
                    let (count, kind) = (e.mem.u32(word_8), e.mem.u32(word_c));
                    typed_call!(
                        FAMILY,
                        0x00a4_2290,
                        set_float_keys(e, Ptr::new(float), keys, count, kind)
                    );
                    let data = e.mem.u32(interpolator.wrapping_add(0x2c));
                    typed_call!(
                        FAMILY,
                        0x00a4_e0f0,
                        transform_data::take_scale_keys(e, Ptr::new(data), 0u32, 0u32, 0u32)
                    );
                    typed_call!(
                        FAMILY,
                        0x00a4_23f0,
                        set_look_at_scale_interpolator(e, Ptr::new(look_at), float)
                    );
                }
            }
        }
        e.vcall(controller, SLOT_SET_INTERPOLATOR, &args![look_at, 0u32]);
        e.vcall(look_at, SLOT_COLLAPSE, &args![]);
        let target = e.mem.u32(l + 4);
        if e.mem.u8(created_at) != 0 {
            e.vcall(controller, SLOT_SET_TARGET, &args![target]);
        }
        if target != 0 {
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_c480,
                crate::nimain::object_net::remove_controller(e, Ptr::new(target), old)
            );
        }
        if interpolator != 0 {
            release(e, interpolator);
        }
    });
}

// Typed from 00a427e0
/// `NiOldAnimationConverter::ConvertRollController`: attaches a new `NiFloatInterpolator` to the
/// first `NiTransformController` on `old`'s target whose interpolator is an
/// `NiLookAtInterpolator`, copies settings, updates time extrema, and removes `old`.
pub fn convert_roll_controller(e: &mut Engine, old: Ptr) {
    let o = old.addr();
    let target = e.mem.u32(o.wrapping_add(OLD_TARGET));
    let mut controller = e.mem.u32(target.wrapping_add(0xc));
    while controller != 0 {
        if frustum_fov::is_kind_of(e, controller, NI_TRANSFORM_CONTROLLER_RTTI) {
            let interpolator = e
                .vcall(controller, SLOT_GET_INTERPOLATOR, &args![0u32])
                .u32();
            if interpolator != 0
                && frustum_fov::is_kind_of(e, interpolator, LOOK_AT_INTERPOLATOR_RTTI)
            {
                let roll = e.mem.u32(o.wrapping_add(0x38));
                let object = typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_13e0,
                    crate::crt::ni_file::allocate(e, 0x18u32)
                );
                let float = if object != 0 {
                    typed_call!(
                        FAMILY,
                        0x00a3_c340,
                        super::float_interpolator::construct_with_data(
                            e,
                            Ptr::new(object),
                            Ptr::new(roll)
                        )
                    )
                    .addr()
                } else {
                    0
                };
                typed_call!(
                    FAMILY,
                    0x00a4_2380,
                    set_look_at_roll_interpolator(e, Ptr::new(interpolator), float)
                );
                typed_call!(
                    FAMILY,
                    0x00a4_24e0,
                    copy_controller_settings(e, old, Ptr::new(controller))
                );
                e.with_stack(8, |e, local| {
                    let begin_at = local.addr();
                    let end_at = begin_at + 4;
                    e.mem.set_u32(end_at, o);
                    e.vcall(interpolator, 0xc0, &args![begin_at, end_at]);
                    let end = x87_quiet_bits(e.mem.u32(end_at));
                    let begin = x87_quiet_bits(e.mem.u32(begin_at));
                    e.vcall(interpolator, 0xc4, &args![begin, end]);
                });
                e.vcall(controller, 0xcc, &args![]);
                e.vcall(interpolator, SLOT_COLLAPSE, &args![]);
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a5_c480,
                    crate::nimain::object_net::remove_controller(e, Ptr::new(target), old)
                );
                return;
            }
        }
        controller = e.mem.u32(controller.wrapping_add(NEXT_CONTROLLER));
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_c480,
        crate::nimain::object_net::remove_controller(e, Ptr::new(target), old)
    );
}

// Typed from 00a42b70
/// `NiOldAnimationConverter::RecurseScene`: converts old roll, look-at, and path controllers on
/// an `NiAVObject` and recurses into its children when `IsNode` (slot `+0xc`) returns non-null.
pub fn recurse_scene(e: &mut Engine, stream: Ptr, object: Ptr) {
    let o = object.addr();
    if o == 0 || !frustum_fov::is_kind_of(e, o, AV_OBJECT_RTTI) {
        return;
    }
    let mut controller = e.mem.u32(o.wrapping_add(0xc));
    while controller != 0 {
        let next = e.mem.u32(controller.wrapping_add(NEXT_CONTROLLER));
        if frustum_fov::is_kind_of(e, controller, ROLL_CONTROLLER_RTTI) {
            typed_call!(
                FAMILY,
                0x00a4_27e0,
                convert_roll_controller(e, Ptr::new(controller))
            );
        } else if frustum_fov::is_kind_of(e, controller, LOOK_AT_CONTROLLER_RTTI) {
            typed_call!(
                FAMILY,
                0x00a4_2570,
                convert_look_at_controller(e, Ptr::new(controller))
            );
        } else if frustum_fov::is_kind_of(e, controller, PATH_CONTROLLER_RTTI) {
            typed_call!(
                FAMILY,
                0x00a4_2900,
                convert_path_controller(e, Ptr::new(controller))
            );
        }
        controller = next;
    }
    if e.vcall(o, 0xc, &args![]).u32() != 0 {
        let mut index = 0u32;
        while index < u32::from(e.mem.u16(o.wrapping_add(0xa6))) {
            let children = e.mem.u32(o.wrapping_add(0xa0));
            let child = e.mem.u32(children.wrapping_add(index.wrapping_mul(4)));
            typed_call!(
                FAMILY,
                0x00a4_2b70,
                recurse_scene(e, stream, Ptr::new(child))
            );
            index += 1;
        }
    }
}

// Typed from 00a42c80
/// `NiOldAnimationConverter::Convert`: runs [`recurse_scene`] on files earlier than
/// `0x0a010068` when `object` is an `NiObjectNET`.
pub fn convert_controller(e: &mut Engine, stream: Ptr, object: Ptr) {
    if e.mem.u32(stream.addr().wrapping_add(STREAM_FILE_VERSION)) >= CONVERSION_END_VERSION
        || object.is_null()
    {
        return;
    }
    if frustum_fov::is_kind_of(e, object.addr(), NI_OBJECT_NET_RTTI) {
        typed_call!(FAMILY, 0x00a4_2b70, recurse_scene(e, stream, object));
    }
}
