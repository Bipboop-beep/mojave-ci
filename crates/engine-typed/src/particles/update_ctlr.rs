//! `NiPSysUpdateCtlr`'s functions other than its `Update` (already native): the class's RTTI, its
//! deleting destructor, its clone, and the target set-up that moves it to the end of the target's
//! controller list, with its viewer strings.
//!
//! **Floats.** Nothing here computes on floats: the key times are set to zero and the viewer strings
//! pass the scaled values on as words.

use super::shared::push_viewer_string;
use super::NiTimeController;
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// The class's `NiRTTI` record and its vtable.
const RTTI: u32 = 0x0120_2690;
const VTABLE: u32 = 0x010b_e6b4;
const TIME_CONTROLLER_CONSTRUCTOR: u32 = 0x00a6_d220;
const TIME_CONTROLLER_COPY_MEMBERS: u32 = 0x00a6_cfe0;
const TIME_CONTROLLER_DESTRUCTOR: u32 = 0x00a6_d290;
const TIME_CONTROLLER_SET_TARGET: u32 = 0x00a6_d450;
const TIME_CONTROLLER_GET_VIEWER_STRINGS: u32 = 0x00a6_d830;
/// The imported reference-count decrement.
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `NiObjectNET::m_spControllers` (+0xc) and `NiTimeController::m_spNext` (+0x30).
const TARGET_CONTROLLERS: u32 = 0x0c;
const CONTROLLER_NEXT: u32 = 0x30;
/// `NiGetViewerString` (`00a7d330`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

// Typed from 00c27130
/// `NiPSysUpdateCtlr::GetRTTI`: the class's `NiRTTI` record.
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c27140
/// The class's `_scalar_deleting_destructor_`: the time controller's destructor body, then, with bit
/// 0 of `flags`, the sized delete of 0x34 bytes. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(crate::nimain::FAMILY, TIME_CONTROLLER_DESTRUCTOR, crate::nimain::time_controller::destruct(e, crate::word_as(this)); registers this);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x34u32)
        );
    }
    this
}

// Typed from 00c27160
/// `NiPSysUpdateCtlr::CreateClone`: a 0x34-byte object through the time controller's constructor,
/// its high and low key times zero and this class's vtable (when the allocation fails, none of
/// that), then the time controller's member copy into it (which still runs for a null clone).
/// Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr<NiTimeController> {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x34u32)
    );
    let clone = Ptr::<NiTimeController>::new(block);
    if block != 0 {
        engine_core::typed_call!(crate::nimain::FAMILY, TIME_CONTROLLER_CONSTRUCTOR, crate::nimain::time_controller::construct(e, crate::word_as(block)); registers block);
        e.set(clone, NiTimeController::m_fHiKeyTime, 0);
        e.set(clone, NiTimeController::m_fLoKeyTime, 0);
        e.mem.set_u32(block, VTABLE);
    }
    engine_core::typed_call!(crate::nimain::FAMILY, TIME_CONTROLLER_COPY_MEMBERS, crate::nimain::time_controller::copy_members(e, crate::word_as(this), crate::word_as(clone), crate::word_as(process)); registers this, clone, process);
    clone
}

// Typed from 00c27290
/// `NiPSysUpdateCtlr::SetTarget`: the time controller's `SetTarget`; then, with a target, this
/// controller is moved to the end of its controller list: unless it is already the last one (the
/// list walked from the target's +0xc along +0x30), the last controller's next becomes this one,
/// the target's list starts at this controller's next, and this controller's next is released and
/// cleared.
pub fn set_target(e: &mut Engine, this: Ptr, target: Ptr) {
    engine_core::typed_call!(crate::nimain::FAMILY, TIME_CONTROLLER_SET_TARGET, crate::nimain::time_controller::set_target(e, crate::word_as(this), crate::word_as(target)); registers this, target);
    let t = this.addr();
    let owner = e.mem.u32(t + NiTimeController::m_pkTarget.off);
    if owner == 0 {
        return;
    }
    let mut last = e.mem.u32(owner + TARGET_CONTROLLERS);
    loop {
        let next = e.mem.u32(last + CONTROLLER_NEXT);
        if next == 0 {
            break;
        }
        last = next;
    }
    if last == t {
        return;
    }
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_7260,
        crate::nimain::geometry_data::set_additional_data(
            e,
            crate::word_as(last),
            crate::word_as(t)
        )
    );
    let next = e.mem.u32(t + CONTROLLER_NEXT);
    let owner = e.mem.u32(t + NiTimeController::m_pkTarget.off);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_c000,
        crate::scene::node::set_controllers(e, crate::word_as(owner), crate::word_as(next))
    );
    let next = e.mem.u32(t + CONTROLLER_NEXT);
    if next != 0 {
        if e.call(INTERLOCKED_DECREMENT, &args![next + 4]).u32() == 0 {
            e.vcall(next, 4, &args![]);
        }
        e.mem.set_u32(t + CONTROLLER_NEXT, 0);
    }
}

// Typed from 00c270f0
/// The `NiPSysUpdateCtlr` creation function: a 0x34-byte object from the Ni allocator (null when it
/// fails), the time controller's constructor on it, the high key time 0, the class's vtable and the
/// low key time 0. Answers the object.
pub fn factory(e: &mut Engine) -> Ptr<NiTimeController> {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x34u32)
    );
    if block == 0 {
        return Ptr::NULL;
    }
    engine_core::typed_call!(crate::nimain::FAMILY, TIME_CONTROLLER_CONSTRUCTOR, crate::nimain::time_controller::construct(e, crate::word_as(block)); registers block);
    let object = Ptr::<NiTimeController>::new(block);
    e.set(object, NiTimeController::m_fHiKeyTime, 0);
    e.mem.set_u32(block, VTABLE);
    e.set(object, NiTimeController::m_fLoKeyTime, 0);
    object
}

// Typed from 00c27300
/// `NiPSysUpdateCtlr::GetViewerStrings`: the time controller's strings, then the class name
/// appended to the array.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    engine_core::typed_call!(crate::nimain::FAMILY, TIME_CONTROLLER_GET_VIEWER_STRINGS, crate::nimain::time_controller::get_viewer_strings(e, crate::word_as(this), crate::word_as(strings)); registers this, strings);
    let class_name = e.global::<u32>(RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, NI_GET_VIEWER_STRING, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
    push_viewer_string(e, strings, text);
}
