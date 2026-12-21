//! `NiVisController`: visibility controller methods (`Update` at `00a44e10` lives in
//! [`super::bools`]).
//!
//! No float arithmetic here; all operations are pointer, flag, and stream operations.

use super::path_controller::assign_counted;
use super::uv_data::{append_viewer_string_slot, NI_GET_VIEWER_STRING};
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `NiVisController` `NiRTTI` record, vtable, and object size.
const NI_VIS_CONTROLLER_RTTI: u32 = 0x011f_3f08;
const NI_VIS_CONTROLLER_VTABLE: u32 = 0x0109_7e8c;
const NI_VIS_CONTROLLER_SIZE: u32 = 0x38;
/// `NiBoolInterpolator` allocation size.
const BOOL_INTERPOLATOR_SIZE: u32 = 0x18;
/// `NiTimeController::m_pkTarget`, `NiSingleInterpController::m_spInterpolator`,
/// `NiAVObject::m_uFlags`.
const TARGET: u32 = 0x2c;
const INTERPOLATOR: u32 = 0x34;
const TARGET_FLAGS: u32 = 0x30;
/// `NiStream::m_uiNifFileVersion` and first version storing an interpolator directly.
const STREAM_VERSION: u32 = 0xd8;
const VERSION_WITH_INTERPOLATOR: u32 = 0x0a01_0068;
/// `NiInterpolator::Collapse` virtual slot.
const SLOT_INTERPOLATOR_COLLAPSE: u32 = 0xbc;

// Typed from 00a44d00
/// `NiVisController::GetTargetBoolValue`: writes `1` if target's app-culled bit (bit 0) is clear,
/// else `0`.
pub fn get_target_bool_value(e: &mut Engine, this: Ptr, value: Ptr) {
    let target = e.mem.u32(this.addr().wrapping_add(TARGET));
    let flags = e.mem.u8(target.wrapping_add(TARGET_FLAGS));
    e.mem.set_u8(value.addr(), !flags & 1);
}

// Typed from 00a44d20
/// `NiVisController::LoadBinary`: runs base load and, for versions below `0x0a010068`, reads an
/// extra link ID for legacy `NiVisData`.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_7c70,
        super::forwarding::ni_float_interp_controller_load_binary(e, this, stream)
    );
    if e.mem.u32(stream.addr().wrapping_add(STREAM_VERSION)) < VERSION_WITH_INTERPOLATOR {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_45b0,
            crate::nimain::stream::read_link_id(e, stream.cast())
        );
    }
}

// Typed from 00a44d50
/// `NiVisController::LinkObject`: runs base link and, for versions below `0x0a010068`, wraps the
/// linked `NiVisData` in a new `NiBoolInterpolator`, stores it, and collapses it.
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00a5_7630,
        crate::particles::modifier_ctlr::link_object(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    if e.mem.u32(stream.addr().wrapping_add(STREAM_VERSION)) >= VERSION_WITH_INTERPOLATOR {
        return;
    }
    let data = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3430,
        crate::nimain::stream::get_object_from_link_id(e, stream.cast())
    );
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, BOOL_INTERPOLATOR_SIZE)
    );
    let interpolator = if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x00a5_3280,
            super::bool_interp::construct_with_data(e, Ptr::new(block), data)
        )
        .addr()
    };
    let slot = this.addr().wrapping_add(INTERPOLATOR);
    assign_counted(e, slot, interpolator);
    let interpolator = e.mem.u32(slot);
    e.vcall(interpolator, SLOT_INTERPOLATOR_COLLAPSE, &args![]);
}

// Typed from 00a44eb0
/// `NiVisController::GetRTTI`: returns `NiVisController::ms_RTTI`.
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_VIS_CONTROLLER_RTTI)
}

// Typed from 00a44ec0
/// `NiVisController::CreateClone`: allocates and constructs a clone, then copies members (even
/// when allocation returns null, matching the executable).
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, NI_VIS_CONTROLLER_SIZE)
    );
    if object == 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a5_7620,
            crate::dispatch::forward::forward_28(e, this, Ptr::NULL, Ptr::new(cloning))
        );
        return Ptr::NULL;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_7790,
        crate::dispatch::lifecycle::ni_bool_interp_controller_construct(e, Ptr::new(object))
    );
    e.mem.set_u32(object, NI_VIS_CONTROLLER_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_7620,
        crate::dispatch::forward::forward_28(e, this, Ptr::new(object), Ptr::new(cloning))
    );
    Ptr::new(object)
}

// Typed from 00a44f10
/// `NiVisController::CreateObject`: allocates and constructs an empty `NiVisController`, or null.
pub fn create_object(e: &mut Engine) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, NI_VIS_CONTROLLER_SIZE)
    );
    if object == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_7790,
        crate::dispatch::lifecycle::ni_bool_interp_controller_construct(e, Ptr::new(object))
    );
    e.mem.set_u32(object, NI_VIS_CONTROLLER_VTABLE);
    Ptr::new(object)
}

// Typed from 00a44f40
/// `NiVisController::GetViewerStrings`: appends base viewer strings and the class name.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_7800,
        super::bool_interp_controller::get_viewer_strings(e, this, strings)
    );
    let class_name = e.global::<u32>(NI_VIS_CONTROLLER_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    e.with_stack(4, |e, slot| {
        append_viewer_string_slot(e, strings.addr(), slot.addr(), text);
    });
}
