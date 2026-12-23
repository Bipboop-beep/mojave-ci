//! `NiTimeController`: lifecycle, equality, start/stop, target management, recursive animation
//! start, cloning, streaming and viewer strings (`00a6cc80`..`00a6d830`; `ComputeScaledTime`
//! `00a6cd60` lives in `animation::controllers`).

use super::helpers::{
    add_ref, append_slot_bool_viewer, append_slot_viewer_text, assign_ref_counted,
    format_viewer_string, ni_sized_delete, release_ref, stream_io_stack, viewer_class_name,
    viewer_f32_bits, viewer_ptr,
};
use super::{geometry_data, object, object_net};
use engine_core::layout;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

layout! {
    /// `NiTimeController` (Xbox PDB, PC offsets), 0x34 bytes.
    pub struct NiTimeController: 0x34 {
        0x04 m_uiRefCount: u32,
        0x08 m_uFlags: u16,
        0x0c m_fFrequency: u32,
        0x10 m_fPhase: u32,
        0x14 m_fLoKeyTime: u32,
        0x18 m_fHiKeyTime: u32,
        0x1c m_fStartTime: u32,
        0x20 m_fLastTime: u32,
        0x24 m_fWeightedLastTime: u32,
        0x28 m_fScaledTime: u32,
        0x2c m_pkTarget: u32,
        0x30 m_spNext: u32,
    }
}

/// `NiTimeController` vtable, RTTI, object size and float globals.
const TIME_CONTROLLER_VTABLE: u32 = 0x0109_c874;
const TIME_CONTROLLER_RTTI: u32 = 0x011f_49e4;
const TIME_CONTROLLER_SIZE: u32 = 0x34;
const NI_AV_OBJECT_RTTI: u32 = 0x011f_4280;
const NO_TIME_FLOAT: u32 = 0x0101_5f5c;
const MAX_FLOAT: u32 = 0x0109_c820;

/// Related object field offsets and flag masks.
const OBJECT_NET_CONTROLLERS: u32 = 0x0c;
const AV_OBJECT_PROPERTIES: u32 = 0x24;
const NODE_CHILDREN_BASE: u32 = 0xa0;
const NODE_CHILDREN_SIZE: u32 = 0xa6;
const GEOMETRY_MODEL_DATA: u32 = 0xb8;
const LIST_ITEM_VALUE: u32 = 8;
const FLAG_APP_INIT: u16 = 0x0001;
const FLAG_ACTIVE: u16 = 0x0008;
const FLAG_CONSTRUCT_CLEAR_MASK: u16 = 0xff6c;
const FLAG_CONSTRUCT_SET_MASK: u16 = 0x004c;

/// `NiStream` offsets and version thresholds.
const STREAM_FILE_VERSION: u32 = 0xd8;
const STREAM_SAVED_FLAGS: u32 = 0x286;
const VERSION_SHIFT_FLAGS: u32 = 0x0a00_0101;
const VERSION_TRUNCATE_FLAGS: u32 = 0x0a00_0103;
const VERSION_LINK_CONSISTENCY: u32 = 0x0a00_0110;
const VERSION_CLEAR_BIT5: u32 = 0x0a01_006d;

/// Virtual slots.
const SLOT_GET_RTTI: u32 = 0x08;
const SLOT_IS_NODE: u32 = 0x0c;
const SLOT_SAVE_LINK_ID: u32 = 0x30;
const SLOT_CREATE_CLONE: u32 = 0x48;
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_PROCESS_CLONE: u32 = 0x68;
const SLOT_START: u32 = 0x8c;
const SLOT_IS_VERTEX_CONTROLLER: u32 = 0xa0;
const SLOT_IS_STREAMABLE: u32 = 0xac;

/// Viewer-string format strings, extra buffer room and field labels.
const ANIM_TYPE_EXTRA: u32 = 0x0c;
const CYCLE_TYPE_EXTRA: u32 = 0x0b;
const FORMAT_APP_TIME: u32 = 0x0109_c824;
const FORMAT_APP_INIT: u32 = 0x0109_c834;
const FORMAT_LOOP: u32 = 0x0109_c844;
const FORMAT_REVERSE: u32 = 0x0109_c850;
const FORMAT_CLAMP: u32 = 0x0109_c860;
const FORMAT_UNKNOWN: u32 = 0x0109_b2ec;
const TEXT_FREQUENCY: u32 = 0x0109_c99c;
const TEXT_PHASE: u32 = 0x0109_c990;
const TEXT_LO_KEY_TIME: u32 = 0x0109_c980;
const TEXT_HI_KEY_TIME: u32 = 0x0109_c970;
const TEXT_START_TIME: u32 = 0x0109_af98;
const TEXT_LAST_TIME: u32 = 0x0109_c964;
const TEXT_TARGET: u32 = 0x0109_c958;
const TEXT_ANIM_TYPE: u32 = 0x0109_c94c;
const TEXT_CYCLE_TYPE: u32 = 0x0109_c940;
const TEXT_ACTIVE: u32 = 0x0109_c938;
const TEXT_PLAY_BACKWARDS: u32 = 0x0109_c928;

// Typed from 00a6cc80
/// `NiTimeController::IsEqual`: compares base `NiObject`, flags, timing floats (`FUCOMPP`) and target presence.
pub fn is_equal(e: &mut Engine, this: Ptr<NiTimeController>, other: Ptr<NiTimeController>) -> bool {
    let base_equal = typed_call!(
        super::FAMILY,
        0x00a5_d470,
        object::is_equal(e, this.cast(), other.cast())
    );
    if !base_equal {
        return false;
    }
    if e.get(this, NiTimeController::m_uFlags) != e.get(other, NiTimeController::m_uFlags) {
        return false;
    }
    for field in [
        NiTimeController::m_fFrequency,
        NiTimeController::m_fPhase,
        NiTimeController::m_fLoKeyTime,
        NiTimeController::m_fHiKeyTime,
    ] {
        if f32::from_bits(e.get(this, field)) != f32::from_bits(e.get(other, field)) {
            return false;
        }
    }
    (e.get(this, NiTimeController::m_pkTarget) != 0)
        == (e.get(other, NiTimeController::m_pkTarget) != 0)
}

// Typed from 00a6cd00
/// Counts controllers in the `m_spNext` chain starting at `this` (`this` may be null).
pub fn chain_length(e: &mut Engine, this: Ptr<NiTimeController>) -> u32 {
    let mut count = 0u32;
    let mut controller = this;
    while !controller.is_null() {
        controller = Ptr::new(e.get(controller, NiTimeController::m_spNext));
        count = count.wrapping_add(1);
    }
    count
}

// Typed from 00a6cd10
/// `NiTimeController::Start`: sets `Active`, resets `m_fLastTime` to `-FLT_MAX`, and sets `m_fStartTime` when `APP_INIT`.
pub fn start(e: &mut Engine, this: Ptr<NiTimeController>, time: f32) {
    let flags = e.get(this, NiTimeController::m_uFlags) | FLAG_ACTIVE;
    e.set(this, NiTimeController::m_uFlags, flags);
    let no_time = x87_store32(x87_load32(e.mem.u32(NO_TIME_FLOAT)));
    e.set(this, NiTimeController::m_fLastTime, no_time);
    if e.get(this, NiTimeController::m_uFlags) & FLAG_APP_INIT != 0 {
        let start_time = x87_store32(x87_load32(time.to_bits()));
        e.set(this, NiTimeController::m_fStartTime, start_time);
    }
}

// Typed from 00a6cd30
/// `NiTimeController::Stop`: clears `Active`, resets `m_fLastTime` (and `m_fStartTime` if `APP_INIT`) to `-FLT_MAX`.
pub fn stop(e: &mut Engine, this: Ptr<NiTimeController>) {
    let no_time = x87_store32(x87_load32(e.mem.u32(NO_TIME_FLOAT)));
    let flags = e.get(this, NiTimeController::m_uFlags) & !FLAG_ACTIVE;
    e.set(this, NiTimeController::m_uFlags, flags);
    e.set(this, NiTimeController::m_fLastTime, no_time);
    if e.get(this, NiTimeController::m_uFlags) & FLAG_APP_INIT != 0 {
        e.set(this, NiTimeController::m_fStartTime, no_time);
    }
}

// Typed from 00a6cfe0
/// `NiTimeController` member copy: copies base, flags, 7 timing floats, cloned target (if same RTTI) and cloned next controller.
pub fn copy_members(
    e: &mut Engine,
    this: Ptr<NiTimeController>,
    clone: Ptr<NiTimeController>,
    cloning_process: Ptr,
) {
    typed_call!(
        super::FAMILY,
        0x00a5_d450,
        object::copy_members(e, this.cast(), clone.cast(), cloning_process)
    );
    let flags = e.get(this, NiTimeController::m_uFlags);
    e.set(clone, NiTimeController::m_uFlags, flags);
    for offset in [0x0cu32, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24] {
        let value = x87_store32(x87_load32(e.mem.u32(this.addr().wrapping_add(offset))));
        e.mem.set_u32(clone.addr().wrapping_add(offset), value);
    }
    let target = e.get(this, NiTimeController::m_pkTarget);
    if target != 0 {
        let map = e.mem.u32(cloning_process.addr());
        let cloned_target = e.with_stack(4, |e, out| {
            e.mem.set_u32(out.addr(), clone.addr());
            let found = engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(map), crate::word_as(target), crate::word_as(out)); registers map, target, out).bool();
            if !found {
                return 0;
            }
            let cloned = e.mem.u32(out.addr());
            let cloned_rtti = e.vcall(cloned, SLOT_GET_RTTI, &args![]).u32();
            let target = e.get(this, NiTimeController::m_pkTarget);
            let target_rtti = e.vcall(target, SLOT_GET_RTTI, &args![]).u32();
            if target_rtti == cloned_rtti {
                cloned
            } else {
                0
            }
        });
        e.set(clone, NiTimeController::m_pkTarget, cloned_target);
    }
    let next = e.get(this, NiTimeController::m_spNext);
    if next != 0 {
        let cloned_next = e
            .vcall(next, SLOT_CREATE_CLONE, &args![cloning_process])
            .u32();
        assign_ref_counted(
            e,
            clone.addr().wrapping_add(NiTimeController::m_spNext.off),
            cloned_next,
        );
    }
}

// Typed from 00a6d0c0
/// `NiTimeController::ProcessClone`: runs `NiObject::ProcessClone` then recurses to `m_spNext`.
pub fn process_clone(e: &mut Engine, this: Ptr<NiTimeController>, cloning_process: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d430,
        object::process_clone(e, this.cast(), cloning_process)
    );
    let next = e.get(this, NiTimeController::m_spNext);
    if next != 0 {
        e.vcall(next, SLOT_PROCESS_CLONE, &args![cloning_process]);
    }
}

// Typed from 00a6d0f0
/// `NiTimeController::RegisterStreamables`: registers base then `m_spNext` via slot `+0x54`.
pub fn register_streamables(e: &mut Engine, this: Ptr<NiTimeController>, stream: Ptr) -> bool {
    let registered = typed_call!(
        super::FAMILY,
        0x00a5_d2f0,
        object::register_streamables(e, this.cast(), stream)
    );
    if !registered {
        return false;
    }
    let next = e.get(this, NiTimeController::m_spNext);
    if next != 0 {
        e.vcall(next, SLOT_REGISTER_STREAMABLES, &args![stream]);
    }
    true
}

// Typed from 00a6d120
/// `NiTimeController::GetViewerString(name, AnimType)`.
pub fn get_anim_type_viewer_string(e: &mut Engine, name: u32, kind: u32) -> u32 {
    let format = match kind {
        0 => Some(FORMAT_APP_TIME),
        1 => Some(FORMAT_APP_INIT),
        _ => None,
    };
    format_viewer_string(e, Ptr::new(name), ANIM_TYPE_EXTRA, format).addr()
}

// Typed from 00a6d190
/// `NiTimeController::GetViewerString(name, CycleType)`.
pub fn get_cycle_type_viewer_string(e: &mut Engine, name: u32, kind: u32) -> u32 {
    let format = match kind {
        0 => FORMAT_LOOP,
        1 => FORMAT_REVERSE,
        2 => FORMAT_CLAMP,
        _ => FORMAT_UNKNOWN,
    };
    format_viewer_string(e, Ptr::new(name), CYCLE_TYPE_EXTRA, Some(format)).addr()
}

// Typed from 00a6d220
/// `NiTimeController` constructor: initializes `NiObject`, frequency 1, sentinel times and default flags `0x4c`.
pub fn construct(e: &mut Engine, this: Ptr<NiTimeController>) -> Ptr<NiTimeController> {
    typed_call!(
        super::FAMILY,
        0x00a5_d3a0,
        object::construct(e, this.cast())
    );
    e.set(this, NiTimeController::m_fFrequency, 1.0f32.to_bits());
    e.set(this, NiTimeController::m_uFlags, 0);
    e.set(this, NiTimeController::m_fPhase, 0);
    e.set(this, NiTimeController::m_pkTarget, 0);
    let max = x87_store32(x87_load32(e.mem.u32(MAX_FLOAT)));
    e.mem.set_u32(this.addr(), TIME_CONTROLLER_VTABLE);
    e.set(this, NiTimeController::m_fLoKeyTime, max);
    let no_time = x87_store32(x87_load32(e.mem.u32(NO_TIME_FLOAT)));
    e.set(this, NiTimeController::m_fHiKeyTime, no_time);
    e.set(this, NiTimeController::m_fStartTime, no_time);
    e.set(this, NiTimeController::m_fLastTime, no_time);
    e.set(this, NiTimeController::m_fScaledTime, no_time);
    e.set(this, NiTimeController::m_fWeightedLastTime, 0);
    e.set(this, NiTimeController::m_spNext, 0);
    let flags = (e.get(this, NiTimeController::m_uFlags) & FLAG_CONSTRUCT_CLEAR_MASK)
        | FLAG_CONSTRUCT_SET_MASK;
    e.set(this, NiTimeController::m_uFlags, flags);
    this
}

// Typed from 00a6d280
/// `NiTimeController::GetRTTI`.
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(TIME_CONTROLLER_RTTI)
}

// Typed from 00a6d290
/// `NiTimeController` destructor body: releases `m_spNext` and runs `NiObject` destructor.
pub fn destruct(e: &mut Engine, this: Ptr<NiTimeController>) {
    e.mem.set_u32(this.addr(), TIME_CONTROLLER_VTABLE);
    let next = e.get(this, NiTimeController::m_spNext);
    if next != 0 {
        release_ref(e, next);
    }
    typed_call!(super::FAMILY, 0x00a5_d3d0, object::destruct(e, this.cast()));
}

// Typed from 00a6d2d0
/// `NiTimeController::StartAnimations(object)`: starts controllers at `-FLT_MAX`, recursing through properties and node children.
pub fn start_animations(e: &mut Engine, object: Ptr) {
    let mut controller = e
        .mem
        .u32(object.addr().wrapping_add(OBJECT_NET_CONTROLLERS));
    while controller != 0 {
        let start_time = x87_store32(x87_load32(e.mem.u32(NO_TIME_FLOAT)));
        e.vcall(controller, SLOT_START, &args![start_time]);
        controller = e
            .mem
            .u32(controller.wrapping_add(NiTimeController::m_spNext.off));
    }
    let mut rtti = e.vcall(object.addr(), SLOT_GET_RTTI, &args![]).u32();
    while rtti != 0 {
        if rtti == NI_AV_OBJECT_RTTI {
            let mut item = e.mem.u32(object.addr().wrapping_add(AV_OBJECT_PROPERTIES));
            while item != 0 {
                let property = e.mem.u32(item.wrapping_add(LIST_ITEM_VALUE));
                item = e.mem.u32(item);
                if property != 0 && e.mem.u32(property.wrapping_add(OBJECT_NET_CONTROLLERS)) != 0 {
                    typed_call!(
                        super::FAMILY,
                        0x00a6_d2d0,
                        start_animations(e, Ptr::new(property))
                    );
                }
            }
            break;
        }
        rtti = e.mem.u32(rtti.wrapping_add(4));
    }
    if e.vcall(object.addr(), SLOT_IS_NODE, &args![]).u32() != 0 {
        let mut index = 0u32;
        while index < u32::from(e.mem.u16(object.addr().wrapping_add(NODE_CHILDREN_SIZE))) {
            let child = e.mem.u32(
                e.mem
                    .u32(object.addr().wrapping_add(NODE_CHILDREN_BASE))
                    .wrapping_add(index.wrapping_mul(4)),
            );
            if child != 0 {
                typed_call!(
                    super::FAMILY,
                    0x00a6_d2d0,
                    start_animations(e, Ptr::new(child))
                );
            }
            index = index.wrapping_add(1);
        }
    }
}

// Typed from 00a6d390
/// `NiTimeController::StartAnimations(object, time)`: starts controllers at `time`, recursing through properties and node children.
pub fn start_animations_at_time(e: &mut Engine, object: Ptr, time: f32) {
    let pushed = x87_quiet_bits(time.to_bits());
    let mut controller = e
        .mem
        .u32(object.addr().wrapping_add(OBJECT_NET_CONTROLLERS));
    while controller != 0 {
        e.vcall(controller, SLOT_START, &args![pushed]);
        controller = e
            .mem
            .u32(controller.wrapping_add(NiTimeController::m_spNext.off));
    }
    let mut rtti = e.vcall(object.addr(), SLOT_GET_RTTI, &args![]).u32();
    while rtti != 0 {
        if rtti == NI_AV_OBJECT_RTTI {
            let mut item = e.mem.u32(object.addr().wrapping_add(AV_OBJECT_PROPERTIES));
            while item != 0 {
                let property = e.mem.u32(item.wrapping_add(LIST_ITEM_VALUE));
                item = e.mem.u32(item);
                if property != 0 && e.mem.u32(property.wrapping_add(OBJECT_NET_CONTROLLERS)) != 0 {
                    typed_call!(
                        super::FAMILY,
                        0x00a6_d390,
                        start_animations_at_time(e, Ptr::new(property), f32::from_bits(pushed))
                    );
                }
            }
            break;
        }
        rtti = e.mem.u32(rtti.wrapping_add(4));
    }
    if e.vcall(object.addr(), SLOT_IS_NODE, &args![]).u32() != 0 {
        let mut index = 0u32;
        while index < u32::from(e.mem.u16(object.addr().wrapping_add(NODE_CHILDREN_SIZE))) {
            let child = e.mem.u32(
                e.mem
                    .u32(object.addr().wrapping_add(NODE_CHILDREN_BASE))
                    .wrapping_add(index.wrapping_mul(4)),
            );
            if child != 0 {
                typed_call!(
                    super::FAMILY,
                    0x00a6_d390,
                    start_animations_at_time(e, Ptr::new(child), f32::from_bits(pushed))
                );
            }
            index = index.wrapping_add(1);
        }
    }
}

// Typed from 00a6d450
/// `NiTimeController::SetTarget`: detaches from old target, attaches to `target`, clears vertex consistency if vertex controller.
pub fn set_target(e: &mut Engine, this: Ptr<NiTimeController>, target: Ptr) {
    if e.get(this, NiTimeController::m_pkTarget) == target.addr() {
        return;
    }
    add_ref(e, this.addr());
    let old = e.get(this, NiTimeController::m_pkTarget);
    if old != 0 && e.mem.u32(old.wrapping_add(OBJECT_NET_CONTROLLERS)) != 0 {
        typed_call!(
            super::FAMILY,
            0x00a5_c480,
            object_net::remove_controller(e, Ptr::new(old), this.cast())
        );
    }
    e.set(this, NiTimeController::m_pkTarget, target.addr());
    if !target.is_null() {
        let mut controller = e
            .mem
            .u32(target.addr().wrapping_add(OBJECT_NET_CONTROLLERS));
        while controller != 0 {
            if controller == this.addr() {
                release_ref(e, this.addr());
                return;
            }
            controller = e
                .mem
                .u32(controller.wrapping_add(NiTimeController::m_spNext.off));
        }
        typed_call!(
            super::FAMILY,
            0x00a5_c400,
            object_net::prepend_controller(e, target.cast(), this.cast())
        );
        if e.vcall(this.addr(), SLOT_IS_VERTEX_CONTROLLER, &args![])
            .bool()
        {
            let target = e.get(this, NiTimeController::m_pkTarget);
            let data = e.mem.u32(target.wrapping_add(GEOMETRY_MODEL_DATA));
            typed_call!(
                super::FAMILY,
                0x00a6_7050,
                geometry_data::set_consistency(e, Ptr::new(data), 0)
            );
        }
    }
    release_ref(e, this.addr());
}

// Typed from 00a6d500
/// `NiTimeController::LinkObject`: resolves `m_spNext` and `m_pkTarget`, clearing target geometry consistency on legacy files.
pub fn link_object(e: &mut Engine, this: Ptr<NiTimeController>, stream: Ptr) {
    let next = typed_call!(
        super::FAMILY,
        0x00a6_3430,
        super::stream::get_object_from_link_id(e, stream.cast())
    );
    assign_ref_counted(
        e,
        this.addr().wrapping_add(NiTimeController::m_spNext.off),
        next,
    );
    let target = typed_call!(
        super::FAMILY,
        0x00a6_3430,
        super::stream::get_object_from_link_id(e, stream.cast())
    );
    e.set(this, NiTimeController::m_pkTarget, target);
    if e.mem.u32(stream.addr().wrapping_add(STREAM_FILE_VERSION)) < VERSION_LINK_CONSISTENCY
        && e.vcall(this.addr(), SLOT_IS_VERTEX_CONTROLLER, &args![])
            .bool()
    {
        let target = e.get(this, NiTimeController::m_pkTarget);
        if target != 0 {
            let data = e.mem.u32(target.wrapping_add(GEOMETRY_MODEL_DATA));
            typed_call!(
                super::FAMILY,
                0x00a6_7050,
                geometry_data::set_consistency(e, Ptr::new(data), 0)
            );
        }
    }
}

// Typed from 00a6d590
/// `NiTimeController` scalar deleting destructor: releases `m_spNext`, destroys `NiObject` and frees 0x34 bytes if bit 0 is set.
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiTimeController>,
    flags: u32,
) -> Ptr<NiTimeController> {
    e.mem.set_u32(this.addr(), TIME_CONTROLLER_VTABLE);
    let next = e.get(this, NiTimeController::m_spNext);
    if next != 0 {
        release_ref(e, next);
    }
    typed_call!(super::FAMILY, 0x00a5_d3d0, object::destruct(e, this.cast()));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), TIME_CONTROLLER_SIZE);
    }
    this
}

// Typed from 00a6d5e0
/// `NiTimeController::LoadBinary`: loads base, link IDs, flags and timing floats, normalizing legacy flag versions.
pub fn load_binary(e: &mut Engine, this: Ptr<NiTimeController>, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d610,
        object::load_binary(e, this.cast(), stream)
    );
    typed_call!(
        super::FAMILY,
        0x00a6_45b0,
        super::stream::read_link_id(e, stream.cast())
    );
    let base = this.addr();
    stream_io_stack(
        e,
        stream,
        false,
        base.wrapping_add(NiTimeController::m_uFlags.off),
        2,
    );
    for offset in [
        NiTimeController::m_fFrequency.off,
        NiTimeController::m_fPhase.off,
        NiTimeController::m_fLoKeyTime.off,
        NiTimeController::m_fHiKeyTime.off,
    ] {
        stream_io_stack(e, stream, false, base.wrapping_add(offset), 4);
    }
    typed_call!(
        super::FAMILY,
        0x00a6_45b0,
        super::stream::read_link_id(e, stream.cast())
    );
    if e.mem.u32(stream.addr().wrapping_add(STREAM_FILE_VERSION)) < VERSION_SHIFT_FLAGS {
        let flags = e.get(this, NiTimeController::m_uFlags);
        let moved = ((flags & 0xfff0) << 1) | (flags & 0x000f);
        e.set(this, NiTimeController::m_uFlags, moved);
    }
    if e.mem.u32(stream.addr().wrapping_add(STREAM_FILE_VERSION)) < VERSION_TRUNCATE_FLAGS {
        let flags = e.get(this, NiTimeController::m_uFlags);
        e.mem
            .set_u16(stream.addr().wrapping_add(STREAM_SAVED_FLAGS), flags);
        e.set(this, NiTimeController::m_uFlags, flags & 0x001f);
    }
    if e.mem.u32(stream.addr().wrapping_add(STREAM_FILE_VERSION)) < VERSION_CLEAR_BIT5 {
        let flags = e.get(this, NiTimeController::m_uFlags);
        e.set(this, NiTimeController::m_uFlags, flags & 0xffdf);
    }
    let flags = e.get(this, NiTimeController::m_uFlags);
    e.set(this, NiTimeController::m_uFlags, (flags & 0xff7f) | 0x0040);
}

// Typed from 00a6d730
/// `NiTimeController::SaveBinary`: saves base, first streamable `m_spNext` link, flags, timing floats and target link.
pub fn save_binary(e: &mut Engine, this: Ptr<NiTimeController>, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this.cast(), stream.addr())
    );
    let mut next = e.get(this, NiTimeController::m_spNext);
    while next != 0 {
        if e.vcall(next, SLOT_IS_STREAMABLE, &args![]).u8() != 0 {
            break;
        }
        next = e.mem.u32(next.wrapping_add(NiTimeController::m_spNext.off));
    }
    e.vcall(stream.addr(), SLOT_SAVE_LINK_ID, &args![next]);
    let base = this.addr();
    stream_io_stack(
        e,
        stream,
        true,
        base.wrapping_add(NiTimeController::m_uFlags.off),
        2,
    );
    for offset in [
        NiTimeController::m_fFrequency.off,
        NiTimeController::m_fPhase.off,
        NiTimeController::m_fLoKeyTime.off,
        NiTimeController::m_fHiKeyTime.off,
    ] {
        stream_io_stack(e, stream, true, base.wrapping_add(offset), 4);
    }
    let target = e.get(this, NiTimeController::m_pkTarget);
    e.vcall(stream.addr(), SLOT_SAVE_LINK_ID, &args![target]);
}

// Typed from 00a6d830
/// `NiTimeController::GetViewerStrings`: appends class name, timing floats, target, anim/cycle types and active/reverse flags.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiTimeController>, strings: Ptr) {
    e.with_stack(8, |e, frame| {
        let local = frame.addr();
        let slot = frame.addr().wrapping_add(4);
        let class_name = e.global::<u32>(TIME_CONTROLLER_RTTI);
        let text = viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings, local, text);
        for (name, field) in [
            (TEXT_FREQUENCY, NiTimeController::m_fFrequency),
            (TEXT_PHASE, NiTimeController::m_fPhase),
            (TEXT_LO_KEY_TIME, NiTimeController::m_fLoKeyTime),
            (TEXT_HI_KEY_TIME, NiTimeController::m_fHiKeyTime),
            (TEXT_START_TIME, NiTimeController::m_fStartTime),
            (TEXT_LAST_TIME, NiTimeController::m_fLastTime),
        ] {
            let value = x87_quiet_bits(e.get(this, field));
            let text = viewer_f32_bits(e, name, value);
            append_slot_viewer_text(e, strings, slot, text);
        }
        let target = e.get(this, NiTimeController::m_pkTarget);
        let text = viewer_ptr(e, TEXT_TARGET, target);
        append_slot_viewer_text(e, strings, slot, text);
        let flags = u32::from(e.get(this, NiTimeController::m_uFlags));
        let text = typed_call!(
            super::FAMILY,
            0x00a6_d120,
            get_anim_type_viewer_string(e, TEXT_ANIM_TYPE, flags & 1)
        );
        append_slot_viewer_text(e, strings, slot, text);
        let flags = u32::from(e.get(this, NiTimeController::m_uFlags));
        let text = typed_call!(
            super::FAMILY,
            0x00a6_d190,
            get_cycle_type_viewer_string(e, TEXT_CYCLE_TYPE, (flags >> 1) & 3)
        );
        append_slot_viewer_text(e, strings, slot, text);
        for (name, bit) in [(TEXT_ACTIVE, 3u8), (TEXT_PLAY_BACKWARDS, 4)] {
            let flag = (e
                .mem
                .u8(this.addr().wrapping_add(NiTimeController::m_uFlags.off))
                >> bit)
                & 1;
            append_slot_bool_viewer(e, strings, slot, name, flag);
        }
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00a6_cc80,
            is_equal(Ptr<NiTimeController>, Ptr<NiTimeController>) -> bool
        ),
        entry!(0x00a6_cd00, chain_length(Ptr<NiTimeController>) -> u32),
        entry!(0x00a6_cd10, start(Ptr<NiTimeController>, f32)),
        entry!(0x00a6_cd30, stop(Ptr<NiTimeController>)),
        entry!(
            0x00a6_cfe0,
            copy_members(Ptr<NiTimeController>, Ptr<NiTimeController>, Ptr)
        ),
        entry!(0x00a6_d0c0, process_clone(Ptr<NiTimeController>, Ptr)),
        entry!(
            0x00a6_d0f0,
            register_streamables(Ptr<NiTimeController>, Ptr) -> bool
        ),
        entry!(0x00a6_d120, get_anim_type_viewer_string(u32, u32) -> u32),
        entry!(0x00a6_d190, get_cycle_type_viewer_string(u32, u32) -> u32),
        entry!(
            0x00a6_d220,
            construct(Ptr<NiTimeController>) -> Ptr<NiTimeController>
        ),
        entry!(0x00a6_d280, get_rtti() -> Ptr),
        entry!(0x00a6_d290, destruct(Ptr<NiTimeController>)),
        entry!(0x00a6_d2d0, start_animations(Ptr)),
        entry!(0x00a6_d390, start_animations_at_time(Ptr, f32)),
        entry!(0x00a6_d450, set_target(Ptr<NiTimeController>, Ptr)),
        entry!(0x00a6_d500, link_object(Ptr<NiTimeController>, Ptr)),
        entry!(
            0x00a6_d590,
            scalar_deleting_destructor(Ptr<NiTimeController>, u32) -> Ptr<NiTimeController>
        ),
        entry!(0x00a6_d5e0, load_binary(Ptr<NiTimeController>, Ptr)),
        entry!(0x00a6_d730, save_binary(Ptr<NiTimeController>, Ptr)),
        entry!(0x00a6_d830, get_viewer_strings(Ptr<NiTimeController>, Ptr)),
    ]
}
